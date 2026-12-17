# M1a acceptance: Session and library

SPEC §21 M1a. **Exit:** on Linux and Windows, a test account logs in
through every login path, and `ossteam library` lists exactly the apps its
licenses grant, with DLC grouped under the parent app. After a restart the
session resumes from the stored refresh token.

Each check's result must match the official client's on the same account
(§19.3). Fill in the account used (a test account, never a personal one),
the date and the build.

## Building blocks

| Item | Status |
|---|---|
| `ossteam-proto`: vendored protos at a pinned commit, `xtask update-protos` | ✅ 2026-10-17 |
| `ossteam-net`: directory, WSS transport, framing, Multi, jobs, service calls, heartbeats | ✅ unit tests and fuzz; live probe without an account 2026-10-17 |
| Reconnection with backoff (NET-4), in the daemon's session worker | built; unit tests for its parts; drop and reconnect against the fake CM 2026-10-17; live 2026-12-17 (see the checklist) |
| `ossteam-auth`: credential and QR sessions, guard codes, logon messages | unit tests; QR begin and poll live without an account 2026-10-17; login with an account ⏳ |
| Access-token renewal (AUTH-3) | ⏳ comes with the first WebAPI use |
| Daemon session subsystem, state database, keyring storage | built; integration tests without an account; live QR start and cancel through `ossteam login --qr` 2026-10-17 |
| Licenses, PICS, change polling, PICS cache | built 2026-10-17; unit tests; licenses, product info and the cache live 2026-12-17; change polling live ⏳ |
| Persona state (PLAY-2) | built 2026-10-17; live run ⏳ (needs an account and a friend) |
| IPC: Daemon methods | ✅ M0 |
| IPC: Session methods | built 2026-10-17 |
| IPC: Library methods `ListApps`, `GetApp`; `AppChanged` | built 2026-10-17 |
| IPC: `GetAsset` and the image cache (`pics.md` §9) | built 2026-10-17; unit tests; live CDN fetch 2026-10-17; through a logged-in library ⏳ (needs an account) |
| CLI: `login`, `logout`, `account`, `status`, `events`, `daemon`, `completions` | built 2026-10-17 |
| CLI: `persona`, `library`, `info` | built 2026-10-17 |
| IPC: Settings methods `GetSettings`, `SetSetting`; `SettingChanged`; overrides in the state database | built 2026-10-17; unit and integration tests |
| CLI: `config` | built 2026-10-17; live run against an isolated daemon 2026-10-17 |
| Daemon integration tests against a fake CM (§19.1 level 3, ADR 0002) | built 2026-10-17: `ossteamd/src/testing/m1a.rs` covers every login path, wrong password and code, `--no-remember`, resume, revocation, reconnection, two accounts, the library with DLC, change polling and persona state |
| `cm.md` §7 and `auth.md` §8 captures of the official client | ⏳ needs a capture setup |

## Checklist

The 2026-12-17 Linux runs used the maintainer's personal account, which
they allowed for that session only, as no test account was at hand. The
results below say nothing more about it.

| Check | Linux x86_64 | Windows x86_64 |
|---|---|---|
| Credential login, no Steam Guard | ⏳ (the 2026-12-17 run had no password at hand) | ⏳ |
| Credential login, email code | ⏳ | ⏳ |
| Credential login, mobile authenticator code | ⏳ | ⏳ |
| Credential login, approval in the mobile app | ⏳ | ⏳ |
| QR login, including a rotated challenge | ✅ 2026-12-17, twice with `--qr --no-remember`, approved in the mobile app, logged on with persona online. The rotation is ⏳: each login got one challenge, none rotated before the scan | ⏳ |
| Wrong password and wrong code fail with exit code 4 | wrong password ✅ 2026-12-17: "Steam refused the sign-in: INVALID_PASSWORD (5)", exit code 4. Wrong code ⏳ (needs the right password first) | ⏳ |
| `--no-remember` leaves no stored token | ✅ 2026-12-17: logged on through QR, no remembered accounts, no item for service `ossteam` or `ossteam-guard` in the Secret Service keyring and no `secrets.json`; after the daemon restarted, logged out | ⏳ |
| Restart resumes from the stored token | ✅ 2026-11-04, test account, after a stop and after a SIGKILL | ⏳ |
| Revoked token: daemon stops retrying and asks for login | ⏳ | ⏳ |
| Connection drop: `status` shows `connecting`, then reconnects | ✅ 2026-12-17: the daemon ran under gdb, which called `shutdown()` on its CM socket while it was logged on. `status` showed `connecting` with *connection lost: peer closed connection without sending TLS close_notify* at once; it logged on again 0.6 s later through another CM server, sent the persona state again and received the license list. A loss through the network (no FIN, heartbeat timeout) is not covered | ⏳ |
| Two remembered accounts; `account switch` | ⏳ | ⏳ |
| `library` lists exactly the licensed apps, DLC under parents | in part 2026-12-17, against the store's `dynamicstore/userdata` for the account (the store's view, not the official client's library): the granted packages are exactly the store's owned packages; every app the store lists as owned is in the list, DLC under its game, and DLC whose game is not owned on its own with its parent named (`pics.md` §7). The list also holds the apps those packages grant that the store does not list as owned, most of them from package 0 (SDKs, dedicated servers, redistributables, Spacewar, free Valve games), the rest tools, configs, demos and content packs. ⏳: which of them the official client's library shows, so what the CLI shows by default (`pics.md` §7) | ⏳ |
| PICS change polling picks up an app update | ⏳ | ⏳ |
| `persona online / invisible / offline` shows on a friend's client | ⏳ | ⏳ |
| §20: CLI round trip ≤ 50 ms p95, idle RSS ≤ 60 MB, idle wakeups ≤ 1/s | ❌ 2026-12-17, release build of 2ba7359, logged on, an `ossteam events` client attached, 5 minutes idle on the development machine (interim, `reference-hw.md` §5): 0.33 wakeups a second across the daemon's threads (CM I/O 0.20, PICS 0.06, session 0.02) ✅; 100 runs of `ossteam status` p95 1.8 ms ✅; **RSS 63.3 MB** (peak the same) ❌, 51 MB of it anonymous, a single 40 MB mapping, while the PICS cache on disk is 6.4 MB | ⏳ |

Development machine, for comparison only (`reference-hw.md` §4; not
results): on 2026-10-19 the release `gui_bench_library_of_10k_apps`
daemon, logged on to the fake CM (heartbeat every 9 s, PICS polled every
60 s), idle for 5 minutes, woke 0.23 times a second across its own
threads (CM I/O 0.14, PICS 0.08), from voluntary context switches in
`/proc/<pid>/task/*/status`. Before ADR 0001's amendment its CM I/O
thread alone woke 1.03 times a second. 100 runs of `ossteam status`
(release) took 2.4 ms at p95. Its RSS (80 MB) is not the daemon's: the
fake CM and its 10,000-app fixture share the process. The real daemon,
logged out, sat at 11 MB with no wakeups in a minute.

The fake-CM tests check the daemon against our spec pages, not against
Steam. They do not tick any box here: each check still needs a live run
that matches the official client (§19.3).

✅ verified · ❌ failed · ⏳ not yet run
