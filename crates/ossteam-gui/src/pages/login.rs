// SPDX-License-Identifier: GPL-2.0-or-later
//! The Login page (`gui.md` §4.1): choosing a remembered account, password
//! and QR sign-in, and Steam Guard prompts, in a box in the middle of the
//! window.

use ossteam_ipc::v1::{self, LoginPromptKind};
use ossteam_ipc::{Client, ClientError};
use ossteam_types::Secret;
use ossteam_ui::element::{FocusHandle, ScrollHandle, panel, text};
use ossteam_ui::keys::KeyBinding;
use ossteam_ui::scene::Color;
use ossteam_ui::style::{Align, CursorIcon, Edges, Justify, Length, Shadow, Styled};
use ossteam_ui::text_field::TextField;
use ossteam_ui::window::{Cx, ViewCx};

use crate::gui::Gui;
use crate::icons::{self, icon};
use crate::model::Model;
use crate::pages::settings;
use crate::store::{Login, LoginOutcome, Qr, Store};
use crate::theme::Palette;
use crate::widgets::{
    self, El, button, error_text, muted, qr_code, scrolling_page, switch, text_field,
};

/// The box the page is drawn in, and an account's tile (`gui.md` §1.1).
const BOX: (f32, f32) = (700.0, 440.0);
const TILE: f32 = 96.0;
const TILES_CONTEXT: &str = "AccountTiles";

#[derive(Clone, Debug)]
struct TileLeft;
#[derive(Clone, Debug)]
struct TileRight;

pub fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("left", TileLeft, Some(TILES_CONTEXT)),
        KeyBinding::new("right", TileRight, Some(TILES_CONTEXT)),
    ]
}

pub struct LoginPage {
    scroll: ScrollHandle,
    /// The sign-in form instead of the accounts: after the plus, and
    /// for Add account.
    pub adding: bool,
    username: TextField,
    password: TextField,
    code: TextField,
    /// A code prompt was shown at the last build.
    code_shown: bool,
    /// A login was running at the last build.
    running: bool,
    remember: bool,
    /// The error of this page's last request.
    error: Option<String>,
    /// A request is in flight.
    busy: bool,
}

impl Default for LoginPage {
    fn default() -> Self {
        let mut password = TextField::new("Password", widgets::TEXT);
        password.set_secret(true);
        let mut code = TextField::new("Code", widgets::TEXT);
        code.set_secret(true);
        Self {
            scroll: ScrollHandle::new(),
            adding: false,
            username: TextField::new("Account name", widgets::TEXT),
            password,
            code,
            code_shown: false,
            running: false,
            remember: true,
            error: None,
            busy: false,
        }
    }
}

pub fn page_focus() -> FocusHandle {
    FocusHandle::named("login-page")
}

fn username_focus() -> FocusHandle {
    FocusHandle::named("login-username")
}

fn password_focus() -> FocusHandle {
    FocusHandle::named("login-password")
}

fn code_focus() -> FocusHandle {
    FocusHandle::named("login-code")
}

/// The button that starts a password login. While Steam Guard is asked
/// for, Cancel takes its focus handle, which it gets back when the form
/// returns.
const SIGN_IN: &str = "sign-in";
const QR_RETRY: &str = "qr-retry";

/// Where focus goes as the page appears: the first account while they
/// are shown, otherwise the first field still empty.
pub fn first_field(g: &Gui) -> FocusHandle {
    if let Some(first) = g.model().and_then(|m| tile_ids(g, m).into_iter().next()) {
        return FocusHandle::named(first.as_str());
    }
    if g.login.username.text().is_empty() {
        username_focus()
    } else {
        password_focus()
    }
}

/// Whether the page shows the accounts to choose from.
fn choosing(g: &Gui, m: &Model) -> bool {
    !g.login.adding && !m.store.login.running && !m.store.accounts.accounts.is_empty()
}

/// Whether the sign-in form is on the screen, with the QR code beside
/// it (§4.1).
fn form_shown(g: &Gui, m: &Model) -> bool {
    g.showing_login() && !choosing(g, m) && !m.store.login.accepted
}

/// The ids of the account tiles in order, the plus last; none while the
/// accounts are not shown.
fn tile_ids(g: &Gui, m: &Model) -> Vec<String> {
    if !choosing(g, m) {
        return Vec::new();
    }
    let mut ids: Vec<String> = m
        .store
        .accounts
        .accounts
        .iter()
        .map(|a| widgets::id("account", a.steam_id))
        .collect();
    ids.push(ADD_TILE.to_owned());
    ids
}

const ADD_TILE: &str = "add-account";

/// Left and Right between the tiles.
fn move_tile(g: &mut Gui, cx: &mut Cx<Gui>, step: isize) {
    let Some(m) = g.model() else {
        return;
    };
    let ids = tile_ids(g, m);
    let focused = cx.focused();
    let at = ids
        .iter()
        .position(|id| Some(FocusHandle::named(id.as_str())) == focused)
        .unwrap_or(0);
    let to = (at as isize + step).clamp(0, ids.len() as isize - 1) as usize;
    if let Some(id) = ids.get(to) {
        cx.focus_from_keyboard(FocusHandle::named(id.as_str()));
    }
}

/// The account a successful login ended with, if the last one did.
pub fn logged_on(store: &Store) -> Option<&v1::Account> {
    match &store.login.ended {
        Some(LoginOutcome::LoggedOn(a)) => Some(a),
        _ => None,
    }
}

fn code_prompt_shown(login: &Login) -> bool {
    login.prompt(LoginPromptKind::DeviceCode).is_some()
        || login.prompt(LoginPromptKind::EmailCode).is_some()
}

/// A code prompt replaces the password form, whose field had focus: the
/// code field takes it, unless focus is elsewhere. A login that ends
/// without signing in brings the form back, and the password field (the
/// first one still empty) takes focus, so a refused password can be
/// typed again at once.
///
/// The QR login follows the form (§4.1): it starts when the form shows
/// and is cancelled when the form goes, but not while a password is on
/// its way, which decides that.
pub fn before_view(g: &mut Gui, cx: &mut Cx<Gui>) {
    if let Some(m) = g.model() {
        let form = form_shown(g, m);
        if !m.store.login.running {
            match &m.store.login.qr {
                Qr::Off if form => start_qr(g),
                Qr::Running(_) if !form => stop_qr(g),
                Qr::Failed(_) if !form => {
                    if let Some(m) = g.model_mut() {
                        m.store.qr_stopped(None);
                    }
                }
                _ => {}
            }
        }
    }
    let running = g.model().is_some_and(|m| m.store.login.running);
    let shown = running && g.model().is_some_and(|m| code_prompt_shown(&m.store.login));
    let here = g.showing_login() && (cx.focused().is_none() || cx.contains_focused(page_focus()));
    if shown && !g.login.code_shown && here {
        cx.focus(code_focus());
    }
    if g.login.running && !running && here {
        let target = first_field(g);
        if cx.focus_visible() {
            cx.focus_from_keyboard(target);
        } else {
            cx.focus(target);
        }
    }
    // A sign-in that worked, by password or by QR code, ends Add account:
    // the next time the page shows, it starts with the accounts again.
    // Add account clears the outcome as it opens the form.
    if g.login.adding && g.model().is_some_and(|m| logged_on(&m.store).is_some()) {
        g.login.adding = false;
    }
    g.login.code_shown = shown;
    g.login.running = running;
}

fn sign_in(g: &mut Gui) {
    let running = g.model().is_some_and(|m| m.store.login.running);
    let page = &mut g.login;
    if page.busy || running {
        return;
    }
    let username = page.username.text().trim().to_owned();
    if username.is_empty() {
        page.error = Some("Enter the account name.".into());
        return;
    }
    if page.password.text().is_empty() {
        page.error = Some("Enter the password.".into());
        return;
    }
    // The field is cleared, and its buffer wiped, as the request goes
    // (IPC-10).
    let password = Secret::new(page.password.text().to_owned());
    page.password.set_text("");
    let remember = page.remember;
    start(g, move |c| {
        c.login_with_credentials(&username, &password, remember)
    });
}

/// Starts the QR login beside the form, with the form's Remember me.
fn start_qr(g: &mut Gui) {
    let remember = g.login.remember;
    let Some(m) = g.model_mut() else {
        return;
    };
    m.store.qr_started();
    g.call(
        move |c| c.login_with_qr(remember),
        |g, r, _| {
            if let (Err(e), Some(m)) = (r, g.model_mut()) {
                m.store.qr_stopped(Some(e.message));
            }
        },
    );
}

/// Cancels the QR login; the form starts a new one, if it is still
/// there, once that is answered. Only while no password is on its way:
/// `CancelLogin` ends both.
fn stop_qr(g: &mut Gui) {
    let Some(m) = g.model_mut() else {
        return;
    };
    if m.store.login.running || !matches!(m.store.login.qr, Qr::Running(_)) {
        return;
    }
    m.store.login.qr = Qr::Stopping;
    g.call(
        |c| c.cancel_login(),
        |g, _, _| {
            if let Some(m) = g.model_mut() {
                m.store.qr_stopped(None);
            }
        },
    );
}

/// Starts a password login. The store takes prompts from the moment the
/// request goes, because they can overtake the reply on their way (§3).
/// The QR login keeps running beside it until Steam takes the password.
fn start(g: &mut Gui, f: impl FnOnce(&Client) -> Result<(), ClientError> + Send + 'static) {
    let Some(m) = g.model_mut() else {
        return;
    };
    m.store.login_started();
    g.login.error = None;
    g.login.busy = true;
    g.call(f, |g, r, _| {
        g.login.busy = false;
        match r {
            Ok(()) => {
                if let Some(m) = g.model_mut() {
                    m.store.login_accepted();
                }
            }
            Err(e) => {
                if let Some(m) = g.model_mut() {
                    m.store.login_stopped(None);
                }
                g.login.error = Some(e.message);
            }
        }
    });
}

fn submit_code(g: &mut Gui) {
    let Some(m) = g.model() else {
        return;
    };
    let login = &m.store.login;
    let kind = if login.prompt(LoginPromptKind::DeviceCode).is_some() {
        LoginPromptKind::DeviceCode
    } else if login.prompt(LoginPromptKind::EmailCode).is_some() {
        LoginPromptKind::EmailCode
    } else {
        return;
    };
    let page = &mut g.login;
    let code = Secret::new(page.code.text().trim().to_owned());
    if code.is_empty() || page.busy {
        return;
    }
    page.code.set_text("");
    page.error = None;
    page.busy = true;
    g.call(
        move |c| c.submit_guard_code(&code, kind),
        |g, r, _| {
            g.login.busy = false;
            if let Err(e) = r {
                g.login.error = Some(e.message);
            }
        },
    );
}

fn cancel(g: &mut Gui) {
    g.login.error = None;
    g.call(
        |c| c.cancel_login(),
        |g, r, _| {
            if let Some(m) = g.model_mut() {
                m.store.login_stopped(None);
            }
            if let Err(e) = r {
                g.login.error = Some(e.message);
            }
        },
    );
}

fn switch_to(g: &mut Gui, steam_id: u64) {
    if g.login.busy {
        return;
    }
    g.login.error = None;
    g.login.busy = true;
    g.call(
        move |c| c.switch_account(steam_id),
        |g, r, _| {
            g.login.busy = false;
            if let Err(e) = r {
                g.login.error = Some(e.message);
            }
        },
    );
}

/// A tile of the accounts: a square, its content, and a name under it.
fn tile(
    p: Palette,
    id: &str,
    square: El,
    name: Option<(String, Option<String>)>,
    busy: bool,
) -> El {
    let hover = p.accent;
    let mut t = panel()
        .id(id)
        .focus(FocusHandle::named(id))
        .tab_stop(!busy)
        .align(Align::Center)
        .gap(8.0)
        .width(TILE + 24.0)
        .child(
            panel()
                .size(TILE, TILE)
                .center()
                .radius(widgets::RADIUS)
                .border(2.0, p.border)
                .background(p.surface)
                .clip()
                .child(square),
        )
        .when_some(name, |d, (name, account)| {
            d.child(
                text(name)
                    .font_size(widgets::TEXT)
                    .text_color(p.text)
                    .nowrap()
                    .clip(),
            )
            .when_some(account, |d, a| {
                d.child(
                    text(a)
                        .font_size(widgets::SMALL)
                        .text_color(p.muted)
                        .nowrap()
                        .clip(),
                )
            })
        })
        .when(busy, |d| d.opacity(0.45));
    if !busy {
        // The square lights up under the pointer and with focus.
        t = t
            .cursor(CursorIcon::Pointer)
            .hover_style(move |s| s.text_color(hover))
            .focus_style(move |s| {
                s.text_color(hover)
                    .background(p.focus_ring.with_alpha(0.15))
            })
            .radius(widgets::RADIUS)
            .pad_xy(0.0, 6.0);
    }
    t
}

/// The accounts to choose from, and the plus (§4.1).
fn accounts(g: &Gui, m: &Model, p: Palette) -> El {
    let busy = g.login.busy;
    let mut tiles = panel()
        .row()
        .wrap()
        .justify(Justify::Center)
        .align(Align::Start)
        .gap(20.0)
        .key_context(TILES_CONTEXT)
        .on_action(|g: &mut Gui, _: &TileLeft, cx: &mut Cx<Gui>| move_tile(g, cx, -1))
        .on_action(|g: &mut Gui, _: &TileRight, cx: &mut Cx<Gui>| move_tile(g, cx, 1));
    for a in &m.store.accounts.accounts {
        let id = a.steam_id;
        let key = widgets::id("account", id);
        let shown = if a.persona_name.is_empty() {
            a.account_name.clone()
        } else {
            a.persona_name.clone()
        };
        let account = (shown != a.account_name).then(|| a.account_name.clone());
        let t = tile(
            p,
            &key,
            widgets::avatar(&shown, id, TILE - 4.0),
            Some((shown.clone(), account)),
            busy,
        );
        tiles = tiles.child(if busy {
            t
        } else {
            t.on_click(move |g, _| switch_to(g, id))
        });
    }
    let plus = tile(
        p,
        ADD_TILE,
        icon(icons::PLUS, 48.0, p.text),
        Some(("Add an account".to_owned(), None)),
        busy,
    )
    .tooltip("Sign in with another account");
    tiles = tiles.child(if busy {
        plus
    } else {
        plus.on_click(|g: &mut Gui, cx: &mut Cx<Gui>| {
            // An earlier sign-in's outcome would end the adding at once.
            if let Some(m) = g.model_mut() {
                m.store.login.ended = None;
            }
            g.login.adding = true;
            g.login.error = None;
            cx.focus(first_field(g));
        })
    });
    // The official client's switch under its accounts (§4.1).
    let ask = settings::shown_bool(g, m, settings::ASK_ACCOUNT).map(|on| {
        El::from(
            switch(p, "ask-account", settings::ASK_ACCOUNT_LABEL, on)
                .on_toggle(move |g, _| settings::set_bool(g, settings::ASK_ACCOUNT, !on)),
        )
    });
    panel()
        .gap(28.0)
        .align(Align::Center)
        .child(
            text("Choose an account")
                .font_size(28.0)
                .font_weight(widgets::BOLD),
        )
        .child(tiles)
        .when_some(ask, |d, a| {
            d.child(panel().row().justify(Justify::Center).child(a))
        })
}

/// A label over a field in the sign-in form, in small capitals; the
/// first in the accent colour (`gui.md` §1.1).
fn form_label(p: Palette, s: &str, accent: bool) -> El {
    text(s.to_uppercase())
        .font_size(widgets::SMALL)
        .font_weight(if accent { widgets::SEMIBOLD } else { 500 })
        .text_color(if accent { p.accent } else { p.muted })
}

/// A box with a tick in it and a label after it.
fn checkbox(
    p: Palette,
    id: &str,
    label: &str,
    on: bool,
    f: impl Fn(&mut Gui, &mut Cx<Gui>) + 'static,
) -> El {
    panel()
        .id(id)
        .focus(FocusHandle::named(id))
        .tab_stop(true)
        .row()
        .align(Align::Center)
        .align_self(Align::Start)
        .gap(8.0)
        .pad(2.0)
        .radius(widgets::RADIUS)
        .border(2.0, Color::TRANSPARENT)
        .focus_style(move |s| s.border_color(p.focus_ring))
        .cursor(CursorIcon::Pointer)
        .on_click(f)
        .child(
            panel()
                .size(20.0, 20.0)
                .center()
                .radius(2.0)
                .background(p.field)
                .when(on, |d| d.child(icon(icons::CHECK, 14.0, p.text))),
        )
        .child(text(label).font_size(13.0).text_color(p.muted))
}

/// The QR code's square: the code, a word while it comes, or why the QR
/// login ended and *Try again* (§4.1).
fn qr_square(p: Palette, qr: &Qr) -> El {
    let square = panel()
        .size(200.0, 200.0)
        .center()
        .radius(6.0)
        .background(p.field);
    match qr {
        Qr::Running(Some(url)) => qr_code(p, url, 200.0),
        Qr::Failed(why) => square
            .gap(10.0)
            .pad(12.0)
            .child(
                text(why.clone())
                    .font_size(widgets::SMALL)
                    .text_color(p.muted),
            )
            .child(button(p, QR_RETRY, "Try again").middle().on_click(|g, _| {
                if let Some(m) = g.model_mut() {
                    m.store.qr_stopped(None);
                }
            })),
        _ => square.child(muted(p, "Getting a code…")),
    }
}

/// The sign-in form: the account name and password at the left, the QR
/// code at the right (§4.1).
fn form(g: &Gui, m: &Model, p: Palette, cx: &ViewCx) -> El {
    let page = &g.login;
    let left = panel()
        .grow()
        .min_width(0.0)
        .gap(8.0)
        .child(form_label(p, "Sign in with an account name", true))
        .child(
            text_field(p, cx, username_focus(), |g: &mut Gui| &mut g.login.username)
                .fill_width()
                .height(42.0)
                .on_submit(|g, _| sign_in(g)),
        )
        .child(panel().height(8.0))
        .child(form_label(p, "Password", false))
        .child(
            text_field(p, cx, password_focus(), |g: &mut Gui| &mut g.login.password)
                .fill_width()
                .height(42.0)
                .on_submit(|g, _| sign_in(g)),
        )
        .child(panel().height(4.0))
        .child(checkbox(
            p,
            "remember",
            "Remember me",
            page.remember,
            |g, _| {
                g.login.remember = !g.login.remember;
                // The running QR login has the old choice.
                stop_qr(g);
            },
        ))
        .child(panel().height(8.0))
        .child(
            panel().row().justify(Justify::Center).child(
                panel().width(270.0).child(
                    button(
                        p,
                        SIGN_IN,
                        if page.busy {
                            "Signing in…"
                        } else {
                            "Sign in"
                        },
                    )
                    .large()
                    .block()
                    .disabled(page.busy)
                    .on_click(|g, _| sign_in(g)),
                ),
            ),
        );
    let right = panel()
        .width(200.0)
        .no_shrink()
        .gap(10.0)
        .child(form_label(p, "Or use a QR code", true))
        .child(qr_square(p, &m.store.login.qr))
        .child(
            text("Scan it with the Steam mobile app.")
                .font_size(widgets::SMALL)
                .text_color(p.muted),
        );
    panel()
        .row()
        .align(Align::Start)
        .gap(40.0)
        .child(left)
        .child(right)
}

/// What a running login asks for (§4.1, Steam Guard).
fn prompts(g: &Gui, m: &Model, p: Palette, cx: &ViewCx) -> El {
    let login = &m.store.login;
    let mut out = panel().gap(12.0);
    if login.prompts.is_empty() {
        out = out.child(muted(p, "Signing in…"));
    }
    let code_prompt = login
        .prompt(LoginPromptKind::DeviceCode)
        .or_else(|| login.prompt(LoginPromptKind::EmailCode));
    if let Some(pr) = code_prompt {
        let words = match pr.kind() {
            LoginPromptKind::EmailCode if !pr.hint.is_empty() => {
                format!("Steam emailed a code to your address at {}.", pr.hint)
            }
            LoginPromptKind::EmailCode => "Steam emailed you a code.".to_owned(),
            _ => "Enter the code from the Steam mobile app.".to_owned(),
        };
        out = out.child(muted(p, words)).child(
            panel()
                .row()
                .align(Align::Center)
                .gap(8.0)
                .child(
                    text_field(p, cx, code_focus(), |g: &mut Gui| &mut g.login.code)
                        .grow()
                        .on_submit(|g, _| submit_code(g)),
                )
                .child(
                    button(p, "submit-code", "Submit")
                        .disabled(g.login.busy)
                        .on_click(|g, _| submit_code(g)),
                ),
        );
    }
    if let Some(pr) = login.prompt(LoginPromptKind::DeviceConfirmation) {
        let words = if pr.hint == "confirm in email" {
            "confirm the sign-in through the link Steam emailed you."
        } else {
            "approve the sign-in in the Steam mobile app."
        };
        let words = if code_prompt.is_some() {
            format!("Or {words}")
        } else {
            capitalise(words)
        };
        out = out.child(muted(p, words));
    }
    out.child(
        button(p, "cancel-login", "Cancel")
            .secondary()
            .focus(FocusHandle::named(SIGN_IN))
            .on_click(|g, _| cancel(g)),
    )
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

pub fn view(g: &Gui, m: &Model, p: Palette, cx: &ViewCx) -> El {
    let store = &m.store;
    let ended = match &store.login.ended {
        Some(LoginOutcome::Failed(e)) => Some(e.clone()),
        _ => None,
    };
    let reason = (!store.status.session_reason.is_empty() && store.account().is_some())
        .then(|| store.status.session_reason.clone());
    let choose = choosing(g, m);
    let main = if store.login.accepted {
        prompts(g, m, p, cx)
    } else if choose {
        accounts(g, m, p)
    } else {
        form(g, m, p, cx)
    };
    // Back to the accounts, from the form, when there are any.
    let back =
        (!choose && !store.login.running && !store.accounts.accounts.is_empty()).then(|| {
            let hover = p.accent;
            panel()
                .id("login-back")
                .focus(FocusHandle::named("login-back"))
                .tab_stop(true)
                .size(28.0, 28.0)
                .center()
                .radius(widgets::RADIUS)
                .border(2.0, Color::TRANSPARENT)
                .cursor(CursorIcon::Pointer)
                .hover_style(move |s| s.background(hover.with_alpha(0.2)))
                .focus_style(move |s| s.border_color(p.focus_ring))
                .tooltip("Back to the accounts")
                .on_click(|g: &mut Gui, cx: &mut Cx<Gui>| {
                    g.login.adding = false;
                    g.login.error = None;
                    cx.focus(first_field(g));
                })
                .child(icon(icons::BACK, 20.0, p.text))
        });
    let top = panel()
        .row()
        .align(Align::Center)
        .gap(12.0)
        .when_some(back, |d, b| d.child(b))
        .child(crate::gui::brand(p, 18.0));
    let dialog = panel()
        .width(BOX.0)
        .min_height(BOX.1)
        .max_width(Length::Fraction(1.0))
        .gap(24.0)
        .padding(Edges {
            top: 28.0,
            left: 40.0,
            right: 40.0,
            bottom: 36.0,
        })
        .radius(widgets::RADIUS)
        .background(p.dialog)
        .shadow(Shadow {
            color: Color::rgb(0).with_alpha(if p.dark { 0.5 } else { 0.12 }),
            offset_x: 0.0,
            offset_y: 12.0,
            blur: 32.0,
            spread: 0.0,
        })
        .child(top)
        .when_some(reason, |d, r| {
            d.child(widgets::callout(p, r, widgets::Tone::Warning))
        })
        .when_some(ended, |d, e| d.child(error_text(p, e)))
        .when_some(g.login.error.clone(), |d, e| d.child(error_text(p, e)))
        .child(main);
    scrolling_page(&g.login.scroll)
        .id("login-page")
        .focus(page_focus())
        .fill()
        .background(p.background)
        .child(
            panel()
                .row()
                .justify(Justify::Center)
                .pad_xy(24.0, 64.0)
                .child(dialog),
        )
}
