// SPDX-License-Identifier: GPL-2.0-or-later
//! Colours for the system light and dark appearances (SPEC GUI-4). The
//! dark palette takes the official client's colours (`gui.md` §1.1); the
//! light one keeps the same arrangement in light greys. The toolkit
//! learns the appearance before the first frame and follows its changes;
//! views take the palette for it from [`Palette::for_view`].

use ossteam_ui::appearance::Appearance;
use ossteam_ui::scene::Color;
use ossteam_ui::window::ViewCx;

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Behind the pages: the library's main pane, Downloads, Settings.
    pub background: Color,
    /// The top bar and the status bar.
    pub chrome: Color,
    /// The library's sidebar and the Settings sections.
    pub sidebar: Color,
    /// The dark band of the App page's action bar and of Downloads.
    pub band: Color,
    /// The sign-in box.
    pub dialog: Color,
    /// Cards and setting rows.
    pub surface: Color,
    /// Secondary buttons, toggles, capsules without art.
    pub surface_raised: Color,
    /// Text fields.
    pub field: Color,
    /// What a control turns to under the pointer.
    pub hover: Color,
    pub border: Color,
    /// The line beside a heading, and between rows.
    pub line: Color,
    pub text: Color,
    pub muted: Color,
    /// Less than muted: placeholders, apps not installed.
    pub faint: Color,
    pub accent: Color,
    /// Where the main buttons' gradient ends.
    pub accent_end: Color,
    /// Where the sign-in button's gradient starts.
    pub accent_light: Color,
    pub on_accent: Color,
    /// Play, online, done.
    pub success: Color,
    pub success_end: Color,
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
            background: Color::rgb(0xeef0f3),
            chrome: Color::rgb(0xdde1e6),
            sidebar: Color::rgb(0xf6f7f9),
            band: Color::rgb(0xe3e7ec),
            dialog: Color::rgb(0xffffff),
            surface: Color::rgb(0xffffff),
            surface_raised: Color::rgb(0xe2e6eb),
            field: Color::rgb(0xe8ebef),
            hover: Color::rgb(0xd5dbe2),
            border: Color::rgb(0xc9cfd6),
            line: Color::rgb(0xcfd4db),
            text: Color::rgb(0x1b1f24),
            muted: Color::rgb(0x56606b),
            faint: Color::rgb(0x8a929c),
            accent: Color::rgb(0x0a84e0),
            accent_end: Color::rgb(0x2867e8),
            accent_light: Color::rgb(0x08a8f0),
            on_accent: Color::rgb(0xffffff),
            success: Color::rgb(0x45b52c),
            success_end: Color::rgb(0x2f9a23),
            on_success: Color::rgb(0xffffff),
            focus_ring: Color::rgb(0x0a6fd0),
            selection: Color::rgb(0xcfe3fa),
            error: Color::rgb(0xc0362c),
            warning: Color::rgb(0x9a6700),
            dark: false,
        }
    }

    pub const fn dark() -> Self {
        Self {
            background: Color::rgb(0x2a2f38),
            chrome: Color::rgb(0x171d25),
            sidebar: Color::rgb(0x24282f),
            band: Color::rgb(0x161a20),
            dialog: Color::rgb(0x191a1e),
            surface: Color::rgb(0x23262e),
            surface_raised: Color::rgb(0x3d4450),
            field: Color::rgb(0x32353c),
            hover: Color::rgb(0x4a5260),
            border: Color::rgb(0x3a3f48),
            line: Color::rgb(0x3d424b),
            text: Color::rgb(0xdcdedf),
            muted: Color::rgb(0x8b929a),
            faint: Color::rgb(0x6c727a),
            accent: Color::rgb(0x1a9fff),
            accent_end: Color::rgb(0x2b6fe8),
            accent_light: Color::rgb(0x06bfff),
            on_accent: Color::rgb(0xffffff),
            success: Color::rgb(0x5bcb3c),
            success_end: Color::rgb(0x3ea52a),
            on_success: Color::rgb(0xffffff),
            focus_ring: Color::rgb(0x8fd0ff),
            selection: Color::rgb(0x3e4e69),
            error: Color::rgb(0xff7b72),
            warning: Color::rgb(0xe3b341),
            dark: true,
        }
    }
}
