---
name: m1a-session-library
description: M1a status - Linux live run 2026-12-17 in part; idle RSS 63 MB over the 60 MB budget; logins with a password, Windows and the official client's library left
metadata:
  type: project
---

Idle wakeups (§20): the CM I/O thread capped every poller wait at the
1 s CONC-2 slice, so it woke 1.03 times a second when logged on and
idle. `CancelToken::on_cancel` (ossteam-types) now wakes the poller
(f24cdc6). The GUI row was dry-run on the gui_states bench (4a986d3).

Linux live run, 2026-12-17, on the maintainer's personal account, which
they allowed for that session only (no test account at hand; see
[test-account-only](../../AGENTS/rules/test-account-only.md)). Results
are in `docs/acceptance/m1a.md`:

- Passed: QR login, `--no-remember`, a wrong password (exit 4), the
  connection drop (cut with gdb, reconnected in 0.6 s through another
  CM), wakeups (0.33/s) and the CLI round trip (p95 1.8 ms).
- Library: the granted packages match the store's owned packages
  exactly and nothing the store lists is missing. Open: which of the
  extra apps the packages grant (package 0's SDKs, servers and free
  games, tools, configs, demos) the official client's library shows,
  which settles what the CLI shows by default (`pics.md` §7).
- **Failed: idle RSS 63.3 MB, budget 60 MB.** 51 MB anonymous, one
  40 MB mapping; the PICS cache on disk is 6.4 MB, so the in-memory app
  info is the first suspect. Not investigated yet.

Left on Linux: password logins (each Steam Guard kind), a wrong code, a
QR challenge that rotates, revocation, change polling, two accounts and
persona on a friend's client. The last two need a second account.
Windows: every row.
