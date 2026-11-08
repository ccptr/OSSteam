// SPDX-License-Identifier: GPL-2.0-or-later
//! The Downloads page (`gui.md` §4.4): the queue, its order, and history.

use std::time::Instant;

use ossteam_ipc::v1::{self, AssetKind, JobState};
use ossteam_ui::element::{FocusHandle, ScrollHandle, image, panel, text};
use ossteam_ui::scene::Color;
use ossteam_ui::style::{Align, Edges, Length, Styled};
use ossteam_ui::window::ViewCx;

use crate::format;
use crate::gui::Gui;
use crate::icons::{self, icon};
use crate::model::{Asset, Model};
use crate::queue::{self, Move};
use crate::rate;
use crate::theme::Palette;
use crate::thumbnails::{Fit, Thumbnail};
use crate::widgets::{
    self, El, SEMIBOLD, SMALL, Tone, button, error_text, heading_line, muted, pill, progress_bar,
    scrolling_page,
};

/// The band at the top of the page (`gui.md` §1.1), and the app's header
/// image in it.
const BAND_HEIGHT: f32 = 200.0;
const HEADER_IMAGE: (f32, f32) = (230.0, 107.0);

#[derive(Default)]
pub struct DownloadsPage {
    scroll: ScrollHandle,
    update_all_error: Option<String>,
}

pub fn page_focus() -> FocusHandle {
    FocusHandle::named("downloads-page")
}

fn update_all(g: &mut Gui) {
    g.downloads.update_all_error = None;
    g.call(
        |c| c.update(&[], true),
        |g, r, _| match r {
            Ok(jobs) => {
                if let Some(m) = g.model_mut() {
                    for j in jobs {
                        m.store.add_job(j);
                    }
                }
            }
            Err(e) => g.downloads.update_all_error = Some(e.message),
        },
    );
}

/// Reorders the queue: the priority calls run in order on one thread, and
/// the daemon's `JobStateChanged` events redraw the queue.
fn reorder(g: &mut Gui, index: usize, mv: Move) {
    let Some(m) = g.model_mut() else {
        return;
    };
    let q = queue::queue(m.store.jobs.values());
    let Some(job_id) = q.get(index).map(|j| j.job_id) else {
        return;
    };
    let Some(wanted) = queue::moved(&q, index, mv) else {
        return;
    };
    let calls = queue::priorities(&q, &wanted);
    m.job_call(job_id, move |c| {
        for (id, priority) in calls {
            c.set_job_priority(id, priority)?;
        }
        Ok(())
    });
}

fn job_call(
    g: &mut Gui,
    id: u64,
    f: impl FnOnce(&ossteam_ipc::Client) -> Result<(), ossteam_ipc::ClientError> + Send + 'static,
) {
    if let Some(m) = g.model_mut() {
        m.job_call(id, f);
    }
}

/// What a job's line says: its app, phase and progress, rate and time
/// left, and its errors.
struct JobWords {
    name: String,
    detail: String,
    speed: Option<String>,
    fraction: Option<f32>,
    bar: bool,
    errors: Vec<String>,
}

fn words(m: &Model, job: &v1::Job) -> JobWords {
    let id = job.job_id;
    let state = job.state();
    let name = m
        .store
        .app_name(job.app_id)
        .map(str::to_owned)
        .unwrap_or_else(|| format!("App {}", job.app_id));
    let progress = job.progress.unwrap_or_default();
    // A job that stopped part way, paused or failed or queued again,
    // shows how far it got.
    let started = queue::is_unfinished(job) && format::fraction(&progress).is_some();
    // The state itself is in its pill.
    let detail = if state == JobState::Running || started {
        format::progress(&progress)
    } else {
        String::new()
    };
    let mut speed = None;
    if state == JobState::Running
        && let Some(r) = m.rates.get(id)
    {
        let mut s = String::new();
        if let Some(bps) = r.per_second() {
            s = format!("{}/s", format::size(bps as u64));
        }
        if let Some(left) = r.time_left(Instant::now(), rate::remaining(&progress)) {
            s = if s.is_empty() {
                format!("{} left", format::duration(left))
            } else {
                format!("{s}, {} left", format::duration(left))
            };
        }
        speed = (!s.is_empty()).then_some(s);
    }
    let mut errors = Vec::new();
    if state == JobState::Failed
        && let Some(e) = &job.error
    {
        errors.push(e.message.clone());
    }
    if let Some(e) = m.job_errors.get(&id) {
        errors.push(e.clone());
    }
    JobWords {
        name,
        detail,
        speed,
        fraction: format::fraction(&progress),
        bar: state == JobState::Running || started,
        errors,
    }
}

/// The tone of a job's state.
fn tone(state: JobState) -> Tone {
    match state {
        JobState::Running => Tone::Accent,
        JobState::Failed => Tone::Error,
        JobState::Done => Tone::Success,
        JobState::Paused => Tone::Warning,
        _ => Tone::Neutral,
    }
}

/// Pause, Resume and Cancel, and for the Downloads page the moves.
/// `position` is the job's index in the queue and the queue's length.
fn job_buttons(job: &v1::Job, position: Option<(usize, usize)>, p: Palette) -> El {
    let id = job.job_id;
    let state = job.state();
    // Pause and Resume share an id, and so a focus handle: the one that
    // replaces the other keeps the focus.
    let mut buttons = panel().row().align(Align::Center).gap(4.0).no_shrink();
    if let Some((index, len)) = position {
        for (label, tip, key, mv, enabled) in [
            ("Up", "Move up", "move-up", Move::Up, index > 0),
            (
                "Down",
                "Move down",
                "move-down",
                Move::Down,
                index + 1 < len,
            ),
            ("Top", "Move to top", "move-top", Move::ToTop, index > 0),
        ] {
            buttons = buttons.child(
                button(p, widgets::id(key, id), label)
                    .ghost()
                    .small()
                    .middle()
                    .tooltip(tip)
                    .disabled(!enabled)
                    .on_click(move |g, _| reorder(g, index, mv)),
            );
        }
    }
    if matches!(state, JobState::Queued | JobState::Running) {
        buttons = buttons.child(
            button(p, widgets::id("pause-resume", id), "Pause")
                .secondary()
                .on_click(move |g, _| job_call(g, id, move |c| c.pause_job(id).map(drop))),
        );
    }
    if matches!(state, JobState::Paused | JobState::Failed) {
        buttons = buttons.child(
            button(p, widgets::id("pause-resume", id), "Resume")
                .on_click(move |g, _| job_call(g, id, move |c| c.resume_job(id).map(drop))),
        );
    }
    if queue::is_unfinished(job) {
        buttons = buttons.child(
            button(p, widgets::id("cancel", id), "Cancel")
                .danger()
                .on_click(move |g, _| job_call(g, id, move |c| c.cancel_job(id).map(drop))),
        );
    }
    buttons
}

/// A job's line: its app, kind and phase, progress, rate and time left,
/// its error, and Pause, Resume and Cancel. `position` is its index and
/// the queue's length, for the move buttons of the Downloads page.
pub fn job_row(m: &Model, job: &v1::Job, position: Option<(usize, usize)>, p: Palette) -> El {
    let w = words(m, job);
    let state = job.state();
    panel()
        .gap(8.0)
        .pad_xy(0.0, 4.0)
        .child(
            panel()
                .row()
                .align(Align::Center)
                .gap(8.0)
                .child(
                    text(w.name)
                        .font_size(widgets::TEXT)
                        .font_weight(SEMIBOLD)
                        .min_width(0.0),
                )
                .child(pill(p, format::kind(job.kind()), Tone::Neutral))
                .child(pill(p, format::state(state), tone(state)))
                .child(panel().grow())
                .child(job_buttons(job, position, p)),
        )
        .when(w.bar, |d| d.child(progress_bar(p, w.fraction)))
        .when(!w.detail.is_empty() || w.speed.is_some(), |d| {
            d.child(
                panel()
                    .row()
                    .gap(12.0)
                    .child(muted(p, w.detail).grow())
                    .when_some(w.speed, |d, s| d.child(muted(p, s))),
            )
        })
        .children(w.errors.into_iter().map(|e| error_text(p, e)))
}

/// A fact of the running job at the right of the band: an icon and a
/// label in small capitals over the value.
fn band_stat(p: Palette, glyph: ossteam_ui::icon::Icon, label: &str, value: String) -> El {
    panel()
        .row()
        .align(Align::Start)
        .gap(6.0)
        .no_shrink()
        .child(icon(glyph, 14.0, p.accent))
        .child(
            panel()
                .gap(1.0)
                .child(
                    text(label.to_uppercase())
                        .font_size(widgets::LABEL)
                        .font_weight(widgets::BOLD)
                        .text_color(p.muted),
                )
                .child(
                    text(value)
                        .font_size(widgets::TEXT)
                        .font_weight(widgets::BOLD)
                        .nowrap(),
                ),
        )
}

/// The app's header image in the band, or nothing until it arrives.
fn header_image(g: &Gui, m: &Model, app_id: u32, scale: f32) -> Option<El> {
    let device = |points: f32| (points * scale).round() as u32;
    let Asset::Ready(path) = m.asset(app_id, AssetKind::Header, scale > 1.0) else {
        return None;
    };
    match g.artwork.get(
        &path,
        (device(HEADER_IMAGE.0), device(HEADER_IMAGE.1)),
        Fit::Cover,
    ) {
        Thumbnail::Ready(img) => Some(
            panel()
                .size(HEADER_IMAGE.0, HEADER_IMAGE.1)
                .no_shrink()
                .radius(widgets::RADIUS)
                .clip()
                .child(image(img).fill().radius(widgets::RADIUS)),
        ),
        Thumbnail::Loading | Thumbnail::Failed => None,
    }
}

/// The band at the top of the page: the running job, larger, with its
/// rate and time left at the right; or, with none running, what the
/// queue holds and Update all.
fn band(
    g: &Gui,
    m: &Model,
    running: Option<(&v1::Job, (usize, usize))>,
    p: Palette,
    cx: &ViewCx,
) -> El {
    let logged_in = m.store.account().is_some();
    let update_all = button(p, "update-all", "Update all")
        .secondary()
        .disabled(!logged_in)
        .on_click(|g, _| update_all(g));
    let content = match running {
        Some((job, position)) => {
            let w = words(m, job);
            let pct = w
                .fraction
                .map(|f| format!("{:.0}%", f * 100.))
                .unwrap_or_else(|| "…".to_owned());
            let mut stats = panel().row().gap(28.0).align(Align::Start);
            if let Some(r) = m.rates.get(job.job_id) {
                if let Some(bps) = r.per_second() {
                    stats = stats.child(band_stat(
                        p,
                        icons::RATE,
                        "Rate",
                        format!("{}/s", format::size(bps as u64)),
                    ));
                }
                let progress = job.progress.unwrap_or_default();
                if let Some(left) =
                    r.time_left(std::time::Instant::now(), crate::rate::remaining(&progress))
                {
                    stats = stats.child(band_stat(
                        p,
                        icons::CLOCK,
                        "Time left",
                        format::duration(left),
                    ));
                }
            }
            panel()
                .row()
                .align(Align::Center)
                .gap(24.0)
                .when_some(header_image(g, m, job.app_id, cx.scale), |d, h| d.child(h))
                .child(
                    panel()
                        .grow()
                        .min_width(0.0)
                        .gap(10.0)
                        .child(
                            panel()
                                .row()
                                .align(Align::Center)
                                .gap(8.0)
                                .child(
                                    text(w.name)
                                        .font_size(widgets::TITLE)
                                        .font_weight(SEMIBOLD)
                                        .min_width(0.0),
                                )
                                .child(pill(p, format::kind(job.kind()), Tone::Neutral))
                                .child(pill(p, format::state(job.state()), Tone::Accent)),
                        )
                        .child(widgets::progress_bar_of(p, w.fraction, 8.0, p.accent))
                        .child(
                            panel()
                                .row()
                                .align(Align::Center)
                                .gap(14.0)
                                .child(
                                    text(pct)
                                        .font_size(widgets::HEADING)
                                        .font_weight(widgets::BOLD),
                                )
                                .child(muted(p, w.detail).grow().min_width(0.0))
                                .child(job_buttons(job, Some(position), p)),
                        )
                        .children(w.errors.into_iter().map(|e| error_text(p, e))),
                )
                .child(stats)
        }
        None => {
            let q = queue::queue(m.store.jobs.values());
            let words = match queue::counts(&q) {
                c if c.is_empty() => "Nothing is downloading.".to_owned(),
                c => format!("Nothing is downloading: {c}."),
            };
            panel()
                .row()
                .align(Align::Center)
                .gap(16.0)
                .child(
                    text(words)
                        .font_size(widgets::HEADING)
                        .text_color(p.muted)
                        .grow()
                        .min_width(0.0),
                )
                .child(update_all)
        }
    };
    // Near black, with a blue glow at the left.
    let glow = if p.dark {
        Color::rgb(0x0b2a55)
    } else {
        Color::rgb(0xc9ddf3)
    };
    panel()
        .fill_width()
        .height(BAND_HEIGHT)
        .no_shrink()
        .justify(ossteam_ui::style::Justify::Center)
        .pad_xy(32.0, 0.0)
        .background(p.band)
        .child(
            panel()
                .absolute()
                .inset(Edges {
                    left: Length::Px(0.0),
                    top: Length::Px(0.0),
                    ..Edges::all(Length::Auto)
                })
                .width(Length::Fraction(0.3))
                .fill_height()
                .background_gradient(glow, p.band, 0.0),
        )
        .child(content)
}

/// Jobs as rows on bands of their own, a line between each.
fn job_list(rows: Vec<El>, p: Palette) -> El {
    let mut card = widgets::card(p).gap(10.0).pad_xy(18.0, 10.0);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(widgets::divider(p));
        }
        card = card.child(r);
    }
    card
}

pub fn view(g: &Gui, m: &Model, p: Palette, cx: &ViewCx) -> El {
    let logged_in = m.store.account().is_some();
    let queue = queue::queue(m.store.jobs.values());
    let history = queue::history(m.store.jobs.values());
    let len = queue.len();
    let running = queue.iter().position(|j| j.state() == JobState::Running);

    let up_next: Vec<El> = queue
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != running)
        .map(|(i, j)| job_row(m, j, Some((i, len)), p))
        .collect();
    let waiting = up_next.len();
    let up_next: El = if up_next.is_empty() {
        panel().pad_xy(14.0, 4.0).child(muted(
            p,
            "There are no jobs waiting. Installs, updates and verifies wait here.",
        ))
    } else {
        job_list(up_next, p)
    };
    let done: El = if history.is_empty() {
        panel()
            .pad_xy(14.0, 4.0)
            .child(muted(p, "Jobs finished since ossteamd started show here."))
    } else {
        job_list(history.iter().map(|j| job_row(m, j, None, p)).collect(), p)
    };
    let auto = m
        .store
        .setting("content.auto_update")
        .map(|s| s.value == "true");
    let auto = auto.map(|on| {
        text(if on {
            "Automatic updates on"
        } else {
            "Automatic updates off"
        })
        .font_size(SMALL)
        .text_color(p.muted)
        .nowrap()
    });

    let body = panel()
        .gap(18.0)
        .pad_xy(28.0, 24.0)
        .when_some(g.downloads.update_all_error.clone(), |d, e| {
            d.child(error_text(p, e))
        })
        .when(!logged_in, |d| {
            d.child(widgets::callout(
                p,
                "Jobs belong to an account; sign in to see them.",
                Tone::Warning,
            ))
        })
        .child(
            panel()
                .row()
                .align(Align::Center)
                .gap(12.0)
                .child(heading_line(p, "Up next", Some(waiting.to_string())).grow())
                .when_some(auto, |d, a| d.child(a))
                .when(running.is_some(), |d| {
                    d.child(
                        button(p, "update-all", "Update all")
                            .secondary()
                            .small()
                            .disabled(!logged_in)
                            .on_click(|g, _| update_all(g)),
                    )
                }),
        )
        .child(up_next)
        .child(heading_line(
            p,
            "Completed",
            Some(history.len().to_string()),
        ))
        .child(done);
    scrolling_page(&g.downloads.scroll)
        .id("downloads-page")
        .focus(page_focus())
        .fill()
        .background(p.background)
        .child(band(g, m, running.map(|i| (queue[i], (i, len))), p, cx))
        .child(body)
}
