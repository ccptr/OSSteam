# M1b acceptance: Content

SPEC §21 M1b. **Exit:** on Linux and Windows, a title with DLC depots
installs, updates through a delta, survives a daemon kill in the middle of
a download and resumes, verifies and repairs a corrupted file, and
uninstalls cleanly. The download-throughput budget is met.

Each check's result must match the official client's on the same account
(§19.3): the same files, byte for byte, in the same layout. Fill in the
account used (a test account, never a personal one), the title, the date
and the build.

## Building blocks

| Item | Status |
|---|---|
| `content.md` and ADR 0003 (HTTPS only) | written 2026-10-17 |
| `ossteam-content`: server list, rotation, manifests, chunks, depot keys, throttle | built 2026-10-17; unit tests |
| Depot selection (CONT-2, `content.md` §6) | built 2026-10-17; unit tests |
| Downloader: retries, rotation, CDN auth tokens | built 2026-10-17; tests against the fake CDN |
| Install engine: install, delta update, verify, journal and resume, removed depots, links | built 2026-10-17; tests against the fake CDN |
| Library folders (`ipc.md` §5.5) | built 2026-10-17 |
| Jobs and their scheduling in the daemon (`ipc.md` §5.6) | built 2026-10-17 |
| Update detection and `content.auto_update` | built 2026-10-17 |
| Settings `content.bandwidth_limit`, `concurrent_jobs`, `download_threads`, `language` | built 2026-10-17 |
| CLI: `install`, `update`, `verify`, `uninstall`, `jobs`, `folders`; install state in `info` | built 2026-10-17 |
| Daemon integration tests against the fake CM and CDN | built 2026-10-17: `ossteamd/src/testing/m1b.rs` covers install with DLC, delta update, verify and repair, uninstall, resume after a stop, auto-update, a refused DLC key, folders and job controls |
| Install scripts (CONT-8): `install-scripts.md`; parsing, variables and due checks in `ossteam-content` | written 2026-10-17; unit tests |
| Install scripts: recorded with the install; on Windows, the registry, processes and the elevated helper; removal at verify, uninstall entries and removal at uninstall | built 2026-10-17; unit tests and a daemon test against a fake registry (`testing/m1b.rs`); Windows code type-checked only, never run |
| Install scripts before the first start: registry writes (§2.6), firewall rules, Run Process | ⏳ M1c, with launching |
| Depots shared from an app outside the library (`depotfromapp`, for example 228980): its info is fetched with the library's (`pics.md` §5) | built 2026-10-17; daemon test with `sharedinstall` and an update in the source app |
| Captures of the official client's content requests (`content.md` §13) | ⏳ needs a capture setup |

## Checklist

| Check | Linux x86_64 | Windows x86_64 |
|---|---|---|
| Install a title with DLC depots; files match the official client's | ✅ 2026-11-07, and in part 2026-11-04: Counter-Strike 2 (730, build 26393695) against the official client's install of the same build. ossteam had also installed the Workshop Tools DLC depot (2347779), which the official client leaves out as optional DLC (`DisabledDLC`); now left out unless `content.optional_dlc.730` names it (`content.md` §6 rule 5). With it out: the same nine depots and manifests, every directory and file the same type, size and mode, and the 3,270 files byte for byte, but for five the game wrote when it ran and no manifest lists (shader and fontconfig caches, `csgo.signatures`, `rpt/`). The tree began as a copy of the official one and ossteam updated it, so most files were kept in place, not downloaded. Turned on, the DLC installed (908 files, 698 MiB); turned off, it went, with the directories its manifest does not list (`content.md` §10). On 2026-11-07, Source Filmmaker (1840, build 489744, through Proton) with one optional DLC, the Dino D-Day Content Pack (322050), turned on in both clients: in the official client's properties, where all seven of its optional DLC were off by default, and in `content.optional_dlc.1840`. Both installed depot 1841, the DLC's depot 322050 and the shared 228983 (from 228980), with the same manifests, and the official client recorded the choice as `optionaldlc` "322050" under `UserConfig` and `MountedConfig`. Both installs were downloaded, not copied. The 106,184 entries of the official tree, directories and files, had the same type, size and mode in ossteam's, and every file the same SHA-1; ossteam's held 615 more, all empty directories under `game/portal2` left by an earlier first install with the Portal Content Pack that was cancelled (status m1b-content); its `Steamworks Shared` held the 8 entries of the official one, the same, and .NET 4.7 from Spacewar's depot 229006 | ⏳ |
| `info` shows the install: path, size, branch, build, depots | ✅ 2026-11-04, Half-Life 2: Demo (219) and Counter-Strike 2 (730); `build` only for an app with a `branches` section (219's depots come from app 220); the text marked no depot as installed until then (now `installed`), `--json` gives each installed depot's manifest | ⏳ |
| A new build is detected and installed as a delta (only changed chunks fetched) | ✅ 2026-11-06, Counter-Strike 2 (730), build 26393695 to 26445667: detected 2026-11-05 and queued by `content.auto_update`; that run failed after 25 s, one chunk refused with HTTP 503 five times in a row (§7 retries without waiting), and `update` then said "no updates to install" while the failed job stood. Resumed 2026-11-06, it finished in 30 s: 51,334,000 bytes downloaded (the official client: 51,333,744), 408,336,215 bytes written to 18 files (the official client stages 408,336,175), the other chunks copied from the installed files. After it: the official client's nine manifests of the same build, no path more or less but for files the game wrote, and the 3,819 files both trees hold byte for byte but for 7 the game wrote (fontconfig and shader caches, `console.log`). The 256 and 40 bytes of difference in the totals are not explained | ⏳ |
| Kill the daemon (SIGKILL / TerminateProcess) mid-download; the job resumes from its journal after a restart | ✅ 2026-11-04, two installs running (219 at 338 MiB, 18010 at 83 MiB): both went on from there. 18010's download total shrank by 1 MiB (237.1 to 236.1 MiB), the journal's lag (`content.md` §9) | ⏳ |
| Corrupt an installed file; `verify` repairs it and only it | ✅ 2026-11-04, 219: 16 bytes overwritten in a 127 MiB `.vpk`; verify repaired 1 file, fetched one chunk (0.9 MiB), the SHA-256 back to the original, no other file's time or size changed | ⏳ |
| `uninstall` removes the files, the manifests and the record, and nothing else | ✅ 2026-11-04, 219 in a second folder: `apps/Half-Life 2`, its three manifests and its rows gone; the folder's `.ossteam/library.toml` and the other apps' rows kept | ⏳ |
| A second library folder: install there, `folders list` shows it, removal refused while used | ✅ 2026-11-04: 219 installed there; removal refused with exit 8 while it was, allowed after the uninstall | ⏳ |
| `jobs pause`, `resume`, `cancel`, `priority` | ✅ 2026-11-04: pause held 219 at 155.7 MiB, resume went on; priority 5 on a queued job kept it queued behind the running one (`ipc.md` §5.6); cancel of 22150's first install at 3 % emptied staging and left it not installed, with the 349 files already in place left in `apps/` | ⏳ |
| `content.bandwidth_limit` holds the rate within 10 % | ✅ 2026-11-04, 18030: 2,031 KiB/s at a limit of 2,048 (40 s) and 3,954 at 4,096 (20 s), once each read was charged what it returned; before that, 490 to 690 KiB/s at 2,048 | ⏳ |
| `content.concurrent_jobs` 2 runs two installs at once | ✅ 2026-11-04: set while 219 ran, 18010 started at once | ⏳ |
| A beta branch without a password installs | ✅ 2026-11-04, Spacewar (480) `previous` (build 316058): depot 481 at that branch's manifest; the shared depot 229006 skipped, since app 228980 has no `previous` branch (`content.md` §6 rule 7, unverified against the official client); reinstalled from `public` after | ⏳ |
| Install scripts run (CONT-8) | n/a | ⏳ |
| §20: download saturates 1 Gbit/s on reference hardware with default settings | ⏳ | ⏳ |

The fake CDN tests check the daemon against our spec pages, not against
Steam. They do not tick any box here: each check still needs a live run
that matches the official client (§19.3).

✅ verified · ⏳ not yet run
