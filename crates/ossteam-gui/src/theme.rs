// SPDX-License-Identifier: GPL-2.0-or-later
//! Colours for the system light and dark appearances (SPEC GUI-4). The
//! toolkit learns the appearance before the first frame and follows its
//! changes; views take the palette for it from [`Palette::for_view`].

use ossteam_ui::appearance::Appearance;
use ossteam_ui::scene::Color;
use ossteam_ui::window::ViewCx;

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Behind the pages.
    pub background: Color,
    /// The top bar, the library's sidebar and the status bar.
    pub chrome: Color,
    /// Cards.
    pub surface: Color,
    /// Fields, secondary buttons, capsules without art.
    pub surface_raised: Color,
    /// What a control turns to under the pointer.
    pub hover: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    /// Less than muted: placeholders, apps not installed.
    pub faint: Color,
    pub accent: Color,
    pub on_accent: Color,
    /// Play, online, done.
    pub success: Color,
    pub on_success: Color,
    pub focus_ring: Color,
    pub selection: Color,
    pub error: Color,
    pub warning: Color,
    /// Whether this is the dark palette, for the few things drawn
    /// differently, such as the shade over artwork.
    pub dark: bool,
}

impl Palette {
    /// The palette for the window's appearance; light when the system
    /// has not said.
    pub fn for_view(cx: &ViewCx) -> Self {
        match cx.appearance {
            Some(Appearance::Dark) => Self::dark(),
            Some(Appearance::Light) | None => Self::light(),
        }
    }

    pub const fn light() -> Self {
        Self {
            background: Color::rgb(0xf4f5f7),
            chrome: Color::rgb(0xe9ecf0),
            surface: Color::rgb(0xffffff),
            surface_raised: Color::rgb(0xeef0f3),
            hover: Color::rgb(0xe1e5ea),
            border: Color::rgb(0xd6dae0),
            text: Color::rgb(0x15181d),
            muted: Color::rgb(0x56606d),
            faint: Color::rgb(0x8a929d),
            accent: Color::rgb(0x2563eb),
            on_accent: Color::rgb(0xffffff),
            success: Color::rgb(0x1a7f37),
            on_success: Color::rgb(0xffffff),
            focus_ring: Color::rgb(0x1d4ed8),
            selection: Color::rgb(0xd9e5ff),
            error: Color::rgb(0xc0362c),
            warning: Color::rgb(0x9a6700),
            dark: false,
        }
    }

    pub const fn dark() -> Self {
        Self {
            background: Color::rgb(0x121419),
            chrome: Color::rgb(0x0c0e12),
            surface: Color::rgb(0x1a1d23),
            surface_raised: Color::rgb(0x23272f),
            hover: Color::rgb(0x2b3039),
            border: Color::rgb(0x2a2e37),
            text: Color::rgb(0xe9ebef),
            muted: Color::rgb(0x9aa2ae),
            faint: Color::rgb(0x6b7380),
            accent: Color::rgb(0x4c8dff),
            on_accent: Color::rgb(0xffffff),
            success: Color::rgb(0x2ea043),
            on_success: Color::rgb(0xffffff),
            focus_ring: Color::rgb(0x9cc2ff),
            selection: Color::rgb(0x1c3156),
            error: Color::rgb(0xff7b72),
            warning: Color::rgb(0xe3b341),
            dark: true,
        }
    }
}
