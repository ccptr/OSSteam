---
name: gui-keyboard-driving
description: Driving the GUI by keyboard with wtype - a fresh window has no focus; the tab order; don't export the bench's XDG_RUNTIME_DIR; the light palette without the portal
metadata:
  type: reference
---

Driving the GUI by keyboard (e.g. `wtype -s 50`, every call: each
loses its first key otherwise): a fresh window has no focus.
Tab order from there: account menu, Library, Downloads, Settings,
then the page. On the Library page: All apps, Installed, Updates,
search, the list, then the grid or the App page; on Settings: the
sections down the left, then the section shown. `Ctrl-1` puts focus on
the list, where Down opens the next app's page after 150 ms.
`PgUp`/`PgDn`/`Home`/`End` scroll pages. With saved accounts the
Login page opens on the account tiles with the first focused: Left and
Right move along them, Enter signs in or, on the plus tile, opens the
form (2026-11-08); Tab from the plus reaches the "Ask which account"
switch, Space toggles it. The form starts a QR login at once, and the
gui_states bench approves a QR code as carol after about 10 s, so
anything typed into the form races that (2026-11-25). Don't export
the bench's `XDG_RUNTIME_DIR` in the shell that runs `wtype`. How focus
works inside the GUI: [focus](../gui/focus.md).

A GUI started on a headless sway still reads the desktop's appearance
through the session bus's portal. To see the light palette, start it
with `DBUS_SESSION_BUS_ADDRESS=unix:path=/nonexistent` (no portal:
light).
