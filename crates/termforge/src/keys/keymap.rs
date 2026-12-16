use std::{borrow::Cow, fmt};

use ratatui::crossterm::event::{KeyEvent, KeyEventKind};

use super::{Action, Binding, Chord, Notation};
use crate::keyboard;

/// Where a binding holds: a screen, a focused widget, a dialog.
pub type Context = &'static str;

/// Holds everywhere, unless a more specific context binds the same key.
pub const GLOBAL: Context = "global";
/// A form with several fields.
pub const FORM: Context = "form";

/// One action with its keys and how to show it.
#[derive(Debug, Clone)]
pub struct Entry<A> {
    pub action: A,
    /// The name in the user's configuration.
    pub id: &'static str,
    pub label: &'static str,
    /// Preferred key first, then the fallbacks.
    pub keys: Vec<Chord>,
    context: Context,
    group: &'static str,
    row: Option<&'static str>,
    hint: bool,
    offered: bool,
    repeats: bool,
    confirm: bool,
    overrides: bool,
    essential: bool,
    disabled: Option<String>,
}

impl<A> Entry<A> {
    /// `keys` are separated by spaces, preferred first: `"Ctrl+R r"`.
    ///
    /// # Panics
    /// If a key can't be read: the binding is wrong in the source.
    pub fn new(action: A, id: &'static str, label: &'static str, keys: &str) -> Self {
        Entry {
            action,
            id,
            label,
            keys: parse(keys).unwrap_or_else(|e| panic!("binding {id}: {e}")),
            context: GLOBAL,
            group: "Keys",
            row: None,
            hint: false,
            offered: true,
            repeats: false,
            confirm: false,
            overrides: false,
            essential: false,
            disabled: None,
        }
    }

    /// Only holds in this context.
    pub fn context(mut self, context: Context) -> Self {
        self.context = context;
        self
    }

    /// The heading it has in the help.
    pub fn group(mut self, group: &'static str) -> Self {
        self.group = group;
        self
    }

    /// Shows it on one line with the others of this row: `Up/Down k/j  Up, down`.
    pub fn row(mut self, row: &'static str) -> Self {
        self.row = Some(row);
        self
    }

    /// Shows it in the footer. Earlier ones are more important.
    pub fn hint(mut self) -> Self {
        self.hint = true;
        self
    }

    /// Holding the key repeats it (moving, zooming). Others act once per press.
    pub fn repeats(mut self) -> Self {
        self.repeats = true;
        self
    }

    /// Must ask first: it resolves to [`Resolved::Confirm`].
    pub fn confirm(mut self) -> Self {
        self.confirm = true;
        self
    }

    /// Means to take a key from the standard map in its context, such as
    /// text editing. Without this it's a conflict.
    pub fn overrides(mut self) -> Self {
        self.overrides = true;
        self
    }

    pub(super) fn essential(mut self) -> Self {
        self.essential = true;
        self
    }

    pub(super) fn unoffered(mut self) -> Self {
        self.offered = false;
        self
    }
}

fn parse(keys: &str) -> Result<Vec<Chord>, String> {
    keys.split_whitespace().map(str::parse).collect()
}

/// What a key means now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolved<A> {
    None,
    Action(A),
    /// Open a confirmation dialog for it first.
    Confirm(A),
    /// Can't be done now. Report why in the status line.
    Disabled(A, String),
}

/// What is wrong with a binding. Its text says what to change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Conflict {
        key: Chord,
        id: &'static str,
        other: &'static str,
        context: Context,
    },
    Unusable {
        key: Chord,
        id: &'static str,
        why: &'static str,
    },
    /// All its keys need the keyboard protocol.
    NoFallback {
        id: &'static str,
    },
    /// Help, back and quit must keep a key.
    NoKey {
        id: &'static str,
    },
    NotAKey {
        id: &'static str,
        why: String,
    },
    UnknownAction {
        id: String,
    },
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Problem::Conflict {
                key,
                id,
                other,
                context,
            } => write!(
                f,
                "{key} is bound to both {id} and {other} in {context}: give one another key"
            ),
            Problem::Unusable { key, id, why } => write!(f, "{id} can't use {key}: {why}"),
            Problem::NoFallback { id } => {
                write!(
                    f,
                    "{id} needs one more key: not every terminal can send the ones it has"
                )
            }
            Problem::NoKey { id } => write!(f, "{id} must keep a key"),
            Problem::NotAKey { id, why } => write!(f, "{id}: {why}"),
            Problem::UnknownAction { id } => write!(f, "there is no action called \"{id}\""),
        }
    }
}

/// All bindings of an app: which action a key means in a context, and the
/// footer and help texts, which therefore can't differ from the keys.
#[derive(Debug, Clone)]
pub struct Keymap<A> {
    entries: Vec<Entry<A>>,
    /// Standard actions the footer of a view names, with its word for them.
    named: Vec<(Context, Vec<A>, &'static str)>,
}

/// Footer hints: the view's on the left, help and quit on the right.
#[derive(Debug, Clone, Default)]
pub struct Hints<'a> {
    pub left: Cow<'a, [Binding]>,
    /// Help and quit; empty for the standard keys.
    pub right: Vec<Binding>,
}

impl<'a> From<&'a [Binding]> for Hints<'a> {
    fn from(left: &'a [Binding]) -> Self {
        Hints {
            left: Cow::Borrowed(left),
            right: Vec::new(),
        }
    }
}

impl<'a, const N: usize> From<&'a [Binding; N]> for Hints<'a> {
    fn from(left: &'a [Binding; N]) -> Self {
        left.as_slice().into()
    }
}

impl<'a> From<&'a Vec<Binding>> for Hints<'a> {
    fn from(left: &'a Vec<Binding>) -> Self {
        left.as_slice().into()
    }
}

/// One heading of the help with its lines.
#[derive(Debug, Clone)]
pub struct Group {
    pub title: &'static str,
    pub bindings: Vec<Binding>,
}

impl<A: Clone + PartialEq> Keymap<A> {
    /// An app's map: its own entries first (so they lead the help), then the
    /// standard ones, each wrapped in the app's action type by `wrap`. An own
    /// entry with the id of a standard one replaces it, to change its label,
    /// context or further keys: keep its preferred key.
    pub fn new(own: Vec<Entry<A>>, wrap: fn(Action) -> A) -> Self {
        let mut entries = own;
        let mut standard = super::standard_entries();
        standard.retain(|s| entries.iter().all(|e| e.id != s.id));
        entries.extend(standard.into_iter().map(|e| Entry {
            action: wrap(e.action),
            id: e.id,
            label: e.label,
            keys: e.keys,
            context: e.context,
            group: e.group,
            row: e.row,
            hint: e.hint,
            offered: e.offered,
            repeats: e.repeats,
            confirm: e.confirm,
            overrides: e.overrides,
            essential: e.essential,
            disabled: e.disabled,
        }));
        Keymap {
            entries,
            named: Vec::new(),
        }
    }

    fn of(&mut self, action: &A) -> impl Iterator<Item = &mut Entry<A>> {
        self.entries.iter_mut().filter(move |e| e.action == *action)
    }

    /// Whether the app has this standard action at all. Save, create, edit,
    /// delete and the extended action start out not offered; one that isn't
    /// offered does nothing and isn't in the help.
    pub fn offer(&mut self, action: &A, offered: bool) {
        self.of(action).for_each(|e| e.offered = offered);
    }

    /// Names standard actions in the footer of `context`, after its own hints:
    /// `name("files", &[Up, Down], "move")`. Their keys are looked up, so a
    /// key the user changed shows right.
    pub fn name(&mut self, context: Context, actions: &[A], label: &'static str) {
        self.named.push((context, actions.to_vec(), label));
    }

    /// Disables an action for now (`Some` reason) or enables it. Call it when
    /// the state changes; the key then can't start it, whatever the path.
    pub fn disable(&mut self, action: &A, why: Option<&str>) {
        self.of(action).for_each(|e| e.disabled = why.map(str::to_owned));
    }

    /// What `key` means. `contexts` are the active ones, the most specific
    /// first; [`GLOBAL`] only if it applies (not under a dialog).
    pub fn resolve(&self, contexts: &[Context], key: &KeyEvent) -> Resolved<A> {
        let chord = Chord::from(key);
        let Some(e) = contexts.iter().find_map(|c| {
            self.entries
                .iter()
                .find(|e| e.offered && e.context == *c && e.keys.contains(&chord))
        }) else {
            return Resolved::None;
        };
        if key.kind == KeyEventKind::Release || key.kind == KeyEventKind::Repeat && !e.repeats {
            return Resolved::None;
        }
        match &e.disabled {
            Some(why) => Resolved::Disabled(e.action.clone(), why.clone()),
            None if e.confirm => Resolved::Confirm(e.action.clone()),
            None => Resolved::Action(e.action.clone()),
        }
    }

    /// Like [`resolve`](Self::resolve) in any context, offered or not.
    pub(super) fn find(&self, key: &KeyEvent) -> Option<A> {
        let chord = Chord::from(key);
        let e = self
            .entries
            .iter()
            .find(|e| e.context == GLOBAL && e.keys.contains(&chord))?;
        (key.kind != KeyEventKind::Repeat || e.repeats).then(|| e.action.clone())
    }

    /// Gives an action other keys, from the user's configuration
    /// (`"Ctrl+G g"`; empty: none). On a problem nothing changes.
    pub fn rebind(&mut self, id: &str, keys: &str) -> Result<(), Problem> {
        let Some(i) = self.entries.iter().position(|e| e.id == id) else {
            return Err(Problem::UnknownAction { id: id.to_owned() });
        };
        let id = self.entries[i].id;
        let keys = parse(keys).map_err(|why| Problem::NotAKey { id, why })?;
        let before = std::mem::replace(&mut self.entries[i].keys, keys);
        match self.problems_of(i).into_iter().next() {
            Some(problem) => {
                self.entries[i].keys = before;
                Err(problem)
            }
            None => Ok(()),
        }
    }

    /// Everything wrong with the map. Check that it is empty in a test.
    pub fn problems(&self) -> Vec<Problem> {
        let mut out: Vec<Problem> = Vec::new();
        for i in 0..self.entries.len() {
            for p in self.problems_of(i) {
                // A conflict is found from both sides: keep one.
                let twin = matches!(&p, Problem::Conflict { key, id, other, .. } if out.iter().any(|o| {
                    matches!(o, Problem::Conflict { key: k, id: a, other: b, .. } if k == key && a == other && b == id)
                }));
                if !twin {
                    out.push(p);
                }
            }
        }
        out
    }

    fn problems_of(&self, i: usize) -> Vec<Problem> {
        let e = &self.entries[i];
        let mut out = Vec::new();
        if e.essential && e.keys.is_empty() {
            out.push(Problem::NoKey { id: e.id });
        }
        if e.offered && !e.keys.is_empty() && e.keys.iter().all(Chord::needs_enhanced) {
            out.push(Problem::NoFallback { id: e.id });
        }
        for key in &e.keys {
            if let Some(why) = key.unusable() {
                out.push(Problem::Unusable {
                    key: *key,
                    id: e.id,
                    why,
                });
            }
            for (j, o) in self.entries.iter().enumerate() {
                let overlap = e.context == o.context || e.context == GLOBAL || o.context == GLOBAL;
                let meant = e.context != o.context && (e.overrides || o.overrides);
                if i != j && e.action != o.action && overlap && !meant && o.keys.contains(key) {
                    out.push(Problem::Conflict {
                        key: *key,
                        id: e.id,
                        other: o.id,
                        context: if e.context == GLOBAL { o.context } else { e.context },
                    });
                }
            }
        }
        out
    }

    /// The footer for these contexts.
    pub fn hints(&self, contexts: &[Context]) -> Hints<'static> {
        let mut left = Vec::new();
        for c in contexts {
            rows(
                self.entries
                    .iter()
                    .filter(|e| e.hint && e.offered && e.disabled.is_none() && e.context == *c),
                true,
                &mut left,
            );
            for (_, actions, label) in self.named.iter().filter(|n| n.0 == *c) {
                let entries: Vec<Entry<A>> = actions
                    .iter()
                    .filter_map(|a| self.entries.iter().find(|e| e.action == *a))
                    .filter(|e| e.offered && e.disabled.is_none())
                    .map(|e| e.clone().row(label))
                    .collect();
                rows(entries.iter(), true, &mut left);
            }
        }
        let mut right = Vec::new();
        for id in ["help", "quit"] {
            rows(self.entries.iter().filter(|e| e.id == id), true, &mut right);
        }
        Hints {
            left: Cow::Owned(left),
            right,
        }
    }

    /// The help for these contexts, under the headings of the entries.
    pub fn help(&self, contexts: &[Context]) -> Vec<Group> {
        let shown = || {
            self.entries
                .iter()
                .filter(|e| e.offered && contexts.contains(&e.context))
        };
        let mut titles: Vec<&'static str> = Vec::new();
        for e in shown() {
            if !titles.contains(&e.group) {
                titles.push(e.group);
            }
        }
        titles
            .into_iter()
            .map(|title| {
                let mut bindings = Vec::new();
                rows(shown().filter(|e| e.group == title), false, &mut bindings);
                if title == "App" {
                    bindings.push(Binding::new("Ctrl+C", "quit now"));
                }
                Group { title, bindings }
            })
            .collect()
    }
}

/// Turns entries into lines, joining those that share a row. Only keys this
/// terminal can send are named; `first` names just the preferred one.
fn rows<'a, A: 'a>(entries: impl Iterator<Item = &'a Entry<A>>, first: bool, out: &mut Vec<Binding>) {
    let mut grouped: Vec<(&'static str, Vec<Vec<Chord>>)> = Vec::new();
    for e in entries {
        let mut keys: Vec<Chord> = e.keys.iter().copied().filter(keyboard::can_send).collect();
        if first {
            keys.truncate(1);
        }
        if keys.is_empty() {
            continue;
        }
        let label = e.row.unwrap_or(e.label);
        match grouped.iter_mut().find(|(l, _)| *l == label) {
            Some((_, all)) if e.row.is_some() => all.push(keys),
            _ => grouped.push((label, vec![keys])),
        }
    }
    let notation = Notation::current();
    out.extend(grouped.into_iter().map(|(label, all)| {
        let most = all.iter().map(Vec::len).max().unwrap_or(0);
        let columns: Vec<String> = (0..most)
            .map(|i| {
                let labels: Vec<String> = all.iter().filter_map(|k| k.get(i)).map(|k| k.label(notation)).collect();
                // The nine views.
                let digits = labels.iter().all(|l| l.parse::<u8>().is_ok());
                if digits && labels.len() > 2 {
                    format!("{}-{}", labels[0], labels[labels.len() - 1])
                } else {
                    labels.join("/")
                }
            })
            .collect();
        Binding::owned(columns.join(" "), label)
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Cmd {
        Std(Action),
        Sort,
        Follow,
        Complete,
    }

    const LIST: Context = "list";
    const TEXT: Context = "text";

    fn map() -> Keymap<Cmd> {
        Keymap::new(
            vec![
                Entry::new(Cmd::Sort, "sort", "sort", "s")
                    .context(LIST)
                    .group("List")
                    .hint(),
                Entry::new(Cmd::Follow, "follow", "follow", "f")
                    .context(LIST)
                    .group("List")
                    .hint(),
                Entry::new(Cmd::Complete, "complete", "complete", "Tab")
                    .context(TEXT)
                    .overrides(),
            ],
            Cmd::Std,
        )
    }

    fn key(label: &str) -> KeyEvent {
        let (mods, code) = match label.split_once('+') {
            Some(("Ctrl", "Enter")) => (KeyModifiers::CONTROL, KeyCode::Enter),
            Some(("Ctrl", c)) => (
                KeyModifiers::CONTROL,
                KeyCode::Char(c.chars().next().unwrap().to_ascii_lowercase()),
            ),
            Some(("Shift", "Enter")) => (KeyModifiers::SHIFT, KeyCode::Enter),
            _ if label == "Tab" => (KeyModifiers::NONE, KeyCode::Tab),
            _ if label == "Enter" => (KeyModifiers::NONE, KeyCode::Enter),
            _ => (KeyModifiers::NONE, KeyCode::Char(label.chars().next().unwrap())),
        };
        KeyEvent::new(code, mods)
    }

    #[test]
    fn the_more_specific_context_wins() {
        let m = map();
        let std = |a| Resolved::Action(Cmd::Std(a));
        assert_eq!(m.resolve(&[LIST, GLOBAL], &key("s")), Resolved::Action(Cmd::Sort));
        assert_eq!(m.resolve(&[GLOBAL], &key("s")), Resolved::None, "not outside the list");
        assert_eq!(m.resolve(&[TEXT, GLOBAL], &key("Tab")), Resolved::Action(Cmd::Complete));
        assert_eq!(m.resolve(&[LIST, GLOBAL], &key("Tab")), std(Action::FocusNext));
        assert_eq!(
            m.resolve(&[TEXT], &key("q")),
            Resolved::None,
            "a modal context blocks the global keys"
        );
        assert_eq!(m.resolve(&[FORM, GLOBAL], &key("Ctrl+S")), std(Action::Submit));
        assert_eq!(m.resolve(&[FORM, GLOBAL], &key("Ctrl+Enter")), std(Action::Submit));
    }

    #[test]
    fn preferred_and_fallback_keys_both_work() {
        let m = map();
        for (a, b, action) in [
            ("Ctrl+Q", "q", Action::Quit),
            ("Ctrl+F", "/", Action::Search),
            ("Ctrl+R", "r", Action::Refresh),
        ] {
            assert_eq!(m.resolve(&[GLOBAL], &key(a)), Resolved::Action(Cmd::Std(action)));
            assert_eq!(m.resolve(&[GLOBAL], &key(b)), Resolved::Action(Cmd::Std(action)));
        }
    }

    #[test]
    fn unoffered_disabled_and_confirmed_actions() {
        let mut m = map();
        let delete = Cmd::Std(Action::Delete);
        assert_eq!(m.resolve(&[GLOBAL], &key("Ctrl+D")), Resolved::None);
        assert_eq!(m.resolve(&[GLOBAL], &key("Shift+Enter")), Resolved::None);
        m.offer(&delete, true);
        assert_eq!(
            m.resolve(&[GLOBAL], &key("Ctrl+D")),
            Resolved::Confirm(delete),
            "asks first"
        );
        m.disable(&Cmd::Sort, Some("nothing to sort"));
        assert_eq!(
            m.resolve(&[LIST], &key("s")),
            Resolved::Disabled(Cmd::Sort, "nothing to sort".into())
        );
        assert_eq!(
            m.hints(&[LIST]).left,
            vec![Binding::new("f", "follow")],
            "not in the footer"
        );
        m.disable(&Cmd::Sort, None);
        assert_eq!(m.resolve(&[LIST], &key("s")), Resolved::Action(Cmd::Sort));
    }

    #[test]
    fn a_held_key_only_repeats_movement() {
        let m = map();
        let held = |c| KeyEvent::new_with_kind(KeyCode::Char(c), KeyModifiers::NONE, KeyEventKind::Repeat);
        assert_eq!(
            m.resolve(&[GLOBAL], &held('j')),
            Resolved::Action(Cmd::Std(Action::Down))
        );
        assert_eq!(m.resolve(&[LIST], &held('s')), Resolved::None);
        assert_eq!(super::super::action(&held('r')), None);
    }

    #[test]
    fn the_standard_map_has_no_problems_even_when_all_is_offered() {
        assert_eq!(map().problems(), []);
        let mut m = super::super::standard().clone();
        for a in [
            Action::Save,
            Action::Create,
            Action::Edit,
            Action::Delete,
            Action::Prerequisites,
        ] {
            m.offer(&a, true);
        }
        assert_eq!(m.problems(), []);
        // Shift+Enter alone isn't enough: the app must add a key of its own.
        m.offer(&Action::Extended, true);
        assert_eq!(m.problems(), [Problem::NoFallback { id: "extended" }]);
        assert_eq!(m.rebind("extended", "Shift+Enter o"), Ok(()));
    }

    #[test]
    fn finds_conflicts() {
        let own = vec![
            Entry::new(Cmd::Sort, "sort", "sort", "r").context(LIST),
            Entry::new(Cmd::Follow, "follow", "follow", "x").context(LIST),
            Entry::new(Cmd::Complete, "complete", "complete", "x").context(TEXT),
        ];
        let m = Keymap::new(own, Cmd::Std);
        let problems = m.problems();
        assert_eq!(problems.len(), 1, "x is fine: the contexts don't overlap. {problems:?}");
        assert_eq!(
            problems[0].to_string(),
            "r is bound to both sort and refresh in list: give one another key"
        );
    }

    #[test]
    fn users_rebind_with_errors_that_say_what_is_wrong() {
        let mut m = map();
        assert_eq!(m.rebind("sort", "Ctrl+G z"), Ok(()));
        assert_eq!(m.resolve(&[LIST], &key("Ctrl+G")), Resolved::Action(Cmd::Sort));
        assert_eq!(m.resolve(&[LIST], &key("s")), Resolved::None);
        assert_eq!(m.hints(&[LIST]).left[0], Binding::new("Ctrl+G", "sort"));
        for (id, keys, text) in [
            ("sort", "f", "bound to both sort and follow"),
            ("sort", "q", "bound to both sort and quit"),
            ("sort", "Ctrl+M", "same byte"),
            ("sort", "Alt+O", "fast Esc"),
            ("sort", "Ctrl+Enter", "needs one more key"),
            ("sort", "Foo", "not a key"),
            ("quit", "", "must keep a key"),
            ("sorted", "x", "no action called"),
        ] {
            let error = m.rebind(id, keys).unwrap_err().to_string();
            assert!(error.contains(text), "{id} {keys}: {error}");
        }
        assert_eq!(m.hints(&[LIST]).left[0], Binding::new("Ctrl+G", "sort"), "unchanged");
        m.name(LIST, &[Cmd::Std(Action::Up), Cmd::Std(Action::Down)], "move");
        assert_eq!(m.hints(&[LIST]).left[2], Binding::new("Up/Down", "move"));
        assert_eq!(m.rebind("down", "Ctrl+Y j"), Ok(()));
        assert_eq!(m.hints(&[LIST]).left[2], Binding::new("Up/Ctrl+Y", "move"));
        assert_eq!(m.rebind("quit", "Ctrl+X"), Ok(()));
        assert_eq!(m.hints(&[LIST]).right[1], Binding::new("Ctrl+X", "quit"));
    }

    #[test]
    fn footer_and_help_come_from_the_keys() {
        let m = map();
        let hints = m.hints(&[LIST]);
        assert_eq!(hints.left, vec![Binding::new("s", "sort"), Binding::new("f", "follow")]);
        assert_eq!(hints.right, [Binding::new("?", "help"), Binding::new("Ctrl+Q", "quit")]);
        let help = m.help(&[LIST, GLOBAL]);
        let titles: Vec<_> = help.iter().map(|g| g.title).collect();
        assert_eq!(titles, ["List", "Move", "Act", "App"], "the app's own first");
        let line = |desc: &str| {
            let b = help.iter().flat_map(|g| &g.bindings).find(|b| b.desc == desc);
            b.map(|b| b.keys.to_string())
        };
        assert_eq!(line("up, down").as_deref(), Some("Up/Down k/j"));
        assert_eq!(line("go to view").as_deref(), Some("1-9"));
        assert_eq!(line("refresh").as_deref(), Some("Ctrl+R r"));
        assert_eq!(line("delete"), None, "not offered");
        // No keyboard protocol in a test: only the key that works is named.
        assert_eq!(m.help(&[FORM])[0].bindings, [Binding::new("Ctrl+S", "submit")]);
    }
}
