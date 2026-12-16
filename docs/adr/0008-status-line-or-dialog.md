# 0008: Status line for feedback, overlay for everything that needs input

**Status:** accepted, 2026-12-16

**Context.** An app sometimes has to stop an action because something is missing, for example opening a page that needs a VPN while it is disconnected. A hint in the status line ("VPN is off (press v to connect)") is easy to miss, and the user has to remember the key, wait, and start the action again. A dialog for every message is no better: it costs a key press for things that need no answer.

**Decision.** Every app has a status line and uses it for feedback: the task being executed, its progress, how it ended. Everything that needs interaction or input from the user opens an overlay.

- **Status line**: the footer row. A message takes the place of the hints on the left; `? help  q quit` stays on the right. It shows progress and the current task ("Checking VPN…", "Connecting…"), results ("Connected.", "Cancelled."), and final errors the user can't act on right now. It never blocks, never asks and never costs a key press. A running task keeps its message until it ends (with a spinner, and a count or percentage if there is one); a result goes away like a toast, after 3 or 6 seconds. A toast is for a small result that needs no task ("Copied").
- **Overlay**: any question, confirmation, choice or text to enter (a name, a number, a place to go to), however small.
- **Dialog for a stopped action**: the app waits for the user to choose how to go on. It gives the reason and the current state. Its primary key fixes the cause **and then resumes the stopped action by itself**; `Esc` / `n` cancels, and the status line says "Cancelled."
- No "(press v to connect)" hints in the status line.
- If the fix fails, the app drops the stopped action and reports the error in the status line. It does not ask again.
- While the fix runs, background events (a poll, a reconnect) neither dismiss the dialog nor open it again.
- The search bar (`/`) keeps its place in the footer row: it filters the view while the user types, and an overlay would cover what it filters.

**Options considered.**

- *Everything in the status line.* Never in the way, but a stopped action looks like nothing happened.
- *Everything in dialogs.* Can't be missed, but trains the user to close them unread.
- *Fix the cause without asking.* Fewest keys, but connecting a VPN or starting a service is a change the user should agree to.

**Consequences.**

- The app has to remember the stopped action while the dialog is open and the fix runs, and drop it on cancel or failure.
- This is about a need that comes up while the app runs. What can be checked at start belongs in the prerequisites check ([ADR 0007](0007-prerequisites-check.md)).
