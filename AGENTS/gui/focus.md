---
name: focus
description: How keyboard focus works in the GUI - named focus handles, shared ids, the page focus, reveal and page scrolling
metadata:
  type: reference
---

The keyboard-only row first passed on Linux before the port (887ef16);
the `ossteam-ui` port keeps the same behaviour with the toolkit's own
machinery.

- Every control's focus handle is named after its id
  (`FocusHandle::named`), so a control that replaces another with the
  same id keeps the focus: Pause/Resume, Play/Play anyway/Stop.
- A confirm row's Cancel takes the focus handle of the button that
  opened it (Log out…, Stop ossteamd), so a second Enter cancels rather
  than confirms.
- A control that goes away leaves focus on its page (`Gui::focus_lost`);
  Tab from a focused element that is not a tab stop goes on to the next
  stop after it, Shift-Tab to the one before.
- A running sign-in's Cancel takes the focus handle of the button that
  started it (Sign in, Show QR code), and a sign-in that ends without an
  account puts the cursor in the password field (`pages/login.rs`,
  `before_view`).
- Choosers return focus to what opened them, with the ring if the
  keyboard opened them (`pages/app.rs`, `close_chooser`).
- The toolkit keeps the keyboard-focused control in view, and an
  element marked `reveal_when_shown` (errors, choosers) is scrolled
  into view when it appears near focus.
- The Library page's sidebar list keeps the focus while the App page
  beside it follows its selection (`library::move_selection`, after
  150 ms); Enter moves the focus into the App page, and Escape there
  brings it back to the list (`Gui::back_to_library`). `Gui::open_app`
  takes whether the page should take the focus.
- `widgets::scrolling_page` handles PgUp/PgDn/Home/End through the
  `ScrollingPage` key context. An element has one key context, so a
  page with its own (the App page's Escape) wraps the scrolling page.
