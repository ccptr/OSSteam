// SPDX-License-Identifier: GPL-2.0-or-later
//! The Settings page (`gui.md` §4.5): library folders, the daemon's
//! settings, the account and the daemon.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use ossteam_ipc::v1::{self, ErrorCode, PersonaState, SettingKind, SettingSource};
use ossteam_ui::element::{FocusHandle, ScrollHandle, panel, text};
use ossteam_ui::folder_picker::{self, pick_folder};
use ossteam_ui::icon::Icon;
use ossteam_ui::scene::Color;
use ossteam_ui::style::{Align, CursorIcon, Edges, Styled};
use ossteam_ui::text_field::TextField;
use ossteam_ui::window::{Cx, ViewCx};

use crate::format;
use crate::gui::Gui;
use crate::icons::{self, icon};
use crate::model::Model;
use crate::store::{self, Read};
use crate::theme::Palette;
use crate::widgets::{
    self, El, SMALL, Tone, button, card, choice, error_text, muted, pill, row, scrolling_page,
    section, switch, text_field,
};

const DOWNLOAD_KEYS: [&str; 5] = [
    "content.bandwidth_limit",
    "content.concurrent_jobs",
    "content.download_threads",
    "content.auto_update",
    "content.language",
];
const DEFAULT_TOOL: &str = "compat.default_tool";
const TAKE_OVER: &str = "discovery.take_over_official";
/// Shown under Account, and under the account tiles (`gui.md` §4.1).
pub const ASK_ACCOUNT: &str = "session.ask_account_at_start";
pub const ASK_ACCOUNT_LABEL: &str = "Ask which account to use each time ossteam starts";
const TOOL_PREFIX: &str = "compat.tool.";
const PICKER_TITLE: &str = "Add library folder";

/// The parts of the page, one shown at a time (`gui.md` §4.5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Category {
    #[default]
    Folders,
    Downloads,
    Compatibility,
    Discovery,
    Account,
    Daemon,
}

impl Category {
    fn name(self) -> &'static str {
        match self {
            Category::Folders => "Library folders",
            Category::Downloads => "Downloads",
            Category::Compatibility => "Compatibility",
            Category::Discovery => "Discovery",
            Category::Account => "Account",
            Category::Daemon => "Daemon",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Category::Folders => {
                "Where apps are installed. New installs go to the default folder unless you choose another."
            }
            Category::Downloads => "How ossteamd downloads and updates apps.",
            Category::Compatibility => "The tools that run Windows apps on Linux.",
            Category::Discovery => {
                "How games find the Steam client: their own private ~/.steam, or the official client's."
            }
            Category::Account => "The account signed in and how others see it.",
            Category::Daemon => {
                "The ossteamd process this window talks to, and its other settings."
            }
        }
    }

    fn icon(self) -> Icon {
        match self {
            Category::Folders => icons::FOLDER,
            Category::Downloads => icons::DOWNLOAD,
            Category::Compatibility => icons::LAYERS,
            Category::Discovery => icons::TARGET,
            Category::Account => icons::USER,
            Category::Daemon => icons::SERVER,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Category::Folders => "settings-folders",
            Category::Downloads => "settings-downloads",
            Category::Compatibility => "settings-compatibility",
            Category::Discovery => "settings-discovery",
            Category::Account => "settings-account",
            Category::Daemon => "settings-daemon",
        }
    }
}

#[derive(Default)]
pub struct SettingsPage {
    scroll: ScrollHandle,
    category: Category,
    /// Text fields of integer and string settings.
    inputs: HashMap<String, TextField>,
    errors: HashMap<String, String>,
    /// Changes on their way (`gui.md` §4.5).
    pending: Pending,
    folder_error: Option<String>,
    /// The folder picker is open.
    picking: bool,
    account_error: Option<String>,
    daemon_error: Option<String>,
    confirm_logout: bool,
    /// Shutdown failed with CONFLICT: offer to stop the games too.
    offer_force: bool,
    /// Turning on `discovery.take_over_official` waits for a confirmation
    /// of its risks (`gui.md` §4.5).
    confirm_take_over: bool,
}

/// Changes of settings that the daemon has not answered yet, by key:
/// what the user chose last (a value, or `None` for a reset), and whether
/// a `SetSetting` is in flight. One request per setting is in flight; a
/// change made meanwhile is sent when the answer comes, so the daemon
/// ends at the value the user saw last (`gui.md` §4.5).
#[derive(Default)]
struct Pending(HashMap<String, (Option<String>, bool)>);

impl Pending {
    /// The user chose `want`: what to send now, unless one is in flight.
    fn change(&mut self, key: &str, want: Option<String>) -> Option<Option<String>> {
        let e = self.0.entry(key.to_owned()).or_insert((None, false));
        e.0 = want;
        (!e.1).then(|| {
            e.1 = true;
            e.0.clone()
        })
    }

    /// The daemon answered with `s`: what to send next, if the user chose
    /// something else meanwhile.
    fn answered(&mut self, s: &v1::Setting) -> Option<Option<String>> {
        let e = self.0.get_mut(&s.key)?;
        let done = match &e.0 {
            Some(v) => s.value == *v,
            None => s.source() != SettingSource::Override,
        };
        if done {
            self.0.remove(&s.key);
            None
        } else {
            Some(e.0.clone())
        }
    }

    /// The change failed: the daemon's value shows again.
    fn failed(&mut self, key: &str) {
        self.0.remove(key);
    }

    /// The value a control shows while a change is on its way.
    fn shown(&self, key: &str) -> Option<&str> {
        self.0.get(key)?.0.as_deref()
    }
}

/// The value a setting's control shows: the one on its way, if any.
fn shown<'a>(g: &'a Gui, s: &'a v1::Setting) -> &'a str {
    g.settings.pending.shown(&s.key).unwrap_or(&s.value)
}

/// A boolean setting as its switch shows it, if the daemon has it.
pub fn shown_bool(g: &Gui, m: &Model, key: &str) -> Option<bool> {
    m.store.setting(key).map(|s| shown(g, s) == "true")
}

/// Sets a boolean setting from elsewhere than this page, as its switch
/// here would.
pub fn set_bool(g: &mut Gui, key: &str, on: bool) {
    set(g, key.to_owned(), Some(on.to_string()));
}

pub fn page_focus() -> FocusHandle {
    FocusHandle::named("settings-page")
}

/// A setting's control, its switch or its field: one per setting.
fn control_id(key: &str) -> String {
    format!("setting-{key}")
}

fn new_field() -> TextField {
    // Not the default: an empty field is an empty value, which for
    // compat.default_tool means no tool.
    TextField::new("empty", widgets::TEXT)
}

/// Fields that do not have focus show the daemon's value.
pub fn before_view(g: &mut Gui, cx: &mut Cx<Gui>) {
    let Some(m) = g.model() else {
        return;
    };
    let settings: Vec<(String, String)> = m
        .store
        .settings
        .values()
        .filter(|s| s.kind() != SettingKind::Bool)
        .map(|s| (s.key.clone(), shown(g, s).to_owned()))
        .collect();
    for (key, value) in settings {
        let focused = cx.is_focused(FocusHandle::named(control_id(&key)));
        let field = g.settings.inputs.entry(key).or_insert_with(|| {
            let mut f = new_field();
            f.set_text(&value);
            f
        });
        if !focused && field.text() != value {
            field.set_text(&value);
        }
    }
}

/// `SetSetting`, or with `None` a reset; the error shows by the setting.
/// The control shows the new value at once. One request per setting is
/// in flight: a change made meanwhile is sent when the answer comes, so
/// the daemon ends at the value the user saw last (`gui.md` §4.5).
fn set(g: &mut Gui, key: String, value: Option<String>) {
    g.settings.errors.remove(&key);
    if let Some(now) = g.settings.pending.change(&key, value) {
        send(g, key, now);
    }
}

fn send(g: &mut Gui, key: String, value: Option<String>) {
    let reset = value.is_none();
    let k = key.clone();
    g.call(
        move |c| c.set_setting(&k, value.as_deref()),
        move |g, r, _| match r {
            Ok(s) => {
                // The field has focus after a reset, so it does not
                // follow the store: it would send the old value back when
                // it loses focus.
                if reset && let Some(f) = g.settings.inputs.get_mut(&s.key) {
                    f.set_text(&s.value);
                }
                let next = g.settings.pending.answered(&s);
                if let Some(m) = g.model_mut() {
                    m.store.set_setting(s);
                }
                if let Some(next) = next {
                    send(g, key, next);
                }
            }
            Err(e) => {
                g.settings.pending.failed(&key);
                g.settings.errors.insert(key, e.message);
            }
        },
    );
}

/// Enter in a field, or focus leaving it: sends a changed value.
fn commit(g: &mut Gui, key: &str) {
    let Some(text) = g.settings.inputs.get(key).map(|f| f.text().to_owned()) else {
        return;
    };
    let current = g
        .model()
        .and_then(|m| m.store.setting(key))
        .map(|s| shown(g, s));
    if current != Some(text.as_str()) {
        set(g, key.to_owned(), Some(text));
    }
}

/// Reset goes away once it works: focus goes to the setting's own
/// control, or for a tool override, whose row goes too, to the default
/// tool.
fn focus_for_reset(key: &str, cx: &mut Cx<Gui>) {
    let key = if key.starts_with(TOOL_PREFIX) {
        DEFAULT_TOOL
    } else {
        key
    };
    cx.focus(FocusHandle::named(control_id(key)));
}

fn setting(g: &Gui, s: &v1::Setting, label: Option<String>, p: Palette, cx: &ViewCx) -> El {
    let key = s.key.clone();
    let id = control_id(&key);
    let (source, tone) = match s.source() {
        SettingSource::Default => ("default", Tone::Neutral),
        SettingSource::File => ("from ossteamd.toml", Tone::Neutral),
        SettingSource::Override => ("override", Tone::Accent),
        SettingSource::Unspecified => ("unknown", Tone::Neutral),
    };
    let name = label.clone().unwrap_or_else(|| key.clone());
    let control: El = match s.kind() {
        SettingKind::Bool => {
            // The value on its way, so that a second press turns it back.
            let on = shown(g, s) == "true";
            let k = key.clone();
            switch(p, id, "", on)
                .on_toggle(move |g, _| {
                    if k == TAKE_OVER && !on {
                        g.settings.confirm_take_over = true;
                    } else {
                        set(g, k.clone(), Some((!on).to_string()));
                    }
                })
                .into()
        }
        _ => {
            let (k1, k2, k3) = (key.clone(), key.clone(), key.clone());
            text_field(p, cx, FocusHandle::named(id), move |g: &mut Gui| {
                g.settings
                    .inputs
                    .entry(k1.clone())
                    .or_insert_with(new_field)
            })
            .width(240.0)
            .no_shrink()
            .on_submit(move |g, _| commit(g, &k2))
            .on_focus_out(move |g, _| commit(g, &k3))
            .into()
        }
    };
    let reset = (s.source() == SettingSource::Override).then(|| {
        let k = key.clone();
        button(p, format!("reset-{key}"), "Reset")
            .ghost()
            .small()
            .on_click(move |g, cx| {
                focus_for_reset(&k, cx);
                set(g, k.clone(), None);
            })
    });
    let mut description = s.description.clone();
    if label.is_some() {
        description = if description.is_empty() {
            key.clone()
        } else {
            format!("{key}: {description}")
        };
    }
    panel()
        .gap(6.0)
        .pad_xy(0.0, 6.0)
        .child(
            panel()
                .row()
                .align(Align::Center)
                .gap(24.0)
                .child(
                    panel()
                        .grow()
                        .min_width(0.0)
                        .gap(4.0)
                        .child(text(name).font_size(widgets::TEXT).font_weight(500))
                        .when(!description.is_empty(), |d| {
                            d.child(text(description).font_size(SMALL).text_color(p.muted))
                        })
                        .child(
                            panel()
                                .row()
                                .align(Align::Center)
                                .gap(8.0)
                                .child(pill(p, source, tone))
                                .when_some(reset, |d, r| d.child(r)),
                        ),
                )
                // A control aligns itself to the start; its box takes
                // the row's alignment instead.
                .child(panel().child(control)),
        )
        .when_some(g.settings.errors.get(&key).cloned(), |d, e| {
            d.child(error_text(p, e))
        })
}

/// Rows, each on a band of its own (`gui.md` §1.1).
fn rows(p: Palette, rows: Vec<El>) -> El {
    panel()
        .gap(6.0)
        .children(rows.into_iter().map(|r| card(p).pad_xy(16.0, 8.0).child(r)))
}

/// Asks for a folder and adds it. The picker blocks: on a thread of its
/// own, except on macOS, where AppKit's panels run on the main thread
/// and keep the window's events flowing.
fn add_folder(g: &mut Gui) {
    if g.settings.picking {
        return;
    }
    g.settings.folder_error = None;
    if cfg!(target_os = "macos") {
        let r = pick_folder(PICKER_TITLE);
        picked(g, r);
    } else {
        g.settings.picking = true;
        g.background(
            "ossteam-gui-folder-picker",
            || pick_folder(PICKER_TITLE),
            |g, r, _| {
                g.settings.picking = false;
                picked(g, r);
            },
        );
    }
}

fn picked(g: &mut Gui, r: Result<Option<PathBuf>, folder_picker::Error>) {
    let path = match r {
        Ok(Some(path)) => path.to_string_lossy().into_owned(),
        Ok(None) => return,
        Err(e) => {
            g.settings.folder_error = Some(format!("cannot open the folder picker: {e}"));
            return;
        }
    };
    g.call(
        move |c| c.add_library_folder(&path),
        |g, r, _| folders_changed(g, r.err().map(|e| e.message)),
    );
}

fn remove_folder(g: &mut Gui, path: String) {
    g.settings.folder_error = None;
    g.call(
        move |c| c.remove_library_folder(&path),
        |g, r, _| folders_changed(g, r.err().map(|e| e.message)),
    );
}

fn folders_changed(g: &mut Gui, error: Option<String>) {
    g.settings.folder_error = error;
    if let Some(m) = g.model_mut() {
        m.read(Read::Folders);
    }
}

fn folders(g: &Gui, m: &Model, p: Palette) -> El {
    let mut list = Vec::new();
    for (i, f) in m.store.folders.iter().enumerate() {
        let space = if f.available {
            format!("{} free", format::size(f.free_bytes))
        } else {
            "not available".to_owned()
        };
        let n = f.app_ids.len();
        let detail = format!("{space}, {n} app{}", if n == 1 { "" } else { "s" });
        let path = f.path.clone();
        list.push(
            panel()
                .row()
                .align(Align::Center)
                .gap(12.0)
                .child(
                    panel()
                        .grow()
                        .min_width(0.0)
                        .gap(4.0)
                        .child(
                            panel()
                                .row()
                                .align(Align::Center)
                                .gap(8.0)
                                .child(
                                    text(f.path.clone())
                                        .font_size(widgets::TEXT)
                                        .font_weight(500),
                                )
                                .when(f.is_default, |d| d.child(pill(p, "default", Tone::Accent)))
                                .when(!f.available, |d| {
                                    d.child(pill(p, "not available", Tone::Error))
                                }),
                        )
                        .child(text(detail).font_size(SMALL).text_color(p.muted)),
                )
                .child(
                    button(p, widgets::id("remove-folder", i), "Remove")
                        .danger()
                        .small()
                        .middle()
                        .on_click(move |g, _| remove_folder(g, path.clone())),
                ),
        );
    }
    let empty = list.is_empty();
    panel()
        .gap(14.0)
        .when(!empty, |d| d.child(rows(p, list)))
        .when(empty, |d| {
            d.child(card(p).child(widgets::empty_state(
                p,
                "No library folders",
                "Add one to install apps into.",
            )))
        })
        .child(
            button(p, "add-folder", "Add folder…")
                .disabled(g.settings.picking)
                .on_click(|g, _| add_folder(g)),
        )
        .when_some(g.settings.folder_error.clone(), |d, e| {
            d.child(error_text(p, e))
        })
}

fn logout(g: &mut Gui) {
    g.settings.confirm_logout = false;
    g.settings.account_error = None;
    g.call(
        |c| c.logout(),
        |g, r, _| {
            if let Err(e) = r {
                g.settings.account_error = Some(e.message);
            }
        },
    );
}

fn account_view(g: &Gui, m: &Model, p: Palette, cx: &ViewCx) -> Option<El> {
    let store = &m.store;
    let account = store.account()?;
    let state = store.status.persona_state();
    let mut states = panel().gap(4.0);
    for s in [
        PersonaState::Online,
        PersonaState::Invisible,
        PersonaState::Offline,
    ] {
        states = states.child(
            choice(
                p,
                widgets::id("persona", s as i32),
                format::persona_state(s),
                state == s,
            )
            .on_choose(move |g, _| {
                g.settings.account_error = None;
                if let Some(m) = g.model_mut() {
                    m.run(move |c| c.set_persona_state(s), |_, ()| {});
                }
            }),
        );
    }
    // Cancel takes the focus handle of Log out…, which it replaces: a
    // second Enter cancels, and Log out… gets the focus back.
    let logout_row = if g.settings.confirm_logout {
        panel()
            .row()
            .align(Align::Center)
            .gap(8.0)
            .child(muted(p, "Log out and forget the stored login?"))
            .child(
                button(p, "confirm-logout", "Log out")
                    .danger()
                    .on_click(|g, _| logout(g)),
            )
            .child(
                button(p, "cancel-logout", "Cancel")
                    .secondary()
                    .focus(FocusHandle::named("logout"))
                    .on_click(|g, _| g.settings.confirm_logout = false),
            )
    } else {
        button(p, "logout", "Log out…")
            .danger()
            .on_click(|g, _| g.settings.confirm_logout = true)
            .into()
    };
    let shown_name = if account.persona_name.is_empty() {
        &account.account_name
    } else {
        &account.persona_name
    };
    Some(
        panel()
            .gap(20.0)
            .child(
                card(p).child(
                    panel()
                        .row()
                        .align(Align::Center)
                        .gap(16.0)
                        .child(widgets::avatar(shown_name, account.steam_id, 56.0))
                        .child(
                            panel()
                                .grow()
                                .min_width(0.0)
                                .gap(4.0)
                                .child(
                                    text(shown_name.clone())
                                        .font_size(widgets::HEADING)
                                        .font_weight(widgets::SEMIBOLD),
                                )
                                .child(
                                    text(format!(
                                        "{} · Steam ID {}",
                                        account.account_name, account.steam_id
                                    ))
                                    .font_size(SMALL)
                                    .text_color(p.muted),
                                ),
                        ),
                ),
            )
            .child(section(
                p,
                "Persona state",
                card(p).gap(4.0).pad(8.0).child(states),
            ))
            .when_some(m.store.setting(ASK_ACCOUNT), |d, s| {
                d.child(rows(
                    p,
                    vec![setting(g, s, label(ASK_ACCOUNT).map(str::to_owned), p, cx)],
                ))
            })
            .child(logout_row)
            .when_some(g.settings.account_error.clone(), |d, e| {
                d.child(error_text(p, e))
            }),
    )
}

fn shutdown(g: &mut Gui, force: bool) {
    g.settings.daemon_error = None;
    g.settings.offer_force = false;
    g.call(
        move |c| c.shutdown(force),
        |g, r, _| match r {
            Err(e) if e.is(ErrorCode::Conflict) => {
                g.settings.offer_force = true;
                g.settings.daemon_error = Some(e.message);
            }
            // The connection closing first is the shutdown working.
            Err(e) if e.code.is_some() => g.settings.daemon_error = Some(e.message),
            _ => {}
        },
    );
}

fn daemon(g: &Gui, m: &Model, others: &[&v1::Setting], p: Palette, cx: &ViewCx) -> El {
    let status = &m.store.status;
    let protocol = m.store.version.protocol.unwrap_or_default();
    let uptime = Duration::from_secs(status.uptime_secs) + m.status_read.elapsed();
    let info = [
        ("Version", status.daemon_version.clone()),
        ("Process", status.pid.to_string()),
        ("Running for", format::duration(uptime)),
        ("Protocol", format!("{}.{}", protocol.major, protocol.minor)),
        (
            "Platform",
            format!("{} {}", m.store.version.os, m.store.version.arch),
        ),
    ];
    let mut facts = card(p).gap(10.0);
    for (k, v) in info {
        facts = facts.child(row(p, k, v));
    }
    let mut out = panel().gap(20.0).child(facts);
    if !others.is_empty() {
        out = out.child(section(
            p,
            "Other settings",
            rows(
                p,
                others.iter().map(|s| setting(g, s, None, p, cx)).collect(),
            ),
        ));
    }
    // As with Log out…: Cancel takes the focus of Stop ossteamd.
    let stop: El = if g.settings.offer_force {
        panel()
            .row()
            .gap(8.0)
            .child(
                button(p, "force-stop", "Stop the games and ossteamd")
                    .danger()
                    .on_click(|g, _| shutdown(g, true)),
            )
            .child(
                button(p, "cancel-stop", "Cancel")
                    .secondary()
                    .focus(FocusHandle::named("stop-daemon"))
                    .on_click(|g, _| {
                        g.settings.offer_force = false;
                        g.settings.daemon_error = None;
                    }),
            )
    } else {
        button(p, "stop-daemon", "Stop ossteamd")
            .danger()
            .on_click(|g, _| shutdown(g, false))
            .into()
    };
    out.child(stop)
        .when_some(g.settings.daemon_error.clone(), |d, e| {
            d.child(error_text(p, e))
        })
}

/// Whether launched games get a private `~/.steam`, whether the daemon
/// holds the official client's entries, and the switch that lets it
/// (`gui.md` §4.5).
fn discovery(
    g: &Gui,
    i: &v1::GameIsolation,
    take_over: Option<&v1::Setting>,
    p: Palette,
    cx: &ViewCx,
) -> El {
    let isolated = if i.available { "Yes" } else { "No" };
    let held = if i.holds_official_entries {
        "Held by ossteam"
    } else {
        "Not held by ossteam"
    };
    let switch = take_over.map(|s| {
        setting(
            g,
            s,
            Some("Take over the official client's entries while it is not running".into()),
            p,
            cx,
        )
    });
    // As with Log out…: Cancel takes the switch's focus handle.
    let confirm = (g.settings.confirm_take_over && take_over.is_some()).then(|| {
        let risks = config_risks(take_over.map_or("", |s| s.description.as_str()));
        panel()
            .gap(8.0)
            .child(
                text(format!("Turn it on? {risks}"))
                    .font_size(widgets::TEXT)
                    .text_color(p.warning)
                    .reveal_when_shown(),
            )
            .child(
                panel()
                    .row()
                    .gap(8.0)
                    .child(
                        button(p, "confirm-take-over", "Turn on, accepting the risks")
                            .danger()
                            .on_click(|g, _| {
                                g.settings.confirm_take_over = false;
                                set(g, TAKE_OVER.into(), Some("true".into()));
                            }),
                    )
                    .child(
                        button(p, "cancel-take-over", "Cancel")
                            .secondary()
                            .focus(FocusHandle::named(control_id(TAKE_OVER)))
                            .on_click(|g, _| g.settings.confirm_take_over = false),
                    ),
            )
    });
    panel()
        .gap(20.0)
        .child(
            card(p)
                .gap(10.0)
                .child(row(p, "Private ~/.steam", isolated))
                .child(row(p, "Official entries", held)),
        )
        .when_some(store::isolation_warning(i), |d, w| {
            d.child(widgets::callout(p, w, Tone::Warning))
        })
        .when_some(switch, |d, s| d.child(card(p).child(s)))
        .when_some(confirm, |d, c| d.child(c))
}

/// The risks the setting's description states, from "Risks:" on; the
/// whole description if it has no such part.
fn config_risks(description: &str) -> &str {
    description
        .find("Risks:")
        .map_or(description, |i| &description[i..])
}

/// A label for the settings this page names.
fn label(key: &str) -> Option<&'static str> {
    Some(match key {
        "content.bandwidth_limit" => "Bandwidth limit",
        "content.concurrent_jobs" => "Jobs at once",
        "content.download_threads" => "Download threads",
        "content.auto_update" => "Update automatically",
        "content.language" => "Content language",
        DEFAULT_TOOL => "Default compatibility tool",
        ASK_ACCOUNT => ASK_ACCOUNT_LABEL,
        _ => return None,
    })
}

pub fn view(g: &Gui, m: &Model, p: Palette, cx: &ViewCx) -> El {
    let settings = &m.store.settings;
    let linux = cfg!(target_os = "linux");
    let labelled = |key: &str| label(key).map(str::to_owned);
    let isolation = m.store.status.game_isolation.as_ref();
    let account = m.store.account().is_some();

    let categories: Vec<Category> = [
        (Category::Folders, true),
        (Category::Downloads, true),
        (Category::Compatibility, linux),
        (Category::Discovery, isolation.is_some()),
        (Category::Account, account),
        (Category::Daemon, true),
    ]
    .into_iter()
    .filter_map(|(c, shown)| shown.then_some(c))
    .collect();
    let category = if categories.contains(&g.settings.category) {
        g.settings.category
    } else {
        Category::Folders
    };

    let content: El = match category {
        Category::Folders => folders(g, m, p),
        Category::Downloads => rows(
            p,
            DOWNLOAD_KEYS
                .iter()
                .filter_map(|key| settings.get(*key))
                .map(|s| setting(g, s, labelled(&s.key), p, cx))
                .collect(),
        ),
        Category::Compatibility => {
            let mut list = Vec::new();
            if let Some(s) = settings.get(DEFAULT_TOOL) {
                list.push(setting(g, s, labelled(DEFAULT_TOOL), p, cx));
            }
            let overrides: Vec<El> = settings
                .values()
                .filter(|s| s.key.starts_with(TOOL_PREFIX) && s.source() == SettingSource::Override)
                .map(|s| {
                    let app = &s.key[TOOL_PREFIX.len()..];
                    let name = app
                        .parse::<u32>()
                        .ok()
                        .and_then(|a| m.store.app_name(a))
                        .unwrap_or(app)
                        .to_owned();
                    setting(g, s, Some(name), p, cx)
                })
                .collect();
            panel()
                .gap(20.0)
                .child(rows(p, list))
                .when(!overrides.is_empty(), |d| {
                    d.child(section(p, "Chosen for single apps", rows(p, overrides)))
                })
        }
        Category::Discovery => match isolation {
            Some(i) => discovery(g, i, settings.get(TAKE_OVER), p, cx),
            None => panel(),
        },
        Category::Account => account_view(g, m, p, cx).unwrap_or_else(panel),
        Category::Daemon => {
            let named = |k: &str| {
                DOWNLOAD_KEYS.contains(&k)
                    || k == DEFAULT_TOOL
                    || k.starts_with(TOOL_PREFIX)
                    || (k == TAKE_OVER && isolation.is_some())
                    || (k == ASK_ACCOUNT && account)
            };
            let others: Vec<&v1::Setting> = settings
                .values()
                .filter(|s| !named(&s.key) || (!linux && s.key.starts_with("compat.")))
                .collect();
            daemon(g, m, &others, p, cx)
        }
    };

    let mut nav = panel()
        .width(240.0)
        .no_shrink()
        .fill_height()
        .gap(2.0)
        .padding(Edges {
            top: 24.0,
            left: 0.0,
            right: 10.0,
            bottom: 12.0,
        })
        .background(p.sidebar)
        .child(
            text("OSSTEAM SETTINGS")
                .font_size(widgets::HEADING)
                .font_weight(widgets::BOLD)
                .text_color(p.accent)
                .pad_xy(22.0, 0.0)
                .margin(Edges {
                    bottom: 18.0,
                    ..Edges::default()
                }),
        );
    for c in categories {
        let selected = c == category;
        let hover = p.hover;
        nav = nav.child(
            panel()
                .id(c.id())
                .focus(FocusHandle::named(c.id()))
                .tab_stop(true)
                .row()
                .align(Align::Center)
                .gap(12.0)
                .height(40.0)
                .pad_xy(20.0, 0.0)
                .border(2.0, Color::TRANSPARENT)
                .when(selected, |d| d.background(p.surface_raised))
                .when(!selected, |d| d.hover_style(move |s| s.background(hover)))
                .focus_style(move |s| s.border_color(p.focus_ring))
                .cursor(CursorIcon::Pointer)
                .font_size(widgets::TEXT)
                .text_color(if selected { p.text } else { p.muted })
                .on_click(move |g: &mut Gui, _| {
                    g.settings.category = c;
                    g.settings.scroll.set_offset(0.0);
                })
                .child(icon(
                    c.icon(),
                    18.0,
                    if selected { p.text } else { p.muted },
                ))
                .child(text(c.name())),
        );
    }

    let body = panel()
        .gap(22.0)
        .padding(Edges {
            top: 30.0,
            left: 28.0,
            right: 28.0,
            bottom: 32.0,
        })
        .child(
            panel()
                .gap(6.0)
                .child(
                    text(category.name())
                        .font_size(widgets::TITLE)
                        .font_weight(widgets::BOLD),
                )
                .child(muted(p, category.about())),
        )
        .child(content);
    panel().row().fill().child(nav).child(
        scrolling_page(&g.settings.scroll)
            .background(p.background)
            .id("settings-page")
            .focus(page_focus())
            .fill_height()
            .grow()
            .min_width(0.0)
            .child(panel().max_width(940.0).child(body)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setting(key: &str, value: &str, source: SettingSource) -> v1::Setting {
        v1::Setting {
            key: key.into(),
            value: value.into(),
            source: source as i32,
            ..Default::default()
        }
    }

    /// Two quick presses of a switch: the second waits, starts from the
    /// value shown, and is sent when the first is answered.
    #[test]
    fn a_switch_pressed_twice_turns_back() {
        let key = "content.auto_update";
        let mut p = Pending::default();
        assert_eq!(
            p.change(key, Some("false".into())),
            Some(Some("false".into()))
        );
        assert_eq!(p.shown(key), Some("false"));
        assert_eq!(p.change(key, Some("true".into())), None, "one in flight");
        assert_eq!(p.shown(key), Some("true"));
        let first = setting(key, "false", SettingSource::Override);
        assert_eq!(p.answered(&first), Some(Some("true".into())));
        assert_eq!(p.shown(key), Some("true"));
        let second = setting(key, "true", SettingSource::Override);
        assert_eq!(p.answered(&second), None);
        assert_eq!(p.shown(key), None, "the daemon's value shows");
    }

    /// A change back to what the daemon already has sends nothing more;
    /// a reset is answered once the override is gone; a failure drops it.
    #[test]
    fn answers_end_the_change() {
        let key = "content.concurrent_jobs";
        let mut p = Pending::default();
        p.change(key, Some("2".into()));
        p.change(key, Some("3".into()));
        p.change(key, Some("2".into()));
        assert_eq!(
            p.answered(&setting(key, "2", SettingSource::Override)),
            None
        );
        assert_eq!(p.change(key, None), Some(None));
        assert_eq!(p.answered(&setting(key, "1", SettingSource::Default)), None);
        p.change(key, Some("0".into()));
        p.failed(key);
        assert_eq!(p.shown(key), None);
        assert_eq!(p.change(key, Some("4".into())), Some(Some("4".into())));
    }
}
