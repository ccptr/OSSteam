// SPDX-License-Identifier: GPL-2.0-or-later
//! The GUI's icons (`gui.md` §1.1): simple shapes of ossteam's own, in a
//! 16-unit box, drawn by `ossteam_ui::icon`.

use ossteam_ui::icon::Icon;
use ossteam_ui::scene::Color;

use crate::widgets::El;

pub const PLAY: Icon = Icon::fill("M 4 2.5 L 13.5 8 L 4 13.5 Z", 16.0);
pub const STOP: Icon = Icon::fill("M 3.5 3.5 H 12.5 V 12.5 H 3.5 Z", 16.0);
pub const GRID: Icon = Icon::fill(
    "M 1.5 1.5 H 7 V 7 H 1.5 Z M 9 1.5 H 14.5 V 7 H 9 Z M 1.5 9 H 7 V 14.5 H 1.5 Z M 9 9 H 14.5 V 14.5 H 9 Z",
    16.0,
);
pub const SEARCH: Icon = Icon::stroke(
    "M 10.2 10.2 L 14 14 M 11.5 6.75 A 4.75 4.75 0 1 1 2 6.75 A 4.75 4.75 0 1 1 11.5 6.75 Z",
    16.0,
    1.6,
);
pub const CHEVRON_DOWN: Icon = Icon::stroke("M 4 6 L 8 10 L 12 6", 16.0, 1.8);
pub const BACK: Icon = Icon::stroke("M 10 3 L 5 8 L 10 13", 16.0, 2.0);
pub const PLUS: Icon = Icon::stroke("M 8 2.5 V 13.5 M 2.5 8 H 13.5", 16.0, 1.8);
pub const DOWNLOAD: Icon = Icon::stroke(
    "M 8 2 V 10 M 4.5 6.5 L 8 10 L 11.5 6.5 M 2.5 13.5 H 13.5",
    16.0,
    1.7,
);
pub const CHECK: Icon = Icon::stroke("M 3 8.5 L 6.5 12 L 13 4.5", 16.0, 2.0);
pub const RATE: Icon = Icon::fill(
    "M 2 10 H 4.5 V 14 H 2 Z M 6.75 6 H 9.25 V 14 H 6.75 Z M 11.5 2 H 14 V 14 H 11.5 Z",
    16.0,
);
pub const CLOCK: Icon = Icon::stroke(
    "M 14 8 A 6 6 0 1 1 2 8 A 6 6 0 1 1 14 8 Z M 8 4.5 V 8 L 10.5 9.5",
    16.0,
    1.5,
);
pub const FOLDER: Icon = Icon::fill("M 1.5 3 H 6 L 7.5 4.5 H 14.5 V 13 H 1.5 Z", 16.0);
pub const LAYERS: Icon = Icon::stroke(
    "M 8 2 L 14 5 L 8 8 L 2 5 Z M 2 8 L 8 11 L 14 8 M 2 11 L 8 14 L 14 11",
    16.0,
    1.4,
);
pub const TARGET: Icon = Icon::stroke(
    "M 13.5 8 A 5.5 5.5 0 1 1 2.5 8 A 5.5 5.5 0 1 1 13.5 8 Z M 10 8 A 2 2 0 1 1 6 8 A 2 2 0 1 1 10 8 Z",
    16.0,
    1.5,
);
pub const USER: Icon = Icon::fill(
    "M 11 5 A 3 3 0 1 1 5 5 A 3 3 0 1 1 11 5 Z M 2 14.5 C 2 11 4.5 9.5 8 9.5 C 11.5 9.5 14 11 14 14.5 Z",
    16.0,
);
pub const SERVER: Icon = Icon::stroke(
    "M 2 2.5 H 14 V 7 H 2 Z M 2 9 H 14 V 13.5 H 2 Z M 4.5 4.75 H 5.5 M 4.5 11.25 H 5.5",
    16.0,
    1.4,
);
pub const SHIELD_CHECK: Icon = Icon::stroke(
    "M 8 1.5 L 13.5 3.5 V 8 C 13.5 11 11 13.5 8 14.5 C 5 13.5 2.5 11 2.5 8 V 3.5 Z M 5.5 8 L 7.25 9.75 L 10.5 6.25",
    16.0,
    1.4,
);
pub const TRASH: Icon = Icon::stroke(
    "M 2.5 4 H 13.5 M 6 4 V 2.5 H 10 V 4 M 4 4 L 4.8 14 H 11.2 L 12 4 M 6.75 6.5 V 11.5 M 9.25 6.5 V 11.5",
    16.0,
    1.3,
);

/// `icon` `size` points square in `color`.
pub fn icon(icon: Icon, size: f32, color: Color) -> El {
    ossteam_ui::icon::icon(icon, size, color)
}
