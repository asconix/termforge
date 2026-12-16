# 0007: A prerequisites check at start

**Status:** accepted, 2026-12-15

**Context.** Apps depend on things outside themselves: programs on `PATH`, configuration, access. When one is missing the app fails later, somewhere in the middle of an action, with whatever error the tool gives. The user then has to work out what is missing and how to get it.

**Decision.**

- Every app with outside prerequisites lists them in one function and checks them before its first screen. `termforge::preflight` has the `Check` and the overlay.
- The overlay opens by itself only when something **required** is missing. Missing optional ones give a toast. It can always be closed: the app then works as far as it can.
- Points are numbered through all groups and grouped by topic. Each missing one says concretely what it is for and what to do. If a shell command fixes it, the command is shown with `▶ run` and `⧉ copy`; if none does, there is no button.
- The buttons work with the keys (`Enter`, `y`) and the mouse. The mouse is captured only while the overlay is open, since a captured mouse can't select text.
- **Run** leaves the interface and runs the command in the user's terminal, shows it first, waits for `Enter`, comes back and checks again. `Ctrl-c` ends the command, not the app.
- **Copy** uses the platform's clipboard tool, else asks the terminal (OSC 52). Over SSH it always asks the terminal: the local clipboard is the one that counts.
- `!` is a standard key: it opens the check in every app that has one.

**Options considered.**

- *Run the command inside the overlay and show its output there.* Looks smoother, but package managers ask questions and `sudo` asks for a password; that needs a real terminal.
- *Ask for confirmation before running.* The command is in plain sight next to the button and nothing is selected by accident: a second question adds nothing.
- *Run all fixes with one key.* Fast, but hides what is installed. One at a time keeps the user in charge.
- *Open for optional ones too.* Then the overlay greets a user who has decided against one at every start.
- *A part of the help overlay (`?`).* Help is for keys and is closed by habit. Same look, own key.

**Consequences.**

- `!` is no longer free for apps. `Action` has a new variant: apps that match on it without `_` need an arm.
- A fix command runs exactly as written, so it must be safe to run twice and must come from the app's source, never from data it read.
- Checks run at every start, so they must be quick: look for a file or a program, don't call the network.
- `⧉` is the one glyph not in JetBrains Mono; the terminal takes it from a system font, and the word "copy" always follows it.
