---
name: m1d-compat-tools
description: M1d status - compat tool list, mappings, chain launch and install scripts in the prefix committed (scripts run live 2026-11-05); since 2026-11-07 they follow the official client (applied at install and verify, the prefix deleted at uninstall); on 2026-11-07 a tool installed at the first launch, stop under Proton and the tool settings passed live; the remaining live rows left
metadata:
  type: project
---

Committed: spec `docs/spec/compat-tools.md` (682de1c); tool list,
mappings, manifests and chains in `ossteam-launch/src/compat/`
(02c4a02); settings and install platform, schema 6 (4e7086a); chain
launch with a deferred Launch reply while tool jobs run (e46bba8); GetApp
`compat`, `info` output and `uninstall --remove-compat-data`, schema 7
(67d6d46); steamclient.so copies and the abstract socket
`ossteam-game-<uid>` (a5fbf2f); runbook `docs/acceptance/m1d.md`
(3b87938). Daemon tests: `crates/ossteamd/src/testing/m1d.rs`.

Left:
- Install scripts in the prefix (compat-tools §7): built 2026-11-05
  (f8543d4) and run live with Spacewar the same day
  ([m1d](../acceptance/m1d.md)): its two registry values landed under
  `Wow6432Node`, and a second start planned nothing. Since 2026-11-07
  they follow the official client (§7.1): applied at the end of an
  install or update and again at verify, nothing removed, the prefix
  deleted at uninstall, paths on Wine's drive (`S:`); run live with
  Spacewar the same day
  ([install-scripts-in-prefix](install-scripts-in-prefix.md)). Unverified: how
  Proton's `steam.exe` runs a `.cmd` entry and whether `run` returns its
  exit code; Spacewar had no entry due.
- `steamclient.dll` in the prefix (compat-tools §6.3): ossteam's own
  DLLs since 2026-11-05, run live with Spacewar (32-bit); before that
  no Windows game under Proton got past `SteamAPI_Init`. Proton 9.0-4
  too since 2026-11-07 (18010, 32-bit, connected). 64-bit games are
  unverified.
- Live runs: Spacewar starts under Proton Experimental (it stops at
  `ISteamController::Init`, [m1c-play](m1c-play.md)), and Counter-Strike 2
  runs in sniper ([discovery-entries-official-steam](discovery-entries-official-steam.md)).
  On 2026-11-07 the Penny Arcade Episode One demo (18010) ran under
  Proton 9.0-4, which its first launch installed as a job, and `stop`
  ended every process of its prefix; `config set compat.tool.*` and
  CS2's `info` passed too ([m1d](../acceptance/m1d.md)). Left: the
  official client's default for a Windows-only title, stats and
  playtime through Proton (Spacewar is stopped), a native title's stats
  in the runtime, a tool update, and a data directory outside home.
- The `use_tool_subprocess_reaper` SIGINT stop path ran live 2026-11-07
  (scout on soldier and sniper).
- Seen 2026-11-04: an app with no `oslist` anywhere (Europa Universalis
  III Demo, 22150) gets `proton_experimental` as a title without a Linux
  version (§2), but its only choice is `none`, since §8's choices come
  from the platforms of its launch options or `common/oslist`, and it
  names none. Which platform the official client takes such an app for
  is not in the spec; settle that before changing either rule.
