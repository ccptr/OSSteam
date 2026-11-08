// SPDX-License-Identifier: LGPL-2.1-or-later
//! Icons: shapes given as SVG path data, drawn in one colour at the size
//! of their box in device pixels. Each is rasterized once per size and
//! colour and drawn as an image (ADR 0004, "Images are explicit"); the
//! last [`KEPT`] are kept, so a window's icons are not rasterized again
//! on every frame.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use zeno::{Mask, Stroke, Transform};

use crate::element::{Element, canvas};
use crate::image::Image;
use crate::scene::{Color, Rect};
use crate::style::Styled;

/// Rasterized icons kept, all windows together.
pub const KEPT: usize = 256;

/// A shape in a square view box of side `view`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    /// SVG path data: `M`, `L`, `H`, `V`, `C`, `Q`, `A`, `Z` and their
    /// relative forms.
    pub path: &'static str,
    pub view: f32,
    /// Drawn as a line this wide, in view box units, instead of filled.
    pub stroke: Option<f32>,
}

impl Icon {
    /// A filled shape.
    pub const fn fill(path: &'static str, view: f32) -> Self {
        Self {
            path,
            view,
            stroke: None,
        }
    }

    /// A shape drawn as lines `width` wide, with round ends and joins.
    pub const fn stroke(path: &'static str, view: f32, width: f32) -> Self {
        Self {
            path,
            view,
            stroke: Some(width),
        }
    }

    /// Coverage of the icon in a square of `side` device pixels, one byte
    /// a pixel, rows top to bottom.
    pub fn mask(&self, side: u32) -> Vec<u8> {
        let k = side as f32 / self.view;
        let mut stroke = Stroke::new(self.stroke.unwrap_or(1.0));
        stroke.cap(zeno::Cap::Round).join(zeno::Join::Round);
        let mut mask = Mask::new(self.path);
        mask.size(side, side)
            .transform(Some(Transform::scale(k, k)));
        if self.stroke.is_some() {
            mask.style(stroke);
        }
        mask.render().0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    path: &'static str,
    stroke: Option<u32>,
    side: u32,
    color: [u32; 4],
}

#[derive(Default)]
struct Cache {
    images: HashMap<Key, (Arc<Image>, u64)>,
    clock: u64,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::default();
}

/// The icon rasterized in a square of `side` device pixels, in `color`.
pub fn image(icon: &Icon, side: u32, color: Color) -> Arc<Image> {
    let key = Key {
        path: icon.path,
        stroke: icon.stroke.map(f32::to_bits),
        side,
        color: color.to_array().map(f32::to_bits),
    };
    CACHE.with_borrow_mut(|c| {
        c.clock += 1;
        let now = c.clock;
        if let Some((img, used)) = c.images.get_mut(&key) {
            *used = now;
            return img.clone();
        }
        let rgba = colour(&icon.mask(side), color);
        let img = Image::from_rgba(side, side, rgba).expect("side × side pixels");
        if c.images.len() >= KEPT {
            // Drop the least recently drawn half at once, so this runs
            // rarely.
            let mut ages: Vec<u64> = c.images.values().map(|(_, u)| *u).collect();
            ages.sort_unstable();
            let cut = ages[ages.len() / 2];
            c.images.retain(|_, (_, u)| *u > cut);
        }
        c.images.insert(key, (img.clone(), now));
        img
    })
}

/// A coverage mask as RGBA in `color`, straight alpha.
fn colour(mask: &[u8], color: Color) -> Vec<u8> {
    let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let (r, g, b) = (c(color.r), c(color.g), c(color.b));
    let mut out = Vec::with_capacity(mask.len() * 4);
    for &m in mask {
        let a = (f32::from(m) * color.a + 0.5) as u8;
        out.extend_from_slice(&[r, g, b, a]);
    }
    out
}

/// An element `size` logical pixels square showing `icon` in `color`.
pub fn icon<S>(icon: Icon, size: f32, color: Color) -> Element<S> {
    canvas(move |b: Rect, scene, _scale| {
        let side = b.w.min(b.h).round().max(1.0) as u32;
        let img = image(&icon, side, color);
        let x = (b.x + (b.w - side as f32) / 2.0).round() as i32;
        let y = (b.y + (b.h - side as f32) / 2.0).round() as i32;
        scene.image(&img, x, y, 1.0);
    })
    .size(size, size)
    .no_shrink()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: Icon = Icon::fill("M 2 2 H 8 V 8 H 2 Z", 10.0);

    #[test]
    fn a_shape_covers_what_it_encloses_at_any_size() {
        for side in [10, 20, 33] {
            let m = SQUARE.mask(side);
            assert_eq!(m.len(), (side * side) as usize);
            let at = |x: f32, y: f32| {
                let k = side as f32 / 10.0;
                m[(y * k) as usize * side as usize + (x * k) as usize]
            };
            assert_eq!(at(5.0, 5.0), 255, "inside at {side}");
            assert_eq!(at(0.5, 0.5), 0, "outside at {side}");
        }
    }

    #[test]
    fn a_stroke_draws_only_its_line() {
        let ring = Icon::stroke("M 2 2 H 8 V 8 H 2 Z", 10.0, 1.0);
        let m = ring.mask(10);
        assert_eq!(m[5 * 10 + 5], 0, "the middle stays empty");
        assert!(m[2 * 10 + 5] > 100, "the top edge is drawn");
    }

    #[test]
    fn an_icon_is_kept_per_size_and_colour() {
        let red = Color::rgb(0xff0000);
        let a = image(&SQUARE, 12, red);
        let b = image(&SQUARE, 12, red);
        assert_eq!(a.id(), b.id());
        assert_ne!(a.id(), image(&SQUARE, 13, red).id());
        assert_ne!(a.id(), image(&SQUARE, 12, Color::rgb(0x00ff00)).id());
        // Premultiplied red inside.
        let inside = (6 * 12 + 6) * 4;
        assert_eq!(&a.pixels()[inside..inside + 4], &[255, 0, 0, 255]);
    }
}
