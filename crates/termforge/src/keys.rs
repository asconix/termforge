//! The standard key map shared by every termforge app.
//!
//! Dispatch order in an app (see `docs/keys.md`):
//! 1. [`is_force_quit`] (Ctrl-C): always quits, whatever is open.
//! 2. The topmost overlay (dialog, help, search input) gets the key and swallows it.
//! 3. The app's own keys for the focused view.
//! 4. [`action`]: the standard keys below.
//!
//! Apps must not rebind the standard keys to something else. They may leave one
//! unused (a view with nothing to search ignores `/`).

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// A standard action. Every app understands the same keys for these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `q`: quit the app (asks first if there is unsaved work).
    Quit,
    /// `?`: toggle the help overlay.
    Help,
    /// `Esc`: close the overlay, cancel, clear the search, or go back one level. Never quits.
    Back,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    HalfPageUp,
    HalfPageDown,
    Top,
    Bottom,
    /// `Tab`: focus the next panel.
    FocusNext,
    /// `Shift-Tab`: focus the previous panel.
    FocusPrev,
    /// `Enter`: open, drill in, confirm.
    Confirm,
    /// `Space`: toggle the focused item (select, expand) or pause/resume a live view.
    Toggle,
    /// `/`: start a search or filter.
    Search,
    /// `n`: next match.
    NextMatch,
    /// `N`: previous match.
    PrevMatch,
    /// `r`: refresh or reload data.
    Refresh,
    /// `y`: copy (yank) the focused item to the clipboard.
    Yank,
    /// `+`: increase the focused value or zoom in.
    Increase,
    /// `-`: decrease or zoom out.
    Decrease,
    /// `=`: reset the focused value or zoom.
    Reset,
    /// `1`..`9`: jump to view n (0-based here).
    View(u8),
    /// `[`: previous view.
    PrevView,
    /// `]`: next view.
    NextView,
    /// `T`: cycle the Kvile variant.
    CycleTheme,
    /// `!`: the prerequisites check.
    Prerequisites,
}

/// Ctrl-C. Check this before anything else.
pub fn is_force_quit(key: &KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c' | 'C'))
}

/// Only presses count. Windows also sends releases; acting on them doubles every key.
pub fn is_press(key: &KeyEvent) -> bool {
    key.kind == KeyEventKind::Press || key.kind == KeyEventKind::Repeat
}

/// Splits Alt-<key> into Esc then <key>. Terminals send Alt-x as `ESC x`, so a
/// quick `Esc` `q` (or one over a slow link) arrives as Alt-q. termforge binds no
/// Alt keys, so read it as the two keys the user most likely pressed.
/// Run every key event through this before dispatching.
pub fn expand(key: KeyEvent) -> impl Iterator<Item = KeyEvent> {
    let alt = key.modifiers.contains(KeyModifiers::ALT) && matches!(key.code, KeyCode::Char(_));
    let esc = alt.then(|| KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    let key = if alt {
        KeyEvent::new(key.code, key.modifiers - KeyModifiers::ALT)
    } else {
        key
    };
    esc.into_iter().chain(std::iter::once(key))
}

/// Maps a key to a standard action.
pub fn action(key: &KeyEvent) -> Option<Action> {
    use Action::*;
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    if ctrl {
        return match key.code {
            KeyCode::Char('d') => Some(HalfPageDown),
            KeyCode::Char('u') => Some(HalfPageUp),
            KeyCode::Char('f') => Some(PageDown),
            KeyCode::Char('b') => Some(PageUp),
            _ => None,
        };
    }
    Some(match key.code {
        KeyCode::Char('q') => Quit,
        KeyCode::Char('?') | KeyCode::F(1) => Help,
        KeyCode::Esc => Back,
        KeyCode::Up | KeyCode::Char('k') => Up,
        KeyCode::Down | KeyCode::Char('j') => Down,
        KeyCode::Left | KeyCode::Char('h') => Left,
        KeyCode::Right | KeyCode::Char('l') => Right,
        KeyCode::PageUp => PageUp,
        KeyCode::PageDown => PageDown,
        KeyCode::Home | KeyCode::Char('g') => Top,
        KeyCode::End | KeyCode::Char('G') => Bottom,
        KeyCode::Tab => FocusNext,
        KeyCode::BackTab => FocusPrev,
        KeyCode::Enter => Confirm,
        KeyCode::Char(' ') => Toggle,
        KeyCode::Char('/') => Search,
        KeyCode::Char('n') => NextMatch,
        KeyCode::Char('N') => PrevMatch,
        KeyCode::Char('r') => Refresh,
        KeyCode::Char('y') => Yank,
        KeyCode::Char('+') => Increase,
        KeyCode::Char('-') | KeyCode::Char('_') => Decrease,
        KeyCode::Char('=') => Reset,
        KeyCode::Char(c @ '1'..='9') => View(c as u8 - b'1'),
        KeyCode::Char('[') => PrevView,
        KeyCode::Char(']') => NextView,
        KeyCode::Char('T') => CycleTheme,
        KeyCode::Char('!') => Prerequisites,
        _ => return None,
    })
}

/// Keys apps must not use for their own actions.
pub const RESERVED: &[&str] = &[
    "q",
    "?",
    "F1",
    "Esc",
    "↑↓←→",
    "h j k l",
    "g G",
    "Home End",
    "PgUp PgDn",
    "Ctrl-u Ctrl-d Ctrl-f Ctrl-b",
    "Tab Shift-Tab",
    "Enter",
    "Space",
    "/",
    "n N",
    "r",
    "y",
    "+ - =",
    "1-9",
    "[ ]",
    "T",
    "!",
    "Ctrl-c",
];

/// Keys no app should bind at all: the terminal or shell owns them.
pub const AVOID: &[(&str, &str)] = &[
    ("Ctrl-s / Ctrl-q", "XON/XOFF flow control in many terminals"),
    ("Ctrl-z", "suspends the process"),
    ("Ctrl-\\", "sends SIGQUIT"),
    (
        "Ctrl-h / Ctrl-i / Ctrl-m / Ctrl-[",
        "indistinguishable from Backspace, Tab, Enter, Esc",
    ),
    ("Alt-<key>", "unreliable on macOS (Option types characters)"),
    ("Ctrl-Shift-<key>", "most terminals can't tell it from Ctrl-<key>"),
];

/// One line in the help overlay or a hint in the footer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub keys: &'static str,
    pub desc: &'static str,
}

impl Binding {
    pub const fn new(keys: &'static str, desc: &'static str) -> Self {
        Binding { keys, desc }
    }
}

/// A titled group of bindings in the help overlay.
#[derive(Debug, Clone, Copy)]
pub struct Section {
    pub title: &'static str,
    pub bindings: &'static [Binding],
}

/// The standard help sections, listed after the app's own sections.
pub const STANDARD_HELP: &[Section] = &[
    Section {
        title: "Move",
        bindings: &[
            Binding::new("↑↓ j k", "up, down"),
            Binding::new("←→ h l", "left, right"),
            Binding::new("g G", "top, bottom"),
            Binding::new("Ctrl-u Ctrl-d", "half page up, down"),
            Binding::new("PgUp PgDn", "page up, down"),
            Binding::new("Tab S-Tab", "next, previous panel"),
            Binding::new("1-9 [ ]", "view n, previous, next"),
        ],
    },
    Section {
        title: "Act",
        bindings: &[
            Binding::new("Enter", "open, confirm"),
            Binding::new("Space", "toggle, pause"),
            Binding::new("/", "search"),
            Binding::new("n N", "next, previous match"),
            Binding::new("r", "refresh"),
            Binding::new("y", "copy"),
            Binding::new("+ - =", "more, less, reset"),
        ],
    },
    Section {
        title: "App",
        bindings: &[
            Binding::new("?", "help"),
            Binding::new("Esc", "back, close, cancel"),
            Binding::new("T", "next color theme"),
            Binding::new("q", "quit"),
            Binding::new("Ctrl-c", "quit now"),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn vim_and_arrows_agree() {
        assert_eq!(action(&key(KeyCode::Char('j'))), action(&key(KeyCode::Down)));
        assert_eq!(action(&key(KeyCode::Char('k'))), action(&key(KeyCode::Up)));
        assert_eq!(action(&key(KeyCode::Char('g'))), action(&key(KeyCode::Home)));
    }

    #[test]
    fn esc_never_quits() {
        assert_eq!(action(&key(KeyCode::Esc)), Some(Action::Back));
    }

    #[test]
    fn ctrl_c_is_force_quit() {
        assert!(is_force_quit(&KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)));
        assert!(!is_force_quit(&key(KeyCode::Char('c'))));
    }

    #[test]
    fn alt_splits_into_esc_and_key() {
        let keys: Vec<_> = expand(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT)).collect();
        assert_eq!(keys, vec![key(KeyCode::Esc), key(KeyCode::Char('q'))]);
        assert_eq!(expand(key(KeyCode::Char('q'))).count(), 1);
    }

    #[test]
    fn digits_are_views() {
        assert_eq!(action(&key(KeyCode::Char('1'))), Some(Action::View(0)));
        assert_eq!(action(&key(KeyCode::Char('9'))), Some(Action::View(8)));
    }
}
