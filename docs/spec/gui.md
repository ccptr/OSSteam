# The graphical client

| | |
|---|---|
| Status | Draft for M1e. The layout and colours follow the official desktop client (observed 2026-11-07, §1.1); the drawing, icons, wording and font are ossteam's own. The GUI is on `ossteam-ui` (ADR 0004, accepted 2026-11-03) |
| Requirements | SPEC §16 (GUI-1 to GUI-5), LEAF-1 to LEAF-3, CONC-3, D-2, §20 |
| Code | `crates/ossteam-gui` |

`ossteam-gui` is a leaf client (LEAF-1): it shows what the daemon reports
and asks the daemon for every change. This page covers how it talks to
the daemon, what it keeps, its views, the IPC each view uses, and its
keyboard map. Its layout, sizes and colours follow the official
desktop client's (§1.1), so that someone who knows that client finds
their way; nothing of Valve's is copied: no logos, artwork, icons,
fonts or text (LIC-8, RE-2). The GUI shows only what ossteam does: a
part of the official client ossteam does not have (the store, friends,
the community) has no button that would do nothing (SPEC §2.1). What
the GUI shows about an account, an app or a job must be what the
daemon reports, and the same thing the CLI would print.

## 1. Window and navigation

One window. From top to bottom:

- the top bar, in two rows: a thin one with ossteam's mark and name at
  the left and the account button at the right: the account's picture
  (its first letter on a colour from its Steam ID), its persona name in
  the accent colour, a dot for its persona state, and a chevron, or *Not
  signed in* (§4.6); and under it the pages as large upper-case words,
  LIBRARY, DOWNLOADS (with the number of unfinished jobs, when there
  are any) and SETTINGS, the one shown in the accent colour with a line
  under it;
- the page;
- the status bar (§4.7).

The Library page is a sidebar beside a main pane (§4.2). The App page
(§4.3) opens in the main pane, beside the sidebar, until it is closed.
Notices (§2.4) appear over the bottom right corner of the page.

### 1.1 The look

The official client's library, game page, downloads, settings and
sign-in windows were looked at on the test account on 2026-11-07, at
scale 1 in a window of 1600 × 1000 points, for their layout, sizes and
colours; these are facts about its appearance, written down in our
words. ossteam draws the same arrangement with its own controls
(`theme.rs`, `widgets.rs`) and icons (`icons.rs`, simple shapes of its
own drawn by `ossteam-ui`), in the system font:

- **Bars.** The top bar is 78 points high and the status bar 44, both
  in the darkest colour (`#171d25`). The page words are 19 points,
  semibold; the one shown is in the accent blue (`#1a9fff`) over a
  line 3 points high.
- **The library.** The sidebar is 272 points wide and a little lighter
  than the bars (`#24282f`), with a dark line along its edge. At its
  top, a full-width button for the grid of every app with a square
  button beside it, the filters, and the search with a magnifier; then
  a heading in small capitals with the count shown and the count in
  total (`ALL (12/189)`), and rows 28 points high: the app's name,
  bright when installed and grey when not, the row chosen in a muted
  blue (`#3e4e69`). The main pane is a dark blue-grey (`#2a2f38`); its
  grid has a heading with the number of apps in grey and a line to the
  right edge, and capsules of 2:3 art (150 × 225 points) without names
  under them: the name shows only where there is no art.
- **The game page.** The hero runs the main pane's whole width, 320
  points high, the logo over its bottom left corner; under it a bar on
  a darker band holds the main action, a large green button with a
  triangle and an upper-case word, then the facts of the install in
  small capitals over their values, and the lesser actions at the right.
  Under the bar, cards without borders and with square corners, on a
  colour a little lighter than the page, each under a heading in small
  capitals.
- **Downloads.** A band 200 points high, near black with a blue glow
  at the left, holds the running job and, at the right, its rate and
  time left in small capitals over their values; under it *Up next*
  with its count in grey and a line to the right edge, then the jobs,
  then *Completed* the same way.
- **Settings.** A column of sections at the left, each with an icon,
  under a heading in accent-coloured capitals; the section shown is
  lighter. Beside it the section's title, large and bold, and its
  settings as rows on a band lighter than the page, the control at
  the right.
- **Signing in.** A box 700 × 440 points in the middle of the window,
  near black (`#191a1e`): labels in small accent-coloured capitals,
  fields on a grey (`#32353c`) with square corners, and the main button
  a gradient from cyan to blue. Choosing an account (§4.1) is the same
  box with a large heading and a tile 96 points square for each
  account.
- **Controls.** Corners are nearly square (3 points). The main buttons
  are gradients: Play from a light to a darker green, other main
  actions from cyan to blue; others are a flat grey-blue that lightens
  under the pointer. States show as small coloured words in tinted
  boxes (a job's state and kind, *Update*, *Running*, a setting's
  source).

The official client is dark only; ossteam follows the system's light or
dark appearance (GUI-4), with a light palette of the same arrangement:
light greys for the bars, the sidebar and the page, and the same blue
and green.

Two states replace the whole window content:

- **No daemon.** While the GUI connects, and whenever it cannot reach
  the daemon, it shows why instead of empty pages (§16.2): the
  connection error, or "ossteamd stopped" after `DaemonStopping`. A
  Retry button connects again and, unless the GUI was started with
  `--no-autostart`, starts the daemon (D-2).
- **No account.** While the daemon has no active account, or the active
  account needs to log in again (`SessionChanged.login_required`, or
  `GetStatus.session_reason` with no logged-on account), the window shows
  the Login page (§4.1). Downloads and Settings stay reachable from it,
  because folders and settings do not need an account.

## 2. The daemon connection

### 2.1 Threads

The GUI holds one `ossteam_ipc::Client` and is synchronous (CONC-3,
ADR 0004). The main thread runs the window's event loop; the other
threads hand it their results as messages through `ossteam_ui::Sender`,
which wakes the loop:

- A **reader thread** takes events from the client and sends each to
  the main thread, which applies it to the store (§3).
- **Calls** run on a pool of four GUI-owned threads, and each result
  comes back as a message for the view that made the call. Images are
  decoded on threads of their own, so a call that blocks for its whole
  timeout (30 s, 90 s for logins) never stalls the library's artwork.
- `Launch` waits without a timeout while compatibility tools install
  (`launch.md` §8), so each launch gets a thread of its own.

### 2.2 Connecting

On start, and on Retry, the connection thread connects (starting the
daemon unless `--no-autostart`), subscribes to every topic (`DAEMON`,
`SESSION`, `LIBRARY`, `JOBS`, `GAMES`, `NOTICES`), and then reads the
initial state: `GetStatus`, `GetVersion`, `ListAccounts`, `ListApps`,
`ListJobs`, `ListRunning`, `GetSettings` and `ListLibraryFolders`. It
subscribes first so that no change between a read and the
subscription is lost; an event about something not read yet is applied
to the read result once it arrives (§3).

When the connection closes, every page is replaced by the No daemon
state. The GUI does not reconnect on its own: a daemon that stopped may
have been stopped on purpose (ipc.md §6).

### 2.3 Errors

A failed call shows its `Error.message` next to the control that made
it, or as an error notice when there is no such place. `NOT_LOGGED_IN`
also shows the Login page. Errors are never retried silently.

### 2.4 Notices

`Notice` events, and errors that have no control to sit next to, are
listed in the bottom right corner, newest last. Info notices disappear
after 8 s; warnings and errors stay until dismissed.

On Linux, when `GetStatus.game_isolation` says no private `~/.steam` can
be made (`steamworks-abi.md` §1.1.6), the GUI shows a warning notice once
per connection: that games are not isolated from the real `~/.steam`, and
why. When `launches_blocked` is set, the notice also says that games
cannot be launched while the official Steam client owns `~/.steam`, and
names the ways out (§1.1.4).

## 3. The store

The store is a plain struct holding the daemon's latest answers. It is
the GUI's only copy of daemon state, and it changes only by replies and
events (GUI-2):

| Store field | Read with | Kept current by |
|---|---|---|
| status | `GetStatus` | `SessionChanged` (connection, account, logged on, reason, persona state); on Linux, `game_isolation` alone read again after a `Notice`, by which the daemon tells of its changes (`steamworks-abi.md` §1.1.6) |
| accounts | `ListAccounts` | read again after `SessionChanged` and `LoginEnded` |
| library | `ListApps` | read again after `AppChanged`, at most every 250 ms, and when the active account changes |
| app details | `GetApp`, `GetLaunchOptions`, for open App pages only | read again when `AppChanged` names the app, or a job of the app changes state |
| jobs | `ListJobs` | `JobStateChanged` replaces or adds the job; `JobProgress` replaces its progress; read again when the active account changes |
| running games | `ListRunning` | `GameStarted` adds, `GameExited` removes |
| shim reports | `GetApp.last_shim_report` (§5) | `ShimReport` replaces the app's |
| game exits | none: the daemon keeps no record | `GameExited` replaces the app's |
| settings | `GetSettings` | `SettingChanged` replaces the setting |
| folders | `ListLibraryFolders` | read again after a job of any app changes state, and after adding or removing a folder |

Views keep only view state: the page shown, text typed, selection,
scroll position, which menus are open, and the download rates of §4.4.

When the active account changes, the store drops the library, jobs,
app details, shim reports and game exits of the old one and reads them again; an
open App page closes.

A reply and the event about the same change reach the store by
different paths (§2.1), so a reply can arrive after a newer event. A job
a reply carries (`Install`, `PauseJob` and the like) is therefore added
only when the store does not have that job yet; otherwise the job's
`JobStateChanged` decides. This shows a new job at once without letting
a late reply undo a newer state (GUI-2).

A login started here takes `LoginPrompt` events from the moment the
request is sent, for the same reason; prompts of a login another client
started are not shown. A `QR_URL` prompt and a `LoginEnded` with `qr`
set belong to the QR login, the others to the password login (§4.1).

## 4. Pages

### 4.1 Login

The page is a box in the middle of the window (§1.1), in one of two
states:

- **Choose an account.** Shown first when `ListAccounts` has accounts
  and none is signed in: at startup when the daemon was asked to wait
  for a choice (`session.ask_account_at_start`, `ipc.md` §5.4), and
  when the active account logged out or its token was rejected. A
  heading, a tile for each account (its picture, large, and its persona
  name under it, and its account name when the persona name differs), a
  tile with a plus to add one, and under them the switch *Ask which
  account to use each time ossteam starts*, which sets
  `session.ask_account_at_start` (the official client shows its own
  such switch in the same place, and in its interface settings).
  Choosing an account calls `SwitchAccount`; the plus shows the sign-in
  form, which has a back arrow to return. Arrows move between the
  tiles, and Enter chooses. An account whose token was rejected is not
  listed by the daemon; it logs in again through the form.
- **Sign in.** Shown first when there are no accounts, and after the
  plus. Two columns: at the left the account name, the password,
  "Remember me" (default on) and Sign in, sent with
  `LoginWithCredentials`; at the right the QR code, with the text "Scan
  it with the Steam mobile app". As the official client does, the QR
  login starts as soon as the form shows (`LoginWithQr`, with the
  form's Remember me) and runs beside the password: the code is there
  while the password is typed, while it is being sent, and after Steam
  refuses it, and the first of the two to finish signs in. The code is
  that of the latest `LoginPrompt` with `QR_URL`, drawn from the URL in
  the GUI; it is never fetched. A QR login that ends without signing
  in (the code expired, Steam was unreachable) leaves the error in the
  code's square with *Try again*, which starts a new one. Leaving the
  form (the back arrow, another page) cancels the QR login, and coming
  back starts a new one; changing Remember me starts a new one with the
  new choice.
- **Steam Guard.** Once Steam accepts the password, the daemon ends the
  QR login (`ipc.md` §5.2) and the form gives way to what the password
  login asks for: a code field for `EMAIL_CODE` (naming `hint`'s
  domain) or `DEVICE_CODE`, sent with `SubmitGuardCode` and the
  prompt's kind; for `DEVICE_CONFIRMATION`, the text that the sign-in
  waits for approval in the mobile app, or by email when `hint` says so.
  When both a code and a confirmation are offered, both show.

Cancel calls `CancelLogin` and brings the form back, with a new QR
login. `LoginEnded` with an error shows it above the form and keeps the
account name, and the cursor goes to the password field so the password
can be typed again; with an account, the GUI goes to the Library page.
The password field is cleared as soon as the request is sent, and its
buffer is zeroed (IPC-10).

**Where the Login page differs from the official client.** These are
from the official client's UI code (read 2026-11-25), not from
watching its window:

- **Narrow screens.** The official client shows the QR code at once
  only on a screen at least 700 pixels wide; on a narrower one it
  offers a button that shows it. ossteam always shows it at once.
- **A scanned code.** Once a phone has scanned the code, the official
  client blurs it and shows a spinner until the sign-in finishes or
  fails. ossteam keeps showing the code: the daemon does not pass on
  that the code was scanned (`had_remote_interaction` in Steam's poll
  answer).
- **An ended QR login.** The official client blurs the code and puts a
  round arrow over it to start a new one. ossteam shows why the login
  ended, in words, with *Try again*.
- **Other password failures.** A wrong password leaves the form and the
  code in both. For any other failure (Steam unreachable, too many
  attempts) the official client replaces the form and the code with
  the error and a way to try again; ossteam keeps the form and the
  QR login, with the error above them.
- **The last account's token rejected.** The official client opens the
  form with that account's name filled in. ossteam opens the form
  empty; the daemon has already forgotten the account (§4.1, *Choose an
  account*).
- **The account tiles.** The official client shows at most eight
  accounts, and each has a menu to remove it. ossteam shows every
  remembered account and cannot remove one there: only `Logout` forgets
  an account, and only the active one, so removing another means
  switching to it and logging out.
- **Changing accounts.** The official client's Change account opens its
  account chooser in a dialog, and adding an account restarts it to the
  sign-in screen. ossteam's account menu lists the accounts itself
  (§4.6), and Add account opens the sign-in form.
- **The switch's other place.** The official client also shows "Ask
  which account to use" in its interface settings. ossteam has no
  interface section, so the switch is under Account (§4.5), or under
  Daemon without an account.

### 4.2 Library

The apps of `ListApps`, top-level only; DLC appear on their parent's App
page. The page is a sidebar and a main pane:

- **The sidebar**: *All apps* (it closes the App page and shows the
  grid), the filters as two toggles, *Installed* and *Updates*, the
  search, the loading state, and the **list** under a heading with the
  number shown and the number of apps: one row per app with its name,
  in full colour when installed and grey when not, and a pill for what
  it is doing: *Running*, the running job's percentage or another
  job's state, or *Update*.
- **The main pane**: the **grid** of capsules, under a heading naming
  the filter, with the number of apps and of installed apps; or the App
  page of the app chosen. Each capsule is its art alone, with the same
  pill as the list over its top left corner; until the art arrives, and
  without art, the app's name stands in for it. The capsule chosen has
  a ring, and its name shows as a tooltip.

The list and the grid share one selection. In the list, the arrows,
Home, End, Page Up and Page Down move it, and the App page of the
selected app opens beside the list once they have rested 150 ms, the
list keeping the focus; a click opens it the same way. Enter opens it at
once and moves the focus into it. In the grid, the arrows move the
selection and Enter or a click opens the App page with the focus.

- **Search** sends `ListApps{filter}`, 150 ms after the last key press,
  so that the GUI matches the CLI's `library <filter>` exactly (LEAF-3).
  Enter sends it at once and moves focus to the apps; when the reply
  arrives, the first app is selected unless the selected one is among
  them, so a second Enter opens it.
- **Filters:** *Installed* (`installed_only`) and *Updates*
  (`AppSummary.update_available`, §5; filtered in the view, because
  `ListApps` has no such parameter).
- **Grid** and **list**, both virtualised (only the visible rows are
  built): the grid as rows of capsules, the list as one row per app.
  (`AppSummary` has no size; the App page shows it.)
- **Artwork.** A grid cell asks for `GetAsset{CAPSULE}`, with `high_dpi`
  when the window's scale factor is above 1, only while the row is
  visible, at most eight requests at once, the most recently asked for
  first, and once per app and kind for the window's lifetime, except
  that an image asked for without `high_dpi` is asked for once more
  with it when the scale factor rises above 1 (the window moved to a
  denser display); the smaller image shows until the larger one
  arrives, and stays if that request fails. Until the
  image arrives, and when `GetAsset` fails or the file does not decode,
  the cell shows the app's name on a plain background.
- **Capsule images** are decoded on a background thread and scaled to
  fill the cell in device pixels, cropping what overflows. The 256 most
  recently drawn are kept and the others are dropped from memory and
  from the renderer (the GPU's atlas, with Vulkan); `ossteam-ui` keeps no image the GUI has not
  asked it to keep. (An image cache that keeps every image at full size
  until the app exits holds 11.7 GB after a scroll through 10,000
  capsules.)
- While `ListApps.complete` is false the page says that the library is
  still loading. `packages_without_info` is shown as a count, with the
  ids in its tooltip.

Choosing an app opens its App page.

### 4.3 App

From `GetApp` and `GetLaunchOptions`, plus the app's jobs and running
game from the store:

- **Header:** `GetAsset{HERO}` across the main pane with `LOGO` over its
  bottom left corner, the hero's lower part fading into the bar under it;
  `HEADER` beside the name when the app has no hero; the name alone when
  neither exists. A small *All apps* button over its top left corner
  closes the page. These are asked for
  and decoded as capsules are (§4.2), at the size they are drawn in device pixels: the
  hero to fill the window's width, rounded up to 64 pixels, and 320
  points high; the logo to fit in 320 × 140 points without being
  enlarged; the header to fill 460 × 215 points. The eight most
  recently drawn are kept, for every App page together.
- **State and main action**, in the bar under the header: the main
  action as a large button, a word on the state beside it, the size,
  branch and build of an install in small capitals over their values,
  and at the right Verify and Uninstall… (*Manage*). A chooser, the
  uninstall confirmation and an error appear in a card under the bar.
  The rest of the page is two columns, the narrow one going under the
  wide one in a narrow window: *Launch* (the arguments), *DLC*,
  *Compatibility* and *Last run* in the wide one, *Details* in the
  narrow one, each a card.

  | State | Action |
  |---|---|
  | Not installed | Install, with a folder chooser (`ListLibraryFolders`, free space shown) and a branch chooser (`branches` that need no password; `public` first) |
  | A job is unfinished | The job's progress and Pause/Resume/Cancel, as on the Downloads page |
  | Installed, update available | Update, and "Play anyway" (`Launch{allow_stale}`) |
  | Installed | Play |
  | Running | Stop (`StopGame`) |

- **Launch options.** When more than one option qualifies, Play opens a
  chooser of them, with their descriptions; when none does, Play
  launches and shows `Launch`'s error, which says why. While the launch
  is under way, the text of its last `LaunchStep` (`launch.md` §8) shows
  beside Play, such as "Running install scripts: Writing 2 registry
  values". An
  "Arguments" field adds `extra_args`, split like a shell would split
  them, without expansion.
- **Details:** install path, folder, branch, build, size and depots.
- **DLC:** the account's DLC of the app with their install state. An
  optional DLC (`Depot.optional_dlc`, `content.md` §6 rule 5) has a
  switch showing whether `content.optional_dlc.<app id>` names it;
  toggling it sets that setting with the DLC added or removed (reset
  when none is left), and the daemon then marks or updates the app
  (`content.md` §10). A refusal is shown under the list.
- **Compatibility (Linux):** the tool from `GetApp.compat`, where it comes
  from, and its chain with each tool's install state. A chooser of
  `compat.choices` and "Default" sets `compat.tool.<app id>` with
  `SetSetting`, or resets it.
- **Manage:** Verify; Uninstall, which asks for confirmation. On Linux,
  for an app with a compatibility tool, the confirmation says that its
  Proton prefix, with any saves kept there, is deleted too
  (`compat-tools.md` §6.1).
- **Last run:** how the game last ended, if the GUI saw its `GameExited`
  (exit code or signal, and how long it ran, as `ossteam events` says),
  and the app's last `ShimReport` (§5): interfaces used, versions not
  provided, and unimplemented calls with their counts. A report whose
  pid is not that of the run that ended, which sent none, is said to be
  from an earlier run. Nothing is shown for an app with neither.

Escape, *All apps* in the sidebar or the header's *All apps* button
returns to the grid with its scroll position and search kept, and the
focus goes to the sidebar's list.

### 4.4 Downloads

The jobs of `ListJobs`. The page starts with a dark band (§1.1); the
running job, if there is one, is shown in it, larger: the app's header
image when there is one, its name, a wide progress bar and its
percentage, and at the right its rate and time left; with none
running, the band says so, and *Update all* is at its right. The other
unfinished jobs are listed under *Up next*, and finished ones under
*Completed*, each heading with its count. Each line has the app's name
and pills for the job's kind and state. Otherwise:

- **Queue:** unfinished jobs (`QUEUED`, `RUNNING`, `PAUSED`, `FAILED`) in
  the order the daemon runs them: priority, highest first, then creation
  time. Each shows the app's name, kind, phase, a progress bar of
  `bytes_done / bytes_total` (`downloaded / download_total` while
  `DOWNLOADING`), the rate, and the error of a failed job. Pause, Resume
  and Cancel call their methods.
- **Reordering.** Up, Down and Top (Move up, Move down and Move to
  top). The GUI computes
  the queue order it wants and the fewest `SetJobPriority` calls that
  produce it: from the bottom up, a job keeps its priority if it already
  sorts before the job after it, and is otherwise raised just enough
  (to that job's priority if it was created earlier, else one above).
  Jobs only rise, so what is below stays in order.
- **Rate** is view state: the change of `downloaded` (file bytes while
  not downloading) over the `JobProgress` events of the last 3 s. The
  time left is derived from it and shown only after 3 s of samples.
- **History:** `DONE`, `CANCELLED` jobs, newest first. The daemon keeps them
  until it restarts (ipc.md §5.6), and so does the page.
- **Update all** calls `Update{all}`.

### 4.5 Settings

A list of sections down the left, each with its icon; the one chosen is
shown beside it, under its name and a line on what it is for. A section
that does not apply (Discovery without `game_isolation`, Account without
an account, Compatibility off Linux) is not listed. Sections:

- **Library folders:** `ListLibraryFolders` with free space and app count;
  Add (a system folder picker, then `AddLibraryFolder`) and Remove.
- **Downloads:** `content.bandwidth_limit`, `content.concurrent_jobs`,
  `content.download_threads`, `content.auto_update`, `content.language`.
- **Compatibility (Linux):** `compat.default_tool`, and the
  `compat.tool.<app id>` overrides, each with its app's name and a reset.
- **Discovery (Linux):** whether launched games get a private `~/.steam`,
  and when not, the reason and what it means for launches, as the notice
  above says it; whether the daemon holds the official client's entries;
  and the `discovery.take_over_official` switch with its risks written
  under it. Turning it on asks for confirmation with the risks' text.
- **Account:** persona state (`SetPersonaState`),
  `session.ask_account_at_start`, and Log out (`Logout`, confirmed).
  Without an account the section is not listed, and the setting is
  under Daemon instead, as well as under the account tiles (§4.1).
- **Daemon:** version, pid, uptime and protocol; every setting not shown
  above; and Stop ossteamd (`Shutdown`; when it fails with `CONFLICT`
  because games run, the GUI offers to stop them too with `force`).

Every setting is a row: its name and description, a pill for where its
value comes from (default, file or override) and, for an override, a
reset, with its control at the right. Booleans are switches; integers
and strings are text fields that send `SetSetting` on Enter or when focus
leaves, and show the daemon's `INVALID_ARGUMENT` message on failure.
While a change is on its way, its control shows the value the user
chose, and the next change starts from it: a switch pressed twice turns
back. One `SetSetting` per setting is in flight at a time; a change made
meanwhile waits for the answer and is sent then, unless it is what the
daemon already has, so the daemon ends at the value the user saw last.
A failed change shows the daemon's value again, with the message.

### 4.6 Account menu

The active account's picture, persona name and state; the other
remembered accounts (`SwitchAccount`); Add account (the Login page's
sign-in form, whose QR login starts at once and so logs the active
account off, ipc.md §5.2, as the official client goes back to its
sign-in screen for Add account); Log out.

### 4.7 Status bar

The bar along the bottom of the window (§1.1). At the left the
connection state with a coloured dot, the active account and
whether it is logged on, a summary of unfinished jobs (the running job's
app, a small progress bar, its percentage and rate, and how many more are
queued, all of which opens the Downloads page; with none running, how
many are queued, paused and failed) in the middle, with a download
icon; and at the right the running games, each with Stop.

## 5. IPC additions

The pages need two fields the protocol did not have (ipc.md §9 allows
adding fields within major version 1):

- `AppSummary.update_available` (field 8): the installed app's branch has
  manifests other than the installed ones, as in
  `InstalledApp.update_available`. False when not installed. It feeds the
  Updates filter, and lets the CLI's `library` mark such apps.
- `GetAppResponse.last_shim_report` (field 11): the last `ShimReport` the
  daemon sent for the app, from any process. The daemon keeps one per app
  and account in its state database, so a report survives restarts of
  the daemon and of the GUI. `info` prints it as well, so the CLI keeps
  parity (LEAF-3).

## 6. Keyboard and accessibility (GUI-4)

Every action is reachable from the keyboard. Tab and Shift-Tab move
focus through the page in reading order; Enter and Space activate the
focused control; Escape closes a menu, a chooser or the App page. While
focus moves by keyboard, the focused control has a visible focus ring;
a text field shows it whenever it has focus. A page that scrolls scrolls
by the least that shows the control Tab or Shift-Tab focused, and an
error when it appears, while focus is on that page: the control whose
action failed keeps focus, and its error can be below the window's edge.
The control stays in view as the page changes around it, as when a
tool's chain appears above the tool chosen, until focus leaves it or the
page is scrolled some other way. Tab out of the account menu closes it,
and so does Escape; either way focus goes to the account button. A
chooser that closes gives focus back to the control that opened it. A
setting's Reset, which goes once the setting is reset, gives focus to the
setting's own control; a tool override's whole row goes, and focus goes
to `compat.default_tool`.

| Keys (Linux, Windows) | macOS | Action |
|---|---|---|
| Ctrl-1, Ctrl-2, Ctrl-3 | Cmd-1, Cmd-2, Cmd-3 | Library, Downloads, Settings |
| Ctrl-F | Cmd-F | Focus the library search |
| Arrows, Home, End, Page Up, Page Down | same | Move the library selection; in the sidebar's list, the App page follows it after 150 ms |
| Page Up, Page Down, Home, End | same | Scroll the App, Downloads, Settings or Login page (Home and End in a text field move its cursor) |
| Enter | Return | Open the selected app, with the focus |
| Ctrl-Enter | Cmd-Return | Play or install the selected or open app |
| Ctrl-Q | Cmd-Q | Quit (the daemon keeps running) |

Colours follow the system's light or dark appearance from the first
frame and change when it does. On Linux the GUI asks the desktop
portal as it starts, before the window opens, and follows its change
signal; elsewhere it takes the appearance winit reports. Sizes are in logical pixels, and images are requested at double
size when the scale factor is above 1.

## 7. Testing

- View logic that needs no window (ordering and reprioritising the queue,
  rates, the store's event handling, argument splitting, QR matrices) is
  in plain functions with unit tests.
- Store tests drive the event handling with recorded events.
- An integration test runs the GUI's connection and store against a real
  daemon with the fake CM (FAITH-4), without a window: the store is
  driven directly with the messages the threads of §2.1 send. It is a daemon test (`testing/gui.rs`), since the fake CM and
  the in-process daemon exist only in the daemon's tests; the GUI crate is
  a library for it, with a binary that only calls `run`. The test calls
  the daemon through the model as the pages do, and after each step the
  store must hold what a leaf client reads from the same daemon (LEAF-3).
- The §20 budgets are measured with `OSSTEAM_GUI_STARTUP_TIMING` (first
  frame) and with a library of 10,000 apps from the fake CM (scrolling),
  on the reference hardware. The library is served by the ignored daemon
  test `gui_bench_library_of_10k_apps`, which puts a capsule for every app
  in the daemon's image cache and prints how to point the GUI at it. With
  `OSSTEAM_GUI_BENCH=library-scroll` the Library page scrolls the grid,
  then the list, from top to bottom by one row per frame, prints each
  run's frame work (from the start of the frame to the end of the page's
  paint) and frame intervals, and quits. A frame interval over one and a
  half display refresh intervals counts as a missed frame. The budget is
  met when no frame's work is over 16 ms and no frame is missed.
- The M1a to M1d checklists are run through the GUI (`docs/acceptance/m1e.md`).
