// SPDX-License-Identifier: GPL-2.0-or-later
//! The Library page (`gui.md` §4.2): a sidebar with the search, the
//! filters and the list of apps, beside either the grid of capsules or
//! the App page of the app chosen.

use std::rc::Rc;
use std::time::Duration;

use ossteam_ipc::v1::{self, AssetKind};
use ossteam_ui::element::{FocusHandle, ScrollHandle, image, list, panel, text};
use ossteam_ui::keys::KeyBinding;
use ossteam_ui::scene::Color;
use ossteam_ui::style::{Align, CursorIcon, Edges, Justify, Length, Styled};
use ossteam_ui::text_field::TextField;
use ossteam_ui::window::{Cx, Timer, ViewCx};

use crate::bench::LibraryBench;
use crate::format;
use crate::gui::{Gui, Page};
use crate::icons::{self, icon};
use crate::model::{Asset, Model};
use crate::store::LibraryQuery;
use crate::theme::Palette;
use crate::thumbnails::{Fit, Thumbnail};
use crate::widgets::{
    self, El, SEMIBOLD, SMALL, Tone, badge, chip, empty_state, heading_line, muted, pill,
    text_field,
};

const LIST_CONTEXT: &str = "LibraryList";
const GRID_CONTEXT: &str = "LibraryGrid";
/// The search waits this long after the last key press (§4.2).
const SEARCH_DELAY: Duration = Duration::from_millis(150);
/// An app the arrows chose in the list opens once they rest this long.
const OPEN_DELAY: Duration = Duration::from_millis(150);
pub const SIDEBAR_WIDTH: f32 = 272.0;
/// Capsules are 600 × 900 images, shown without names (`gui.md` §1.1).
pub const ART_WIDTH: f32 = 150.0;
pub const ART_HEIGHT: f32 = 225.0;
/// Around a capsule: room for its selection ring.
const CELL_PAD: f32 = 3.0;
pub const CELL_WIDTH: f32 = ART_WIDTH + 2.0 * CELL_PAD;
pub const CELL_HEIGHT: f32 = ART_HEIGHT + 2.0 * CELL_PAD;
pub const GAP: f32 = 15.0;
/// The grid's padding, each side.
const PAD: f32 = 24.0;
/// The selection's ring around a capsule's art.
const BORDER: f32 = 2.0;
pub const LIST_ROW: f32 = 28.0;
/// The rows Page Up and Page Down move by in the grid; the list moves by
/// [`LIST_PAGE`].
const PAGE_ROWS: usize = 3;
const LIST_PAGE: usize = 12;

#[derive(Clone, Debug)]
struct SelectLeft;
#[derive(Clone, Debug)]
struct SelectRight;
#[derive(Clone, Debug)]
struct SelectUp;
#[derive(Clone, Debug)]
struct SelectDown;
#[derive(Clone, Debug)]
struct SelectFirst;
#[derive(Clone, Debug)]
struct SelectLast;
#[derive(Clone, Debug)]
struct PageUp;
#[derive(Clone, Debug)]
struct PageDown;
#[derive(Clone, Debug)]
struct Open;

pub fn bindings() -> Vec<KeyBinding> {
    let mut b = Vec::new();
    for ctx in [Some(LIST_CONTEXT), Some(GRID_CONTEXT)] {
        b.extend([
            KeyBinding::new("up", SelectUp, ctx),
            KeyBinding::new("down", SelectDown, ctx),
            KeyBinding::new("home", SelectFirst, ctx),
            KeyBinding::new("end", SelectLast, ctx),
            KeyBinding::new("page_up", PageUp, ctx),
            KeyBinding::new("page_down", PageDown, ctx),
            KeyBinding::new("enter", Open, ctx),
        ]);
    }
    b.push(KeyBinding::new("left", SelectLeft, Some(GRID_CONTEXT)));
    b.push(KeyBinding::new("right", SelectRight, Some(GRID_CONTEXT)));
    b
}

/// The two views of the apps: the sidebar's list and the grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pane {
    #[default]
    Grid,
    List,
}

pub struct LibraryPage {
    search: TextField,
    installed_only: bool,
    updates_only: bool,
    /// The selected app, for the arrows, Enter and Ctrl-Enter (§6); the
    /// list and the grid share it.
    pub selected: Option<u32>,
    pub grid_scroll: ScrollHandle,
    pub list_scroll: ScrollHandle,
    search_timer: Option<Timer>,
    open_timer: Option<Timer>,
    /// Enter in the search: once the library answers it, its first app is
    /// selected, unless the one selected is among the results.
    select_first: bool,
    /// The library scroll of `OSSTEAM_GUI_BENCH` (`gui.md` §7).
    pub bench: Option<LibraryBench>,
}

impl Default for LibraryPage {
    fn default() -> Self {
        Self {
            search: TextField::new("Search", widgets::TEXT),
            installed_only: false,
            updates_only: false,
            selected: None,
            grid_scroll: ScrollHandle::new(),
            list_scroll: ScrollHandle::new(),
            search_timer: None,
            open_timer: None,
            select_first: false,
            bench: LibraryBench::wanted(),
        }
    }
}

impl LibraryPage {
    pub fn scroll(&self, pane: Pane) -> &ScrollHandle {
        match pane {
            Pane::Grid => &self.grid_scroll,
            Pane::List => &self.list_scroll,
        }
    }
}

/// The sidebar's list; arrows move the selection while it has focus.
pub fn items_focus() -> FocusHandle {
    FocusHandle::named("library-items")
}

/// The grid, shown while no App page is.
pub fn grid_focus() -> FocusHandle {
    FocusHandle::named("library-grid")
}

pub fn search_focus() -> FocusHandle {
    FocusHandle::named("library-search")
}

pub fn before_view(g: &mut Gui, cx: &mut Cx<Gui>) {
    select_first_result(g);
    crate::bench::library_before_view(g, cx);
}

/// Selects the first result of a search Enter submitted, once the
/// library is the answer to it, so a second Enter opens it.
fn select_first_result(g: &mut Gui) {
    if !g.library.select_first {
        return;
    }
    let Some(lib) = g.model().and_then(|m| {
        let s = &m.store;
        (s.library_for == s.library_query).then(|| s.library.clone())
    }) else {
        return;
    };
    g.library.select_first = false;
    let Some(lib) = lib else {
        return;
    };
    let apps = shown(g, &lib);
    let kept = g
        .library
        .selected
        .is_some_and(|id| apps.iter().any(|&i| lib.apps[i].app_id == id));
    if !kept && let Some(&first) = apps.first() {
        g.library.selected = Some(lib.apps[first].app_id);
        g.library.list_scroll.reveal_row(0);
        g.library.grid_scroll.reveal_row(0);
    }
}

fn query_now(g: &mut Gui) {
    g.library.search_timer = None;
    let q = LibraryQuery {
        filter: g.library.search.text().to_owned(),
        installed_only: g.library.installed_only,
    };
    if let Some(m) = g.model_mut() {
        m.set_library_query(q);
    }
}

/// The apps shown: indexes into `ListApps`, less those the Updates filter
/// drops.
fn shown(g: &Gui, lib: &v1::ListAppsResponse) -> Rc<Vec<usize>> {
    let only = g.library.updates_only;
    Rc::new(
        lib.apps
            .iter()
            .enumerate()
            .filter(|(_, a)| !only || a.update_available)
            .map(|(i, _)| i)
            .collect(),
    )
}

/// Columns of the grid in a window `width` logical pixels wide.
pub fn columns(width: f32) -> usize {
    let width = width - SIDEBAR_WIDTH - 2.0 * PAD;
    ((width + GAP) / (CELL_WIDTH + GAP)).floor().max(1.0) as usize
}

fn move_selection(
    g: &mut Gui,
    cx: &mut Cx<Gui>,
    pane: Pane,
    f: impl Fn(usize, usize, usize) -> usize,
) {
    let Some(lib) = g.model().and_then(|m| m.store.library.clone()) else {
        return;
    };
    let apps = shown(g, &lib);
    if apps.is_empty() {
        return;
    }
    let grid_cols = columns(cx.viewport().0);
    let cols = match pane {
        Pane::Grid => grid_cols,
        Pane::List => 1,
    };
    let current = g
        .library
        .selected
        .and_then(|id| apps.iter().position(|&i| lib.apps[i].app_id == id));
    let next = match current {
        Some(i) => f(i, cols, apps.len()).min(apps.len() - 1),
        None => 0,
    };
    let id = lib.apps[apps[next]].app_id;
    let changed = g.library.selected != Some(id);
    g.library.selected = Some(id);
    g.library.list_scroll.reveal_row(next);
    g.library.grid_scroll.reveal_row(next / grid_cols);
    // In the list, the page beside it follows the selection once the
    // arrows rest.
    if pane == Pane::List && changed {
        g.library.open_timer = Some(cx.after(OPEN_DELAY, move |g: &mut Gui, cx| {
            g.library.open_timer = None;
            // Not if the window went to another page meanwhile.
            let here = g.page == Page::Library && !g.showing_login();
            if here
                && g.library.selected == Some(id)
                && g.app.as_ref().is_none_or(|a| a.app_id != id)
            {
                g.open_app(id, false, cx);
            }
        }));
    }
}

/// Enter: the selected app's page, with the focus.
fn open_selected(g: &mut Gui, cx: &mut Cx<Gui>) {
    g.library.open_timer = None;
    if let Some(id) = g.library.selected {
        if g.app.as_ref().is_some_and(|a| a.app_id == id) {
            cx.focus_from_keyboard(super::app::page_focus());
        } else {
            g.open_app(id, true, cx);
        }
    }
}

/// A click on an app in the list: its page opens and the list keeps the
/// focus, so the arrows go on from there.
fn clicked_in_list(g: &mut Gui, cx: &mut Cx<Gui>, app_id: u32) {
    g.library.selected = Some(app_id);
    g.library.open_timer = None;
    if g.app.as_ref().is_none_or(|a| a.app_id != app_id) {
        g.open_app(app_id, false, cx);
    }
    cx.focus(items_focus());
}

fn clicked_in_grid(g: &mut Gui, cx: &mut Cx<Gui>, app_id: u32) {
    g.library.selected = Some(app_id);
    g.open_app(app_id, true, cx);
}

/// The loading state and packages without info (§4.2).
fn status_line(lib: &v1::ListAppsResponse, p: Palette) -> Option<El> {
    let mut parts = panel().gap(4.0).pad_xy(16.0, 0.0).font_size(SMALL);
    let mut any = false;
    if !lib.complete {
        parts = parts.child(text("The library is still loading.").text_color(p.muted));
        any = true;
    }
    if !lib.packages_without_info.is_empty() {
        let ids = lib
            .packages_without_info
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        let n = lib.packages_without_info.len();
        let words = format!("{n} package{} without info", if n == 1 { "" } else { "s" });
        parts = parts.child(
            text(words)
                .text_color(p.muted)
                .id("packages-without-info")
                .tooltip(format!("Packages: {ids}")),
        );
        any = true;
    }
    any.then_some(parts)
}

/// An app's name, or its id while its info is not available.
fn name(a: &v1::AppSummary) -> String {
    if a.name.is_empty() {
        format!("App {}", a.app_id)
    } else {
        a.name.clone()
    }
}

/// What an app is doing, for its row and its capsule: running, a job's
/// progress or state, or an update waiting.
fn activity(m: &Model, a: &v1::AppSummary) -> Option<(String, Tone)> {
    let store = &m.store;
    if store.running.contains_key(&a.app_id) {
        return Some(("Running".to_owned(), Tone::Success));
    }
    if let Some(j) = store.unfinished_job(a.app_id) {
        let words = match j.state() {
            v1::JobState::Running => j
                .progress
                .as_ref()
                .and_then(format::fraction)
                .map(|f| format!("{:.0}%", f * 100.))
                .unwrap_or_else(|| format::kind(j.kind()).to_owned()),
            s => format::state(s).to_owned(),
        };
        let tone = if j.state() == v1::JobState::Failed {
            Tone::Error
        } else {
            Tone::Accent
        };
        return Some((words, tone));
    }
    a.update_available
        .then(|| ("Update".to_owned(), Tone::Warning))
}

fn sidebar(g: &Gui, lib: Option<&v1::ListAppsResponse>, p: Palette, cx: &ViewCx) -> El {
    let page = &g.library;
    let apps = lib.map(|l| shown(g, l));
    let count = apps.as_ref().map_or(0, |a| a.len());
    let total = lib.map_or(0, |l| l.apps.len());
    let search = text_field(p, cx, search_focus(), |g: &mut Gui| &mut g.library.search)
        .icon(p, icons::SEARCH)
        .fill_width()
        .height(32.0)
        .on_change(|g, cx| {
            g.library.search_timer = Some(cx.after(SEARCH_DELAY, |g, _| query_now(g)));
        })
        .on_submit(|g, cx| {
            query_now(g);
            g.library.select_first = true;
            cx.focus_from_keyboard(items_focus());
        });
    let filters = panel()
        .row()
        .gap(6.0)
        .child(chip(
            p,
            "installed-only",
            "Installed",
            page.installed_only,
            |g, _| {
                g.library.installed_only = !g.library.installed_only;
                query_now(g);
            },
        ))
        .child(chip(
            p,
            "updates-only",
            "Updates",
            page.updates_only,
            |g, _| {
                g.library.updates_only = !g.library.updates_only;
            },
        ));
    let home_selected = g.app.is_none();
    let hover = p.hover;
    // All apps: a wide button with the grid's icon, lighter while the
    // grid shows.
    let home = panel()
        .id("library-home")
        .focus(FocusHandle::named("library-home"))
        .tab_stop(true)
        .row()
        .align(Align::Center)
        .gap(10.0)
        .height(32.0)
        .pad_xy(10.0, 0.0)
        .radius(widgets::RADIUS)
        .border(2.0, Color::TRANSPARENT)
        .background(if home_selected {
            p.surface_raised
        } else {
            p.surface
        })
        .font_size(widgets::TEXT)
        .cursor(CursorIcon::Pointer)
        .hover_style(move |s| s.background(hover))
        .focus_style(move |s| s.border_color(p.focus_ring))
        .on_click(|g: &mut Gui, cx: &mut Cx<Gui>| g.back_to_library(cx))
        .child(icon(icons::GRID, 14.0, p.text))
        .child(text("All apps").grow())
        .child(text(count.to_string()).font_size(SMALL).text_color(p.muted));
    let ring = p.focus_ring;
    let body: El = match apps {
        None => panel().pad(12.0).child(muted(p, "Reading the library…")),
        Some(apps) if apps.is_empty() => panel().pad(12.0).child(muted(p, "No apps match.")),
        Some(apps) => app_list(apps, &page.list_scroll),
    };
    // The list's heading: what it shows of how many (`gui.md` §1.1).
    let heading = panel()
        .row()
        .align(Align::Center)
        .gap(6.0)
        .pad_xy(12.0, 0.0)
        .height(26.0)
        .font_size(SMALL)
        .child(panel().width(8.0).height(1.0).background(p.muted))
        .child(
            text(if g.library.updates_only {
                "UPDATES"
            } else if g.library.installed_only {
                "INSTALLED"
            } else {
                "ALL"
            })
            .font_weight(500)
            .text_color(p.text),
        )
        .child(text(format!("({count}/{total})")).text_color(p.faint));
    panel()
        .width(SIDEBAR_WIDTH)
        .no_shrink()
        .fill_height()
        .background(p.sidebar)
        .border_sides(
            Edges {
                right: 1.0,
                ..Edges::default()
            },
            if p.dark {
                Color::rgb(0x16181b)
            } else {
                p.border
            },
        )
        .child(
            panel()
                .gap(8.0)
                .padding(Edges {
                    top: 8.0,
                    left: 6.0,
                    right: 6.0,
                    bottom: 6.0,
                })
                .child(home)
                .child(filters)
                .child(search),
        )
        .when_some(lib.and_then(|l| status_line(l, p)), |d, s| {
            d.child(panel().pad_xy(0.0, 6.0).child(s))
        })
        .child(heading)
        .child(
            panel()
                .id("library-items")
                .focus(items_focus())
                .tab_stop(true)
                .key_context(LIST_CONTEXT)
                .on_action(|g: &mut Gui, _: &SelectUp, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::List, |i, _, _| i.saturating_sub(1))
                })
                .on_action(|g: &mut Gui, _: &SelectDown, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::List, |i, _, _| i + 1)
                })
                .on_action(|g: &mut Gui, _: &SelectFirst, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::List, |_, _, _| 0)
                })
                .on_action(|g: &mut Gui, _: &SelectLast, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::List, |_, _, n| n - 1)
                })
                .on_action(|g: &mut Gui, _: &PageUp, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::List, |i, _, _| i.saturating_sub(LIST_PAGE))
                })
                .on_action(|g: &mut Gui, _: &PageDown, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::List, |i, _, _| i + LIST_PAGE)
                })
                .on_action(|g: &mut Gui, _: &Open, cx: &mut Cx<Gui>| open_selected(g, cx))
                .grow()
                .min_height(0.0)
                .margin(Edges {
                    bottom: 4.0,
                    ..Edges::default()
                })
                .border(2.0, Color::TRANSPARENT)
                .focus_style(move |s| s.border_color(ring))
                .child(body),
        )
}

fn app_list(apps: Rc<Vec<usize>>, scroll: &ScrollHandle) -> El {
    list(scroll, apps.len(), move |g: &Gui, i, cx: &ViewCx| {
        let p = Palette::for_view(cx);
        let (Some(m), Some(a)) = (
            g.model(),
            g.model()
                .and_then(|m| m.store.library.as_ref())
                .and_then(|lib| lib.apps.get(apps[i])),
        ) else {
            return panel().height(LIST_ROW);
        };
        let id = a.app_id;
        let selected = g.library.selected == Some(id);
        let open = g.app.as_ref().is_some_and(|x| x.app_id == id);
        let hover = p.hover;
        let colour = if a.installed || selected {
            p.text
        } else {
            p.faint
        };
        panel()
            .id(("library-row", u64::from(id)))
            .height(LIST_ROW)
            .row()
            .align(Align::Center)
            .gap(8.0)
            .pad_xy(14.0, 0.0)
            .cursor(CursorIcon::Pointer)
            .when(selected, |d| d.background(p.selection))
            .when(!selected, |d| d.hover_style(move |s| s.background(hover)))
            .on_click(move |g, cx| clicked_in_list(g, cx, id))
            .child(
                text(name(a))
                    .grow()
                    .min_width(0.0)
                    .clip()
                    .nowrap()
                    .font_size(13.0)
                    .font_weight(if open { SEMIBOLD } else { 400 })
                    .text_color(colour),
            )
            .when_some(activity(m, a), |d, (w, tone)| d.child(pill(p, w, tone)))
    })
    .fill()
}

fn capsule(g: &Gui, m: &Model, a: &v1::AppSummary, selected: bool, p: Palette, scale: f32) -> El {
    let id = a.app_id;
    let asset = if a.has_info {
        m.asset(id, AssetKind::Capsule, scale > 1.0)
    } else {
        Asset::Missing
    };
    // The image fills the art box inside its border.
    let inner = (ART_WIDTH - 2.0 * BORDER, ART_HEIGHT - 2.0 * BORDER);
    let image_now = match asset {
        Asset::Ready(path) => {
            let size = (
                (inner.0 * scale).round() as u32,
                (inner.1 * scale).round() as u32,
            );
            g.capsules.get(&path, size, Fit::Cover)
        }
        Asset::Waiting => Thumbnail::Loading,
        Asset::Missing => Thumbnail::Failed,
    };
    // Without art, the name stands in for it (`gui.md` §4.2).
    let art_body = match image_now {
        Thumbnail::Ready(img) => image(img).radius(2.0),
        Thumbnail::Loading | Thumbnail::Failed => panel()
            .fill()
            .pad(14.0)
            .justify(Justify::Center)
            .align(Align::Center)
            .background_gradient(
                p.surface_raised,
                if p.dark {
                    Color::rgb(0x1f3a5c)
                } else {
                    p.hover
                },
                90.0,
            )
            .font_size(widgets::HEADING)
            .font_weight(500)
            .text_color(p.text)
            .child(text(name(a))),
    };
    let badge_el = activity(m, a).map(|(w, tone)| {
        let bg = match tone {
            Tone::Success => p.success,
            Tone::Warning => p.warning,
            Tone::Error => p.error,
            _ => p.accent,
        };
        // The dark palette's warning is a light yellow.
        let fg = if tone == Tone::Warning && p.dark {
            0x1b1300
        } else {
            0xffffff
        };
        badge(w, bg, Color::rgb(fg)).absolute().inset(Edges {
            top: Length::Px(8.0),
            left: Length::Px(8.0),
            ..Edges::all(Length::Auto)
        })
    });
    let art = panel()
        .size(ART_WIDTH, ART_HEIGHT)
        .no_shrink()
        .radius(widgets::RADIUS)
        .clip()
        .background(p.surface_raised)
        .border(
            BORDER,
            if selected {
                p.focus_ring
            } else {
                Color::TRANSPARENT
            },
        )
        .child(art_body)
        .when_some(badge_el, |d, b| d.child(b));
    let hover = p.hover;
    panel()
        .id(("capsule", u64::from(id)))
        .size(CELL_WIDTH, CELL_HEIGHT)
        .no_shrink()
        .pad(CELL_PAD)
        .radius(widgets::RADIUS + CELL_PAD)
        .cursor(CursorIcon::Pointer)
        .tooltip(name(a))
        .when(selected, |d| d.background(p.accent))
        .when(!selected, |d| d.hover_style(move |s| s.background(hover)))
        .on_click(move |g, cx| clicked_in_grid(g, cx, id))
        .child(art)
}

fn grid(apps: Rc<Vec<usize>>, cols: usize, scroll: &ScrollHandle) -> El {
    let rows = apps.len().div_ceil(cols);
    list(scroll, rows, move |g: &Gui, row, cx: &ViewCx| {
        let p = Palette::for_view(cx);
        let mut r = panel().row().gap(GAP).padding(Edges {
            bottom: GAP,
            ..Edges::default()
        });
        let (Some(m), Some(lib)) = (g.model(), g.model().and_then(|m| m.store.library.as_ref()))
        else {
            return r;
        };
        for &i in &apps[row * cols..((row + 1) * cols).min(apps.len())] {
            let a = &lib.apps[i];
            let selected = g.library.selected == Some(a.app_id);
            r = r.child(capsule(g, m, a, selected, p, cx.scale));
        }
        r
    })
    .fill()
}

/// The grid of capsules, shown beside the sidebar while no App page is.
fn home(g: &Gui, lib: Option<&v1::ListAppsResponse>, p: Palette, cx: &ViewCx) -> El {
    let apps = lib.map(|l| shown(g, l));
    let n = apps.as_ref().map_or(0, |a| a.len());
    let heading = match (g.library.installed_only, g.library.updates_only) {
        (_, true) => "Updates",
        (true, false) => "Installed",
        (false, false) => "All apps",
    };
    let installed = lib.map_or(0, |l| l.apps.iter().filter(|a| a.installed).count());
    let count = lib.map(|_| format!("{n}, {installed} installed"));
    let body: El = match apps {
        None => empty_state(p, "Reading the library…", "ossteamd is listing the apps."),
        Some(apps) if apps.is_empty() => {
            let detail = if g.library.search.text().is_empty() {
                "Turn a filter off to see more."
            } else {
                "Nothing matches the search."
            };
            empty_state(p, "No apps match", detail)
        }
        Some(apps) => grid(apps, columns(cx.width), &g.library.grid_scroll),
    };
    let ring = p.focus_ring;
    panel()
        .fill()
        .gap(14.0)
        .padding(Edges {
            top: 18.0,
            left: PAD - 4.0,
            right: PAD - 4.0,
            bottom: 0.0,
        })
        .child(
            panel()
                .pad_xy(4.0, 0.0)
                .child(heading_line(p, heading, count)),
        )
        .child(
            panel()
                .id("library-grid")
                .focus(grid_focus())
                .tab_stop(true)
                .key_context(GRID_CONTEXT)
                .on_action(|g: &mut Gui, _: &SelectLeft, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::Grid, |i, _, _| i.saturating_sub(1))
                })
                .on_action(|g: &mut Gui, _: &SelectRight, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::Grid, |i, _, _| i + 1)
                })
                .on_action(|g: &mut Gui, _: &SelectUp, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::Grid, |i, cols, _| i.saturating_sub(cols))
                })
                .on_action(|g: &mut Gui, _: &SelectDown, cx: &mut Cx<Gui>| {
                    move_selection(
                        g,
                        cx,
                        Pane::Grid,
                        |i, cols, n| {
                            if i + cols < n { i + cols } else { i }
                        },
                    )
                })
                .on_action(|g: &mut Gui, _: &SelectFirst, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::Grid, |_, _, _| 0)
                })
                .on_action(|g: &mut Gui, _: &SelectLast, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::Grid, |_, _, n| n - 1)
                })
                .on_action(|g: &mut Gui, _: &PageUp, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::Grid, |i, cols, _| {
                        i.saturating_sub(cols * PAGE_ROWS)
                    })
                })
                .on_action(|g: &mut Gui, _: &PageDown, cx: &mut Cx<Gui>| {
                    move_selection(g, cx, Pane::Grid, |i, cols, _| i + cols * PAGE_ROWS)
                })
                .on_action(|g: &mut Gui, _: &Open, cx: &mut Cx<Gui>| open_selected(g, cx))
                .grow()
                .min_height(0.0)
                .pad(2.0)
                .radius(widgets::RADIUS)
                .border(2.0, Color::TRANSPARENT)
                .focus_style(move |s| s.border_color(ring))
                .child(body),
        )
        .when_some(
            g.library.bench.as_ref().map(LibraryBench::painted),
            |d, painted| d.child(painted),
        )
}

pub fn view(g: &Gui, m: &Model, p: Palette, cx: &ViewCx) -> El {
    let lib = m.store.library.clone();
    let main: El = match &g.app {
        Some(app) => super::app::view(g, m, app, p, cx),
        None => home(g, lib.as_deref(), p, cx),
    };
    panel()
        .row()
        .fill()
        .child(sidebar(g, lib.as_deref(), p, cx))
        .child(
            panel()
                .grow()
                .min_width(0.0)
                .fill_height()
                .background(p.background)
                .child(main),
        )
}

/// The capsules a library shows, in the order shown, for the bench.
pub fn shown_count(g: &Gui) -> usize {
    g.model()
        .and_then(|m| m.store.library.as_ref())
        .map_or(0, |lib| shown(g, lib).len())
}

/// The scroll's step for one row of a pane.
pub fn row_height(pane: Pane) -> f32 {
    match pane {
        Pane::Grid => CELL_HEIGHT + GAP,
        Pane::List => LIST_ROW,
    }
}
