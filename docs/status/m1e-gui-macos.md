---
name: m1e-gui-macos
description: M1e status - GUI, macOS discovery and artwork committed; GUI look and layout overhauled 2026-11-07, then made Steam-like 2026-11-08, accepted and merged into main 2026-11-25 (not pushed) with an account choice at start and the QR login beside the password; logged-in checks, macOS runs and §20 rows left
metadata:
  type: project
---

Committed: spec `docs/spec/gui.md` and IPC schema 8 (6e8c005); GUI
connection, store, pages and widgets (3ce5c9a); measurable §20 GUI
budgets and runbook `docs/acceptance/m1e.md` (c21e8f8); macOS discovery
(daca257, 7e96d11; see [macos-discovery](../../AGENTS/steamworks/macos-discovery.md)); App page
artwork through the bounded cache (df34a07); gui.md §7 integration test
`testing::gui` in ossteamd (145c5e2: ossteam-gui is now a lib plus a
thin bin and a dev-dependency of ossteamd; the proptest git source is
patched to crates.io). Compare LibraryFolder without `free_bytes`,
which changes under the parallel suite.

- Keyboard-only row ✅ on Linux (887ef16); see [focus](../../AGENTS/gui/focus.md).
- No-daemon/Retry row ✅ on Linux on the real install (bc81f09).
- The M1a–M1d rows were dry-run on the gui_states bench (4a986d3,
  943535e, 22fe26d, abf4bdb..e86b78f) and recorded in m1e.md. Each still
  needs its live run.
- The GUI moved to `ossteam-ui` on `main` (2026-11-03)
  ([gui-toolkit-adr-0004](gui-toolkit-adr-0004.md)); the rows passed
  before were run again on it, and on 2026-11-03 parts of the M1a, M1b
  and M1c rows ran live on the test account (recorded in m1e.md).
- Open, seen once: [lost-keyboard-focus](../../AGENTS/gui/lost-keyboard-focus.md).
- Windows cross-clippy of the workspace is clean (706f5d8). The fake
  CM's QR auto-approval is Linux-only.

- 2026-11-07, at the maintainer's request: the GUI's look and layout
  overhauled (gui.md §1, §4): a top bar
  with the pages and an account button, the library as a sidebar list
  beside the grid or the App page, the App page with a hero fading into
  the page, an action card and two columns of cards, Downloads with the
  running job on its own, Settings in sections down the left, a Login
  card. Checked on the gui_states bench by keyboard in both palettes;
  the 10k scroll meets §20 (worst frame 3.8 ms Vulkan, 4.2 ms
  software), first frame 27 ms, no idle wakeups in 10 s; Windows clippy
  and the macOS check clean. On `main` the same day. The m1e.md rows run before it were run on
  the old layout.

- 2026-11-08, at the maintainer's request, on branch `gui-steam-look`
  (not pushed): the GUI follows the official desktop client's layout,
  sizes and dark colours, with ossteam's own icons, open font and no
  Valve art (gui.md §1.1, a spec change that needs the maintainer's
  sign-off; SPEC.md unchanged). `ossteam-ui` gained linear gradients
  (both renderers) and icons from SVG path data (zeno). Login opens on
  account tiles (gui.md §4.1); the light palette stays (GUI-4). Checked
  on a headless sway against the real daemon (test account) and the
  gui_states bench, by keyboard and a virtual pointer, both palettes.
  On Hyprland (DP-1, 180 Hz, scale 1.33), release: 10k scroll worst
  frame 3.3 ms in both renderers, none over 16 ms, at most one missed
  5.6 ms refresh a run; first frame at most 34 ms (Vulkan), 48 ms
  (software); idle, nothing wakes in 10 s on the headless sway (on
  Hyprland the main thread wakes about once a second, for its pings).
  Windows clippy and the macOS check of ossteam-ui and ossteam-gui
  clean.

- 2026-11-25: the maintainer accepted the Steam-like look, with two
  changes, both following the official client: an option to choose
  the account each time ossteam starts (`session.ask_account_at_start`,
  the client's `always_show_user_chooser`; auth.md §6, ipc.md §5.4,
  switch under the account tiles and in Settings, Account), and the QR
  login running beside the password from the moment the form shows
  (gui.md §4.1; ipc.md §5.2: a QR and a credential login at once, the
  QR one ended when Steam accepts the password, `LoginEnded.qr`). Both
  read from the client's `steamui` code and the SteamDatabase
  protobufs, not observed in its window. Daemon tests in m1a.rs; GUI
  checked on a headless sway with the gui_states bench (form with QR,
  QR sign-in, tiles and the switch). Not run live yet: the QR beside
  the password on the test account, and a daemon start with the
  setting on. Where the Login page still differs from the official
  client is listed in gui.md §4.1. Branch `gui-steam-look` merged into
  `main` the same day; not pushed.

Left: the rest of the logged-in GUI checks (m1e.md), the macOS
acceptance runs ([hardware-mac-windows](hardware-mac-windows.md)), and
the §20 rows ([reference-hw-questions](reference-hw-questions.md)).
