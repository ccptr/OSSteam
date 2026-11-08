---
name: m1e-gui-macos
description: M1e status - GUI, macOS discovery and artwork committed; GUI overhaul on branch gui-overhaul for the maintainer; logged-in checks, macOS runs and §20 rows left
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
  overhauled on the branch `gui-overhaul` (gui.md §1, §4): a top bar
  with the pages and an account button, the library as a sidebar list
  beside the grid or the App page, the App page with a hero fading into
  the page, an action card and two columns of cards, Downloads with the
  running job on its own, Settings in sections down the left, a Login
  card. Checked on the gui_states bench by keyboard in both palettes;
  the 10k scroll meets §20 (worst frame 3.8 ms Vulkan, 4.2 ms
  software), first frame 27 ms, no idle wakeups in 10 s; Windows clippy
  and the macOS check clean. Waiting for the maintainer to look at it
  and merge it into `main`. The m1e.md rows run before it were run on
  the old layout.

Left: the rest of the logged-in GUI checks (m1e.md), the macOS
acceptance runs ([hardware-mac-windows](hardware-mac-windows.md)), and
the §20 rows ([reference-hw-questions](reference-hw-questions.md)).
