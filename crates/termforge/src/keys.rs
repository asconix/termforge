//! Keys and what they mean, the same in every termforge app.
//!
//! Keys are bound to semantic [`Action`]s, never to code. An app's bindings
//! are in one [`Keymap`]: it resolves keys by context, makes the footer and
//! the help, finds conflicts and takes the user's own keys. [`action`] is the
//! standard map alone, for an app without a map of its own.
//!
//! Dispatch order in an app (see `docs/keys.md`):
//! 1. [`is_force_quit`] (Ctrl+C): always quits, whatever is open.
//! 2. The topmost overlay (dialog, help, text input) gets the key and swallows it.
//! 3. The focused widget, then the screen, then the global keys: one
//!    [`Keymap::resolve`] with the contexts in that order.

use std::{borrow::Cow, sync::LazyLock};

mod chord;
mod keymap;

pub use chord::{Chord, Notation};
pub use keymap::{Context, Entry, FORM, GLOBAL, Group, Hints, Keymap, Problem, Resolved};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// A standard action. Every app understands the same keys for these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `Ctrl+Q`, `q`: quit the app (asks first if there is unsaved work).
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
    /// `Enter`: the primary action: open, drill in, confirm.
    Confirm,
    /// `Shift+Enter`: the primary action and a follow-up its label names
    /// ("Connect & Open"). Only where it is offered.
    Extended,
    /// `Ctrl+Enter`, `Ctrl+S` in a form: apply or submit it.
    Submit,
    /// `Ctrl+S`: save changes.
    Save,
    /// `Ctrl+N`: create an item.
    Create,
    /// `Ctrl+E`: edit the item.
    Edit,
    /// `Ctrl+D`: ask to delete the item.
    Delete,
    /// `Space`: toggle the focused item (select, expand) or pause/resume a live view.
    Toggle,
    /// `Ctrl+F`, `/`: start a search or filter.
    Search,
    /// `n`: next match.
    NextMatch,
    /// `N`: previous match.
    PrevMatch,
    /// `Ctrl+R`, `r`: refresh or reload data.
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
/// Alt keys ([`Chord::unusable`]), so read it as the two keys the user most likely pressed.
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

/// The standard bindings. The first key is the one shown, the rest are
/// alternatives; both always work.
fn standard_entries() -> Vec<Entry<Action>> {
    use Action::*;
    let e = |action, id, label, keys: &str| Entry::new(action, id, label, keys);
    let go = |action, id, label, keys: &str| Entry::new(action, id, label, keys).group("Move").repeats();
    let mut all = vec![
        go(Up, "up", "up", "Up k").row("up, down"),
        go(Down, "down", "down", "Down j").row("up, down"),
        go(Left, "left", "left", "Left h").row("left, right"),
        go(Right, "right", "right", "Right l").row("left, right"),
        go(Top, "top", "top", "Home g").row("top, bottom"),
        go(Bottom, "bottom", "bottom", "End G").row("top, bottom"),
        go(PageUp, "page-up", "page up", "PgUp Ctrl+B").row("page up, down"),
        go(PageDown, "page-down", "page down", "PgDn").row("page up, down"),
        go(HalfPageUp, "half-page-up", "half page up", "{ Ctrl+U").row("half page up, down"),
        go(HalfPageDown, "half-page-down", "half page down", "}").row("half page up, down"),
        go(FocusNext, "focus-next", "next panel", "Tab").row("next, previous panel"),
        go(FocusPrev, "focus-previous", "previous panel", "Shift+Tab").row("next, previous panel"),
    ];
    const VIEWS: [&str; 9] = [
        "view-1", "view-2", "view-3", "view-4", "view-5", "view-6", "view-7", "view-8", "view-9",
    ];
    for (i, id) in VIEWS.into_iter().enumerate() {
        all.push(
            e(View(i as u8), id, "view", &(i + 1).to_string())
                .group("Move")
                .row("go to view"),
        );
    }
    all.extend([
        go(PrevView, "previous-view", "previous view", "[").row("previous, next view"),
        go(NextView, "next-view", "next view", "]").row("previous, next view"),
    ]);
    let act = [
        e(Confirm, "primary", "open, confirm", "Enter"),
        e(Extended, "extended", "open and continue", "Shift+Enter").unoffered(),
        e(Submit, "submit", "submit", "Ctrl+Enter Ctrl+S")
            .context(FORM)
            .overrides(),
        e(Toggle, "toggle", "toggle, pause", "Space"),
        e(Save, "save", "save", "Ctrl+S").unoffered(),
        e(Create, "create", "create", "Ctrl+N").unoffered(),
        e(Edit, "edit", "edit", "Ctrl+E").unoffered(),
        e(Delete, "delete", "delete", "Ctrl+D").unoffered().confirm(),
        e(Refresh, "refresh", "refresh", "Ctrl+R r"),
        e(Search, "search", "search", "Ctrl+F /"),
        e(NextMatch, "next-match", "next match", "n")
            .row("next, previous match")
            .repeats(),
        e(PrevMatch, "previous-match", "previous match", "N")
            .row("next, previous match")
            .repeats(),
        e(Yank, "copy", "copy", "y"),
        e(Increase, "increase", "more", "+").row("more, less").repeats(),
        e(Decrease, "decrease", "less", "- _").row("more, less").repeats(),
        e(Reset, "reset", "reset the amount", "="),
    ];
    all.extend(act.map(|e| e.group("Act")));
    let app = [
        e(Help, "help", "help", "? F1").essential(),
        e(Back, "cancel", "back, cancel", "Esc").essential(),
        e(Prerequisites, "prerequisites", "prerequisites", "!").unoffered(),
        e(CycleTheme, "next-theme", "next color theme", "T"),
        e(Quit, "quit", "quit", "Ctrl+Q q").essential(),
    ];
    all.extend(app.map(|e| e.group("App")));
    all
}

/// The standard map alone.
pub fn standard() -> &'static Keymap<Action> {
    static STANDARD: LazyLock<Keymap<Action>> = LazyLock::new(|| Keymap::new(Vec::new(), |a| a));
    &STANDARD
}

/// Maps a key to a standard action, whether or not the app offers it. Ctrl+S
/// is [`Action::Save`] here; only the [`FORM`] context makes it submit.
/// A held key only repeats movement and amounts.
pub fn action(key: &KeyEvent) -> Option<Action> {
    if Chord::from(key) == Chord::new(KeyCode::Enter, KeyModifiers::CONTROL) {
        return Some(Action::Submit);
    }
    standard().find(key)
}

/// One line in the help overlay or a hint in the footer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub keys: Cow<'static, str>,
    pub desc: Cow<'static, str>,
}

impl Binding {
    /// For text that is fixed in the source, also in a `const`.
    pub const fn new(keys: &'static str, desc: &'static str) -> Self {
        Binding {
            keys: Cow::Borrowed(keys),
            desc: Cow::Borrowed(desc),
        }
    }

    /// For text made while running.
    pub fn owned(keys: impl Into<Cow<'static, str>>, desc: impl Into<Cow<'static, str>>) -> Self {
        Binding {
            keys: keys.into(),
            desc: desc.into(),
        }
    }

    /// The label as shown, starting with a capital.
    pub fn label(&self) -> String {
        let mut c = self.desc.chars();
        c.next()
            .map(|first| first.to_uppercase().chain(c).collect())
            .unwrap_or_default()
    }
}

/// A titled group of bindings in the help overlay.
#[derive(Debug, Clone, Copy)]
pub struct Section {
    pub title: &'static str,
    pub bindings: &'static [Binding],
}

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
