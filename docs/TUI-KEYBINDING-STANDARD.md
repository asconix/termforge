# TUI Interaction and Keybinding Standard

Version: 1.0 · Proposed application-independent convention

## 1. Instructions for Claude Code

Treat this document as the interaction specification for the current TUI project. Inspect the existing architecture, event loop, widgets, dialogs, dependencies and keybindings before implementing changes. Reuse existing abstractions where practical. Preserve business logic and unrelated functionality. Identify conflicts and terminal limitations; do not silently remove existing functionality. Adapt the examples to the project rather than copying them literally.

The goal is a consistent, discoverable, keyboard-first interaction model across Rust/Ratatui applications.

## 2. Semantic action model

Bind physical keys to semantic actions, not directly to business logic. Resolve actions against the active screen, focused widget and modal context.

| Semantic action | Preferred key | Meaning |
|---|---|---|
| Primary | Enter | Execute the normal action on the selected item |
| PrimaryExtended | Shift+Enter | Execute the primary action and an explicitly labeled follow-up |
| Submit | Ctrl+Enter | Apply or submit a form |
| Cancel | Esc | Dismiss, cancel or navigate back without committing |
| Toggle | Space | Toggle a selection or checkbox |
| FocusNext | Tab | Move focus forward |
| FocusPrevious | Shift+Tab | Move focus backward |
| Navigate | Arrow keys | Navigate items or controls |
| Save | Ctrl+S | Save changes |
| Refresh | Ctrl+R | Reload data |
| Create | Ctrl+N | Create an item |
| Edit | Ctrl+E | Edit an item |
| Delete | Ctrl+D | Request deletion |
| Search | Ctrl+F | Search or filter |
| Help | ? | Show contextual keyboard help |
| Quit | Ctrl+Q | Request application exit |

These are defaults, not claims of a universal terminal standard. Allow context-specific overrides and configurable bindings. Never assign the same effective key to conflicting actions in the same context.

## 3. Primary and extended actions

Enter performs the normal, predictable action. Shift+Enter performs a related compound action only when explicitly offered. Ctrl+Enter submits or applies a form. Do not invent an extended action where none is useful.

| Context | Enter | Shift+Enter |
|---|---|---|
| VPN profile | Connect | Connect & Open |
| SSH host | Connect | Connect & Open Workspace |
| File browser | Open | Open in External Application |
| Editor | Widget-specific behavior | Save & Close, only in an appropriate command context |

In multiline text fields, Enter inserts a newline. Text editing takes precedence over global shortcuts where appropriate.

### VPN reference behavior

- Connect establishes the selected VPN connection.
- Connect & Open establishes the VPN connection, waits for confirmed readiness, then opens the associated destination.
- Never open the destination if connection fails or is cancelled.
- Prevent duplicate activation while an operation is pending.
- If opening fails after connecting, report the partial success and offer a retry; do not silently disconnect.
- Disable unavailable actions and explain why when useful.

## 4. Confirmation dialogs

Use explicit action labels rather than generic Yes/No whenever possible. Esc cancels. Tab and Shift+Tab navigate buttons; Enter activates the focused button. The preferred default button must be visibly focused. Extended shortcuts may invoke explicitly labeled actions when supported.

Example:

```text
┌─ Connect to VPN ───────────────────────────────────┐
│ Germany – Frankfurt                                │
│                                                    │
│ Connect to this VPN profile?                       │
│                                                    │
│ [ Cancel ]  [ Connect ]  [ Connect & Open ]         │
│                                                    │
│ Esc Cancel  Enter Activate  Shift+Enter Connect & Open │
└────────────────────────────────────────────────────┘
```

For destructive or irreversible operations, default to Cancel or another safe choice. Do not let a global shortcut bypass a required confirmation. Do not treat Esc as undo for an operation that has already completed.

## 5. Terminal compatibility

Legacy terminals may encode Enter, Shift+Enter and Ctrl+Enter identically. Never rely on modified Enter being distinguishable everywhere.

- With Crossterm, inspect the supported keyboard enhancement APIs in the project's installed version. Where supported, negotiate the Kitty keyboard protocol using DISAMBIGUATE_ESCAPE_CODES and REPORT_ALL_KEYS_AS_ESCAPE_CODES as appropriate.
- Restore pushed keyboard enhancement flags and terminal state on shutdown and error paths.
- Account for SSH, tmux, terminal multiplexers and unsupported terminals.
- Provide distinct legacy alternatives: Alt+O for the VPN compound action and Ctrl+S for form submission where those bindings are available. For other compound actions, select an appropriate non-conflicting fallback.
- Always make every action reachable through focus navigation and Enter, even without modified-key support.
- Display the effective supported bindings, not unavailable preferred bindings.
- Account for terminal interception of Ctrl+S/Ctrl+Q (software flow control), Ctrl+C, and other reserved combinations. Provide alternatives where needed.
- Handle key press/repeat/release deliberately; avoid triggering irreversible or asynchronous commands repeatedly.

## 6. Visual presentation

Render shortcuts consistently as a key label followed by a concise action label. Use a shared renderer and theme tokens, not per-screen hardcoded colors.

```text
Enter Connect   Shift+Enter Connect & Open   Esc Back   ? Help
```

Use readable ASCII notation by default: Enter, Esc, Ctrl+S, Shift+Enter, Alt+O, Tab, Shift+Tab. Optional Unicode notation (↵, ⇧, ↑, ↓) must be consistent and configurable. Do not rely on color alone to convey focus, selection, disabled state or severity.

Footer: show only relevant actions, prioritize primary and cancel actions, adapt to narrow widths, and make the complete list available via help. Do not truncate key labels into ambiguous combinations.

## 7. Rust architecture

Illustrative types; adapt to the existing project:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Primary, PrimaryExtended, Submit, Cancel, Toggle,
    FocusNext, FocusPrevious, NavigateUp, NavigateDown,
    NavigateLeft, NavigateRight, Save, Refresh, Create,
    Edit, Delete, Search, Help, Quit,
}
```

Create or reuse a central keybinding registry containing action identifiers, preferred bindings, fallback bindings, context, display label, enabled state and optional confirmation policy. Keep domain-specific actions separate where needed. Resolve key events into actions, then dispatch through the application state/update layer. Generate help, footer hints and dialog shortcut labels from the same registry.

Suggested event precedence:

1. Active modal (blocks underlying screen actions).
2. Focused widget and text editing.
3. Active screen bindings.
4. Global bindings explicitly permitted in that context.

Represent asynchronous operations in application state. Keep rendering free of business side effects. Ensure disabled actions cannot execute through alternate input paths.

For a multi-application ecosystem, keep the generic action model, registry, formatter, help overlay and reusable dialog/footer components in a shared crate. Keep VPN, SSH and other business logic in their respective applications. Do not introduce a new crate solely for this migration if the current project can use a local module first.

## 8. Configuration and discoverability

Support user overrides through the existing configuration system where practical. Validate conflicting bindings within overlapping contexts and report actionable errors. Preserve a way to reach help, cancel and quit. Generate contextual help from effective bindings and distinguish global from screen-local commands.

## 9. Acceptance criteria

- [ ] Enter has a predictable contextual primary action.
- [ ] Extended actions are explicitly labeled and reachable without modified Enter.
- [ ] Esc cancels or goes back without committing pending changes.
- [ ] Modal dialogs prevent accidental underlying actions.
- [ ] Text inputs retain normal editing behavior.
- [ ] Footer and help reflect actual active bindings.
- [ ] Legacy terminal fallback and enhanced keyboard handling are tested.
- [ ] Destructive actions require appropriate confirmation.
- [ ] Pending operations cannot be accidentally dispatched twice.
- [ ] Compound actions handle failure and partial success correctly.
- [ ] Keybinding conflicts are detected.
- [ ] Terminal state is restored on exit.
- [ ] Existing functionality and unrelated behavior are preserved.

Add unit tests for binding resolution, context precedence, conflict detection, fallback selection and action dispatch. Add integration or manual tests for dialogs, text input, narrow terminals and asynchronous operations. Run the project's formatting, linting and test commands.

## 10. Implementation workflow

1. Audit current bindings and identify affected files and widgets.
2. Propose the smallest coherent migration and list any conflicting shortcuts.
3. Implement the semantic action registry and context-aware dispatch.
4. Migrate dialogs, footers and help to the shared registry.
5. Implement terminal capability handling and fallback bindings.
6. Add tests and run existing checks.
7. Report changed files, effective shortcuts, compatibility limitations, unresolved conflicts and test results.

Do not claim terminal compatibility that has not been verified. Where the existing architecture requires a deviation from this standard, document the reason and preserve equivalent discoverability and safety.
