// SPDX-License-Identifier: GPL-2.0-or-later
//! The GUI's controls and the pieces pages share. Every control is a tab
//! stop with a focus ring while focus came from the keyboard, and Enter
//! or Space clicks the focused one (the toolkit does that), so all of it
//! is reachable from the keyboard (GUI-4).
//!
//! A control's focus handle is named after its id, so a control that
//! replaces another with the same id (Pause and Resume, Play and Stop)
//! keeps the focus, and so does one disabled while its own action runs.

use ossteam_ui::element::{Element, FocusHandle, ScrollHandle, canvas, panel, text, text_input};
use ossteam_ui::icon::Icon;
use ossteam_ui::scene::{Color, Quad, Rect};
use ossteam_ui::style::{Align, CursorIcon, Edges, Justify, Length, Styled};
use ossteam_ui::text_field::{FieldStyle, TextField};
use ossteam_ui::window::{Cx, ViewCx};

use crate::gui::Gui;
use crate::icons;
use crate::theme::Palette;

pub type El = Element<Gui>;
type Handler = Box<dyn Fn(&mut Gui, &mut Cx<Gui>)>;

/// Text sizes, logical pixels.
pub const TEXT: f32 = 14.0;
pub const SMALL: f32 = 12.0;
/// Section labels.
pub const LABEL: f32 = 11.0;
pub const HEADING: f32 = 16.0;
pub const TITLE: f32 = 22.0;
pub const DISPLAY: f32 = 30.0;
/// The page words of the top bar.
pub const NAV: f32 = 19.0;
pub const SEMIBOLD: u16 = 600;
pub const BOLD: u16 = 700;
/// The corner radius of controls and cards: nearly square (`gui.md` §1.1).
pub const RADIUS: f32 = 3.0;
pub const CARD_RADIUS: f32 = 3.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Primary,
    Secondary,
    Danger,
    /// Play: the one action a game's page is for.
    Success,
    /// No background until hovered; for menu items and small actions.
    Ghost,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    Small,
    #[default]
    Normal,
    Large,
}

/// A push button.
pub struct Button {
    p: Palette,
    id: String,
    label: String,
    kind: Kind,
    size: Size,
    disabled: bool,
    selected: bool,
    full_width: bool,
    block: bool,
    middle: bool,
    icon: Option<Icon>,
    tip: Option<String>,
    focus: Option<FocusHandle>,
    on_click: Option<Handler>,
}

pub fn button(p: Palette, id: impl Into<String>, label: impl Into<String>) -> Button {
    Button {
        p,
        id: id.into(),
        label: label.into(),
        kind: Kind::Primary,
        size: Size::Normal,
        disabled: false,
        selected: false,
        full_width: false,
        block: false,
        middle: false,
        icon: None,
        tip: None,
        focus: None,
        on_click: None,
    }
}

impl Button {
    pub fn secondary(mut self) -> Self {
        self.kind = Kind::Secondary;
        self
    }

    pub fn danger(mut self) -> Self {
        self.kind = Kind::Danger;
        self
    }

    pub fn success(mut self) -> Self {
        self.kind = Kind::Success;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.kind = Kind::Ghost;
        self
    }

    pub fn small(mut self) -> Self {
        self.size = Size::Small;
        self
    }

    pub fn large(mut self) -> Self {
        self.size = Size::Large;
        self
    }

    /// Drawn greyed out, skipped by Tab, and not clickable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the chosen item of a menu or a list of buttons.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// As wide as its parent, its label at the start: a menu item.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// As wide as its parent, its label centred: a form's button.
    pub fn block(mut self) -> Self {
        self.block = true;
        self
    }

    /// Centred across its parent, for a row whose other items are taller.
    /// Otherwise a button sits at the start, so that in a column it keeps
    /// its own width.
    pub fn middle(mut self) -> Self {
        self.middle = true;
        self
    }

    pub fn tooltip(mut self, tip: impl Into<String>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Takes focus through `focus` instead of the handle named after its
    /// id.
    pub fn focus(mut self, focus: FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Gui, &mut Cx<Gui>) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl From<Button> for El {
    fn from(b: Button) -> El {
        let p = b.p;
        // The main buttons are gradients (`gui.md` §1.1); under the
        // pointer they turn to their lighter end, flat.
        let (bg, end, fg, hover) = match b.kind {
            Kind::Primary => (
                p.accent_light,
                Some((p.accent_end, 0.0)),
                p.on_accent,
                p.accent,
            ),
            Kind::Success => (
                p.success,
                Some((p.success_end, 90.0)),
                p.on_success,
                p.success,
            ),
            Kind::Secondary => (p.surface_raised, None, p.text, p.hover),
            Kind::Danger => (p.surface_raised, None, p.error, p.hover),
            Kind::Ghost if b.selected => (p.selection, None, p.text, p.selection),
            Kind::Ghost => (Color::TRANSPARENT, None, p.text, p.hover),
        };
        let (height, pad, font, weight, icon_size) = match b.size {
            Size::Small => (24.0, 8.0, SMALL, 400, 12.0),
            Size::Normal => (30.0, 14.0, TEXT, 400, 14.0),
            Size::Large => (44.0, 26.0, 18.0, 500, 18.0),
        };
        let enabled = !b.disabled;
        let focus = b.focus.unwrap_or_else(|| FocusHandle::named(b.id.as_str()));
        let mut e = panel()
            .id(b.id.as_str())
            .focus(focus)
            .tab_stop(enabled)
            .row()
            .center()
            .gap(if b.size == Size::Large { 12.0 } else { 7.0 })
            .height(height)
            .pad_xy(pad, 0.0)
            .radius(RADIUS)
            .border(2.0, Color::TRANSPARENT);
        e = match end {
            Some((end, angle)) => e.background_gradient(bg, end, angle),
            None => e.background(bg),
        };
        let mut e = e
            .text_color(fg)
            .font_size(font)
            .font_weight(weight)
            .nowrap()
            .no_shrink()
            .focus_style(move |s| s.border_color(p.focus_ring))
            .when(b.full_width, |e| e.fill_width().justify(Justify::Start))
            .when(b.block, |e| e.fill_width())
            .when(!b.full_width && !b.block, |e| {
                e.align_self(if b.middle {
                    Align::Center
                } else {
                    Align::Start
                })
            })
            .when(b.disabled, |e| e.opacity(0.45))
            .when_some(b.tip, |e, t| e.tooltip(t))
            .when_some(b.icon, |e, i| e.child(icons::icon(i, icon_size, fg)))
            .child(text(b.label));
        if enabled && let Some(f) = b.on_click {
            let lighter = matches!(b.kind, Kind::Primary | Kind::Success);
            e = e
                .cursor(CursorIcon::Pointer)
                .hover_style(move |s| {
                    if lighter {
                        s.background(hover).opacity(0.92)
                    } else {
                        s.background(hover)
                    }
                })
                .on_click(f);
        }
        e
    }
}

/// A square button with only an icon, for the lesser actions of a bar.
pub fn icon_button(
    p: Palette,
    id: &str,
    icon: Icon,
    tip: impl Into<String>,
    f: impl Fn(&mut Gui, &mut Cx<Gui>) + 'static,
) -> El {
    let hover = p.hover;
    panel()
        .id(id)
        .focus(FocusHandle::named(id))
        .tab_stop(true)
        .size(32.0, 32.0)
        .no_shrink()
        .center()
        .radius(RADIUS)
        .border(2.0, Color::TRANSPARENT)
        .background(p.surface_raised)
        .cursor(CursorIcon::Pointer)
        .hover_style(move |s| s.background(hover))
        .focus_style(move |s| s.border_color(p.focus_ring))
        .tooltip(tip)
        .on_click(f)
        .child(icons::icon(icon, 16.0, p.text))
}

/// An on/off switch, with its label after it unless the label is empty.
/// It shows the daemon's value, so it changes when that does.
pub struct Switch {
    p: Palette,
    id: String,
    label: String,
    on: bool,
    on_toggle: Option<Handler>,
}

pub fn switch(p: Palette, id: impl Into<String>, label: impl Into<String>, on: bool) -> Switch {
    Switch {
        p,
        id: id.into(),
        label: label.into(),
        on,
        on_toggle: None,
    }
}

impl Switch {
    pub fn on_toggle(mut self, f: impl Fn(&mut Gui, &mut Cx<Gui>) + 'static) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }
}

impl From<Switch> for El {
    fn from(s: Switch) -> El {
        let p = s.p;
        let track = if s.on { p.accent } else { p.surface_raised };
        let knob = panel()
            .size(16.0, 16.0)
            .radius(8.0)
            .background(Color::rgb(0xffffff));
        let mut e = panel()
            .id(s.id.as_str())
            .focus(FocusHandle::named(s.id.as_str()))
            .tab_stop(true)
            .row()
            .align(Align::Center)
            .align_self(Align::Start)
            .no_shrink()
            .gap(10.0)
            .pad(2.0)
            .radius(14.0)
            .border(2.0, Color::TRANSPARENT)
            .focus_style(move |st| st.border_color(p.focus_ring))
            .cursor(CursorIcon::Pointer)
            .child(
                panel()
                    .row()
                    .align(Align::Center)
                    .size(36.0, 20.0)
                    .pad(2.0)
                    .radius(10.0)
                    .background(track)
                    .justify(if s.on { Justify::End } else { Justify::Start })
                    .child(knob),
            )
            .when(!s.label.is_empty(), |e| {
                e.child(text(s.label).font_size(TEXT))
            });
        if let Some(f) = s.on_toggle {
            e = e.on_click(f);
        }
        e
    }
}

/// One option of a list where one is chosen: a marker, a label and a
/// detail line.
pub struct Choice {
    p: Palette,
    id: String,
    label: String,
    detail: Option<String>,
    chosen: bool,
    disabled: bool,
    on_choose: Option<Handler>,
}

pub fn choice(p: Palette, id: impl Into<String>, label: impl Into<String>, chosen: bool) -> Choice {
    Choice {
        p,
        id: id.into(),
        label: label.into(),
        detail: None,
        chosen,
        disabled: false,
        on_choose: None,
    }
}

impl Choice {
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_choose(mut self, f: impl Fn(&mut Gui, &mut Cx<Gui>) + 'static) -> Self {
        self.on_choose = Some(Box::new(f));
        self
    }
}

impl From<Choice> for El {
    fn from(c: Choice) -> El {
        let p = c.p;
        let enabled = !c.disabled;
        let ring = if c.chosen { p.accent } else { p.muted };
        let marker = panel()
            .size(16.0, 16.0)
            .no_shrink()
            .center()
            .margin(Edges {
                top: 2.0,
                ..Edges::default()
            })
            .radius(8.0)
            .border(2.0, ring)
            .when(c.chosen, |m| {
                m.child(panel().size(6.0, 6.0).radius(3.0).background(p.accent))
            });
        let mut words = panel()
            .grow()
            .min_width(0.0)
            .gap(2.0)
            .child(text(c.label).font_size(TEXT));
        if let Some(d) = c.detail {
            words = words.child(text(d).font_size(SMALL).text_color(p.muted));
        }
        let mut e = panel()
            .id(c.id.as_str())
            .focus(FocusHandle::named(c.id.as_str()))
            .tab_stop(enabled)
            .row()
            .align(Align::Start)
            .gap(10.0)
            .pad_xy(10.0, 8.0)
            .radius(RADIUS)
            .border(2.0, Color::TRANSPARENT)
            .focus_style(move |s| s.border_color(p.focus_ring))
            .when(c.chosen, |e| e.background(p.selection))
            .when(c.disabled, |e| e.opacity(0.45))
            .child(marker)
            .child(words);
        if enabled && let Some(f) = c.on_choose {
            let hover = p.hover;
            e = e
                .cursor(CursorIcon::Pointer)
                .when(!c.chosen, |e| e.hover_style(move |s| s.background(hover)))
                .on_click(f);
        }
        e
    }
}

/// A filter that is on or off, drawn as a small toggle button.
pub fn chip(
    p: Palette,
    id: &str,
    label: impl Into<String>,
    on: bool,
    f: impl Fn(&mut Gui, &mut Cx<Gui>) + 'static,
) -> El {
    let hover = if on { p.selection } else { p.hover };
    panel()
        .id(id)
        .focus(FocusHandle::named(id))
        .tab_stop(true)
        .row()
        .center()
        .height(28.0)
        .grow()
        .pad_xy(10.0, 0.0)
        .radius(RADIUS)
        .border(2.0, Color::TRANSPARENT)
        .background(if on { p.selection } else { p.surface })
        .text_color(if on { p.text } else { p.muted })
        .font_size(SMALL)
        .font_weight(500)
        .nowrap()
        .cursor(CursorIcon::Pointer)
        .hover_style(move |s| s.background(hover))
        .focus_style(move |s| s.border_color(p.focus_ring))
        .on_click(f)
        .child(text(label))
}

/// A page of the top bar: its name in large capitals, a count when there
/// is one, and a line under the page shown (`gui.md` §1.1).
pub fn nav_tab(
    p: Palette,
    id: &str,
    label: &str,
    selected: bool,
    count: Option<usize>,
    f: impl Fn(&mut Gui, &mut Cx<Gui>) + 'static,
) -> El {
    let hover = p.accent;
    let colour = if selected { p.accent } else { p.text };
    panel()
        .id(id)
        .focus(FocusHandle::named(id))
        .tab_stop(true)
        .fill_height()
        .pad_xy(10.0, 0.0)
        .radius(RADIUS)
        .border(2.0, Color::TRANSPARENT)
        .text_color(colour)
        .font_size(NAV)
        .font_weight(SEMIBOLD)
        .nowrap()
        .cursor(CursorIcon::Pointer)
        .hover_style(move |s| s.text_color(hover))
        .focus_style(move |s| s.border_color(p.focus_ring))
        .on_click(f)
        .child(panel().grow())
        .child(
            panel()
                .row()
                .align(Align::Center)
                .gap(6.0)
                .child(text(label.to_uppercase()))
                .when_some(count, |d, n| d.child(pill(p, n.to_string(), Tone::Accent))),
        )
        .child(
            panel()
                .fill_width()
                .height(3.0)
                .margin(Edges {
                    top: 2.0,
                    ..Edges::default()
                })
                .background(if selected {
                    p.accent
                } else {
                    Color::TRANSPARENT
                }),
        )
        .child(panel().height(6.0))
}

/// The colour of a pill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Success,
    Warning,
    Error,
}

impl Tone {
    fn color(self, p: Palette) -> Color {
        match self {
            Tone::Neutral => p.muted,
            Tone::Accent => p.accent,
            Tone::Success => p.success,
            Tone::Warning => p.warning,
            Tone::Error => p.error,
        }
    }
}

/// A short word in a tinted rounded box: a state, a count, a kind.
pub fn pill(p: Palette, s: impl Into<String>, tone: Tone) -> El {
    let c = tone.color(p);
    text(s)
        .nowrap()
        .no_shrink()
        .pad_xy(6.0, 1.0)
        .radius(2.0)
        .background(c.with_alpha(if p.dark { 0.18 } else { 0.12 }))
        .text_color(c)
        .font_size(LABEL)
        .font_weight(SEMIBOLD)
}

/// A pill in solid colour, for a badge over artwork.
pub fn badge(s: impl Into<String>, bg: Color, fg: Color) -> El {
    text(s)
        .nowrap()
        .pad_xy(6.0, 1.0)
        .radius(2.0)
        .background(bg)
        .text_color(fg)
        .font_size(LABEL)
        .font_weight(SEMIBOLD)
}

/// A round dot of `size` logical pixels.
pub fn dot(color: Color, size: f32) -> El {
    panel()
        .size(size, size)
        .no_shrink()
        .radius(size / 2.0)
        .background(color)
}

/// A square picture standing in for an account: its first letter on a
/// colour taken from its id.
pub fn avatar(name: &str, id: u64, size: f32) -> El {
    const COLOURS: [u32; 6] = [0x4c6ef5, 0x2f9e44, 0xe8590c, 0xae3ec9, 0x1098ad, 0xd6336c];
    let letter: String = name
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "?".to_owned());
    panel()
        .size(size, size)
        .no_shrink()
        .center()
        .radius((size * 0.08).max(2.0))
        .background(Color::rgb(COLOURS[(id % COLOURS.len() as u64) as usize]))
        .text_color(Color::rgb(0xffffff))
        .font_size((size * 0.45).round())
        .font_weight(SEMIBOLD)
        .child(text(letter))
}

/// A bar filled to `fraction` (0 to 1); `None` draws an empty track, for
/// progress not known yet.
pub fn progress_bar(p: Palette, fraction: Option<f32>) -> El {
    progress_bar_of(p, fraction, 6.0, p.accent)
}

/// A progress bar `height` high, filled in `color`.
pub fn progress_bar_of(p: Palette, fraction: Option<f32>, height: f32, color: Color) -> El {
    let f = fraction.unwrap_or(0.0).clamp(0.0, 1.0);
    panel()
        .row()
        .fill_width()
        .height(height)
        .radius(1.0)
        .background(if p.dark {
            Color::rgb(0x0e1116)
        } else {
            p.hover
        })
        .child(
            panel()
                .width(Length::Fraction(f))
                .fill_height()
                .radius(1.0)
                .background(color),
        )
}

/// A single-line text field. It shows its focus ring whenever it has
/// focus (GUI-4), so it takes the view's context. Sizing applies to its
/// box; [`Field::on_submit`] and [`Field::on_change`] to its text.
pub struct Field {
    outer: El,
    input: El,
    lead: Option<El>,
}

pub fn text_field(
    p: Palette,
    cx: &ViewCx,
    focus: FocusHandle,
    field: impl Fn(&mut Gui) -> &mut TextField + 'static,
) -> Field {
    let style = FieldStyle {
        text: p.text,
        placeholder: p.faint,
        selection: p.accent.with_alpha(0.35),
        caret: p.text,
    };
    let focused = cx.is_focused(focus);
    Field {
        outer: panel()
            .height(38.0)
            .pad_xy(10.0, 0.0)
            .justify(Justify::Center)
            .radius(2.0)
            .border(
                2.0,
                if focused {
                    p.focus_ring
                } else {
                    Color::TRANSPARENT
                },
            )
            .background(p.field),
        input: text_input(focus, style, field).fill_width().font_size(TEXT),
        lead: None,
    }
}

impl Field {
    /// Enter in the field.
    pub fn on_submit(mut self, f: impl Fn(&mut Gui, &mut Cx<Gui>) + 'static) -> Self {
        self.input = self.input.on_submit(f);
        self
    }

    /// The text changed.
    pub fn on_change(mut self, f: impl Fn(&mut Gui, &mut Cx<Gui>) + 'static) -> Self {
        self.input = self.input.on_change(f);
        self
    }

    /// An icon before the text, such as the search's magnifier.
    pub fn icon(mut self, p: Palette, icon: Icon) -> Self {
        self.lead = Some(icons::icon(icon, 16.0, p.muted));
        self
    }

    /// Focus left the field.
    pub fn on_focus_out(mut self, f: impl Fn(&mut Gui, &mut Cx<Gui>) + 'static) -> Self {
        self.input = self.input.on_focus_out(f);
        self
    }
}

impl Styled for Field {
    fn style_mut(&mut self) -> &mut ossteam_ui::style::Style {
        self.outer.style_mut()
    }
}

impl From<Field> for El {
    fn from(f: Field) -> El {
        match f.lead {
            Some(lead) => f
                .outer
                .row()
                .align(Align::Center)
                .gap(8.0)
                .child(lead)
                .child(f.input),
            None => f.outer.child(f.input),
        }
    }
}

/// A field with its label above it, in small capitals.
pub fn labelled(p: Palette, label: impl Into<String>, field: impl Into<El>) -> El {
    panel()
        .gap(6.0)
        .child(
            text(label.into().to_uppercase())
                .font_size(SMALL)
                .font_weight(500)
                .text_color(p.muted),
        )
        .child(field)
}

/// The modules of `data` as rows of dark (true) and light cells, with the
/// four-module quiet zone the standard asks for.
pub fn qr_matrix(data: &str) -> Option<Vec<Vec<bool>>> {
    use qrcode::{Color, EcLevel, QrCode};
    const QUIET: usize = 4;
    let code = QrCode::with_error_correction_level(data, EcLevel::M).ok()?;
    let width = code.width();
    let colors = code.to_colors();
    let full = width + 2 * QUIET;
    let mut rows = vec![vec![false; full]; full];
    for (i, c) in colors.iter().enumerate() {
        rows[QUIET + i / width][QUIET + i % width] = *c == Color::Dark;
    }
    Some(rows)
}

/// The QR code of a login URL in a square of `side` logical pixels, dark
/// on white whatever the appearance, as scanners expect (`gui.md` §4.1).
/// The matrix is computed here; nothing is fetched.
pub fn qr_code(p: Palette, data: &str, side: f32) -> El {
    let Some(rows) = qr_matrix(data) else {
        return error_text(p, "this login URL does not fit in a QR code");
    };
    panel()
        .size(side, side)
        .radius(6.0)
        .clip()
        .background(Color::rgb(0xffffff))
        .child(
            canvas(move |b: Rect, scene, _| {
                // Whole device pixels per module, centred: a scanner wants
                // sharp edges.
                let n = rows.len() as f32;
                let cell = (b.w / n).floor().max(1.0);
                let x0 = b.x + ((b.w - cell * n) / 2.0).floor();
                let y0 = b.y + ((b.h - cell * n) / 2.0).floor();
                for (y, row) in rows.iter().enumerate() {
                    for (x, &dark) in row.iter().enumerate() {
                        if dark {
                            let r =
                                Rect::new(x0 + cell * x as f32, y0 + cell * y as f32, cell, cell);
                            scene.quad(Quad::filled(r, Color::rgb(0)));
                        }
                    }
                }
            })
            .fill(),
        )
}

/// A shade from transparent at the top to `color` at the bottom, for text
/// over artwork. The toolkit has no gradients, so it is drawn as bands
/// of whole device pixels.
pub fn fade(color: Color, strength: f32) -> El {
    canvas(move |b: Rect, scene, _| {
        const BANDS: usize = 48;
        let h = b.h.max(1.0);
        for i in 0..BANDS {
            let y0 = (b.y + h * i as f32 / BANDS as f32).floor();
            let y1 = (b.y + h * (i + 1) as f32 / BANDS as f32).floor();
            if y1 <= y0 {
                continue;
            }
            // Eased, so the top edge does not show.
            let t = (i as f32 + 0.5) / BANDS as f32;
            let a = strength * t * t * (3.0 - 2.0 * t);
            scene.quad(Quad::filled(
                Rect::new(b.x, y0, b.w, y1 - y0),
                color.with_alpha(a),
            ));
        }
    })
}

/// A page section: a small label over its content.
pub fn section(p: Palette, title: impl Into<String>, content: impl Into<El>) -> El {
    panel()
        .gap(10.0)
        .child(section_label(p, title))
        .child(content)
}

/// The small label of a section, in capitals.
pub fn section_label(p: Palette, title: impl Into<String>) -> El {
    text(title.into().to_uppercase())
        .font_size(13.0)
        .font_weight(500)
        .text_color(p.muted)
}

/// A box for a group of controls: no border, nearly square corners.
pub fn card(p: Palette) -> El {
    panel()
        .gap(14.0)
        .pad(16.0)
        .radius(CARD_RADIUS)
        .background(p.surface)
}

/// A card under a heading in small capitals.
pub fn titled_card(p: Palette, title: impl Into<String>) -> El {
    card(p).child(section_label(p, title))
}

/// A heading with a count in grey after it and a line to the right edge:
/// the library's grid and the lists of Downloads.
pub fn heading_line(p: Palette, title: impl Into<String>, count: Option<String>) -> El {
    panel()
        .row()
        .align(Align::Center)
        .gap(10.0)
        .fill_width()
        .child(text(title).font_size(20.0).font_weight(500).nowrap())
        .when_some(count, |d, c| {
            d.child(
                text(format!("({c})"))
                    .font_size(17.0)
                    .text_color(p.muted)
                    .nowrap(),
            )
        })
        .child(
            panel()
                .grow()
                .height(1.0)
                .margin(Edges {
                    left: 6.0,
                    ..Edges::default()
                })
                .background(p.line),
        )
}

/// A thin line between the rows of a list.
pub fn divider(p: Palette) -> El {
    panel()
        .fill_width()
        .height(1.0)
        .no_shrink()
        .background(p.line)
}

/// A label and its value on one line.
pub fn row(p: Palette, label: impl Into<String>, value: impl Into<String>) -> El {
    panel()
        .row()
        .gap(16.0)
        .font_size(TEXT)
        .child(text(label).width(120.0).no_shrink().text_color(p.muted))
        .child(text(value).grow().min_width(0.0))
}

/// A label over a value, for the facts in a row of them.
pub fn stat(p: Palette, label: impl Into<String>, value: impl Into<String>) -> El {
    panel()
        .gap(1.0)
        .no_shrink()
        .child(
            text(label.into().to_uppercase())
                .font_size(13.0)
                .font_weight(500)
                .text_color(p.text)
                .nowrap(),
        )
        .child(text(value).font_size(SMALL).text_color(p.muted).nowrap())
}

pub fn muted(p: Palette, s: impl Into<String>) -> El {
    text(s).font_size(TEXT).text_color(p.muted)
}

/// An error; the page scrolls it into view when it appears near focus
/// (GUI-4).
pub fn error_text(p: Palette, s: impl Into<String>) -> El {
    text(s)
        .font_size(TEXT)
        .text_color(p.error)
        .reveal_when_shown()
}

/// A warning or error in a tinted box.
pub fn callout(p: Palette, s: impl Into<String>, tone: Tone) -> El {
    let c = tone.color(p);
    panel()
        .row()
        .gap(10.0)
        .pad(12.0)
        .radius(RADIUS)
        .background(c.with_alpha(if p.dark { 0.12 } else { 0.08 }))
        .border(1.0, c.with_alpha(0.35))
        .child(
            panel()
                .width(3.0)
                .fill_height()
                .no_shrink()
                .radius(1.5)
                .background(c),
        )
        .child(
            text(s)
                .grow()
                .min_width(0.0)
                .font_size(TEXT)
                .text_color(p.text),
        )
}

/// Something to show where a list is empty: a heading and a line.
pub fn empty_state(p: Palette, heading: impl Into<String>, detail: impl Into<String>) -> El {
    panel()
        .gap(6.0)
        .pad_xy(8.0, 24.0)
        .align(Align::Center)
        .child(
            text(heading)
                .font_size(HEADING)
                .font_weight(SEMIBOLD)
                .text_color(p.muted),
        )
        .child(text(detail).font_size(TEXT).text_color(p.faint))
}

/// Page Up, Page Down, Home and End on a page that scrolls (GUI-4). Tab
/// shows each control, but what comes after the last one, such as the App
/// page's last run, is seen only by scrolling. A text field and the
/// library's grid and list keep these keys: the field takes editing keys
/// first, and their contexts are deeper.
pub mod page_keys {
    use ossteam_ui::keys::KeyBinding;

    pub const CONTEXT: &str = "ScrollingPage";
    /// What a step keeps in sight of the view it leaves.
    const OVERLAP: f32 = 48.0;

    #[derive(Clone, Debug)]
    pub struct PageUp;
    #[derive(Clone, Debug)]
    pub struct PageDown;
    #[derive(Clone, Debug)]
    pub struct Top;
    #[derive(Clone, Debug)]
    pub struct Bottom;

    pub fn bindings() -> Vec<KeyBinding> {
        let ctx = Some(CONTEXT);
        vec![
            KeyBinding::new("page_up", PageUp, ctx),
            KeyBinding::new("page_down", PageDown, ctx),
            KeyBinding::new("home", Top, ctx),
            KeyBinding::new("end", Bottom, ctx),
        ]
    }

    /// The offset a page up leaves a view of `height` at `y` (0 at the
    /// top) with.
    pub fn page_up(y: f32, height: f32) -> f32 {
        (y - step(height)).max(0.0)
    }

    pub fn page_down(y: f32, max: f32, height: f32) -> f32 {
        (y + step(height)).min(max)
    }

    fn step(height: f32) -> f32 {
        (height - OVERLAP).max(OVERLAP)
    }
}

/// A page that scrolls, by wheel and by Page Up, Page Down, Home and End.
pub fn scrolling_page(scroll: &ScrollHandle) -> El {
    use page_keys::{Bottom, PageDown, PageUp, Top};
    let s = scroll.clone();
    let (up, down, top, bottom) = (s.clone(), s.clone(), s.clone(), s);
    panel()
        .grow()
        .min_height(0.0)
        .scroll_y(scroll)
        .key_context(page_keys::CONTEXT)
        .on_action(move |_: &mut Gui, _: &PageUp, _| {
            up.set_offset(page_keys::page_up(up.offset(), up.viewport().h));
        })
        .on_action(move |_: &mut Gui, _: &PageDown, _| {
            let to = page_keys::page_down(down.offset(), down.max_offset(), down.viewport().h);
            down.set_offset(to);
        })
        .on_action(move |_: &mut Gui, _: &Top, _| top.set_offset(0.0))
        .on_action(move |_: &mut Gui, _: &Bottom, _| bottom.set_offset(bottom.max_offset()))
}

/// An id for a control about `n` (a job, an app): `name-n`.
pub fn id(name: &str, n: impl std::fmt::Display) -> String {
    format!("{name}-{n}")
}

#[cfg(test)]
mod tests {
    use super::page_keys::{page_down, page_up};
    use super::qr_matrix;

    #[test]
    fn a_page_keeps_some_of_the_view_it_leaves() {
        assert_eq!(page_down(0., 1000., 400.), 352.);
        assert_eq!(page_up(500., 400.), 148.);
    }

    #[test]
    fn a_page_stops_at_either_end() {
        assert_eq!(page_down(900., 1000., 400.), 1000.);
        assert_eq!(page_down(0., 0., 400.), 0.);
        assert_eq!(page_up(100., 400.), 0.);
    }

    #[test]
    fn a_view_shorter_than_the_overlap_still_moves() {
        assert_eq!(page_down(0., 1000., 20.), 48.);
    }

    #[test]
    fn a_login_url_has_a_square_matrix_with_a_quiet_zone() {
        let m = qr_matrix("https://s.team/q/1/1234567890123456789").unwrap();
        assert!(m.iter().all(|row| row.len() == m.len()));
        assert!(m[0].iter().all(|&c| !c));
        // The top left finder pattern starts after the quiet zone.
        assert!(m[4][4] && m[4][10] && m[10][4]);
        assert!(!m[5][5]);
    }
}
