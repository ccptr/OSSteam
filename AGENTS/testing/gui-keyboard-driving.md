---
name: gui-keyboard-driving
description: Driving the GUI by keyboard with wtype - a fresh window has no focus; the tab order; don't export the bench's XDG_RUNTIME_DIR; the light palette without the portal
metadata:
  type: reference
---

Driving the GUI by keyboard (e.g. `wtype -s 50`, every call: each
loses its first key otherwise): a fresh window has no focus.
Tab order from there: Library, Downloads, Settings, account menu,
then the page. On the Library page: search, Installed, Updates, All
apps, the list, then the grid or the App page; on Settings: the
sections down the left, then the section shown. `Ctrl-1` puts focus on
the list, where Down opens the next app's page after 150 ms.
`PgUp`/`PgDn`/`Home`/`End` scroll pages. Don't export
the bench's `XDG_RUNTIME_DIR` in the shell that runs `wtype`. How focus
works inside the GUI: [focus](../gui/focus.md).

A GUI started on a headless sway still reads the desktop's appearance
through the session bus's portal. To see the light palette, start it
with `DBUS_SESSION_BUS_ADDRESS=unix:path=/nonexistent` (no portal:
light).
