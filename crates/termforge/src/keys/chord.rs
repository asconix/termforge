use std::{fmt, str::FromStr, sync::LazyLock};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// One key with its modifiers, as bindings name it: `Ctrl+S`, `Shift+Enter`, `?`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chord {
    code: KeyCode,
    mods: KeyModifiers,
}

/// How key labels are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Notation {
    /// `Enter`, `Shift+Enter`, `Up`.
    #[default]
    Ascii,
    /// `↵`, `⇧↵`, `↑`.
    Unicode,
}

impl Notation {
    /// ASCII, unless `TERMFORGE_KEY_NOTATION=unicode`. Read once.
    pub fn current() -> Self {
        static CURRENT: LazyLock<Notation> =
            LazyLock::new(|| match std::env::var("TERMFORGE_KEY_NOTATION").as_deref() {
                Ok("unicode") => Notation::Unicode,
                _ => Notation::Ascii,
            });
        *CURRENT
    }
}

const NAMED: &[(&str, &str, KeyCode)] = &[
    ("Enter", "↵", KeyCode::Enter),
    ("Esc", "Esc", KeyCode::Esc),
    ("Tab", "⇥", KeyCode::Tab),
    ("Space", "Space", KeyCode::Char(' ')),
    ("Up", "↑", KeyCode::Up),
    ("Down", "↓", KeyCode::Down),
    ("Left", "←", KeyCode::Left),
    ("Right", "→", KeyCode::Right),
    ("PgUp", "PgUp", KeyCode::PageUp),
    ("PgDn", "PgDn", KeyCode::PageDown),
    ("Home", "Home", KeyCode::Home),
    ("End", "End", KeyCode::End),
    ("Backspace", "⌫", KeyCode::Backspace),
    ("Delete", "⌦", KeyCode::Delete),
    ("Insert", "Insert", KeyCode::Insert),
];

impl Chord {
    /// Brings the ways terminals report one key to one form: `Shift` is
    /// already in a typed character, and Shift+Tab has a code of its own.
    pub fn new(code: KeyCode, mods: KeyModifiers) -> Self {
        let mut mods = mods & (KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT);
        let mut code = code;
        match code {
            KeyCode::Char(c) if mods.contains(KeyModifiers::CONTROL) => code = KeyCode::Char(c.to_ascii_lowercase()),
            KeyCode::Tab if mods.contains(KeyModifiers::SHIFT) => code = KeyCode::BackTab,
            _ => {}
        }
        let keeps_shift =
            code == KeyCode::Enter || matches!(code, KeyCode::Char(_)) && mods.contains(KeyModifiers::CONTROL);
        if !keeps_shift {
            mods -= KeyModifiers::SHIFT;
        }
        Chord { code, mods }
    }

    /// Whether only terminals with the keyboard protocol tell it from another
    /// key ([`crate::keyboard`]). Elsewhere Shift+Enter arrives as Enter.
    pub fn needs_enhanced(&self) -> bool {
        (self.code == KeyCode::Enter && !self.mods.is_empty())
            || self.mods.contains(KeyModifiers::CONTROL | KeyModifiers::SHIFT)
    }

    /// Why no app should bind it, if so.
    pub fn unusable(&self) -> Option<&'static str> {
        if self.mods.contains(KeyModifiers::ALT) {
            return Some("a fast Esc and a key look the same, and Option types characters on macOS");
        }
        if self.mods != KeyModifiers::CONTROL {
            return None;
        }
        match self.code {
            KeyCode::Char('c') => Some("always quits"),
            KeyCode::Char('z' | '\\') => Some("suspends or ends the process while a command has the terminal"),
            KeyCode::Char('h' | 'i' | 'j' | 'm' | '[') => {
                Some("the same byte as Backspace, Tab, Enter or Esc in many terminals")
            }
            _ => None,
        }
    }

    pub fn label(&self, notation: Notation) -> String {
        let ascii = notation == Notation::Ascii;
        let mut out = String::new();
        for (flag, word, sign) in [
            (KeyModifiers::CONTROL, "Ctrl+", "⌃"),
            (KeyModifiers::ALT, "Alt+", "⌥"),
            (KeyModifiers::SHIFT, "Shift+", "⇧"),
        ] {
            if self.mods.contains(flag) || flag == KeyModifiers::SHIFT && self.code == KeyCode::BackTab {
                out.push_str(if ascii { word } else { sign });
            }
        }
        let code = if self.code == KeyCode::BackTab {
            KeyCode::Tab
        } else {
            self.code
        };
        match (NAMED.iter().find(|n| n.2 == code), code) {
            (Some(n), _) => out.push_str(if ascii { n.0 } else { n.1 }),
            (_, KeyCode::Char(c)) if self.mods.is_empty() => out.push(c),
            (_, KeyCode::Char(c)) => out.push(c.to_ascii_uppercase()),
            (_, KeyCode::F(n)) => out.push_str(&format!("F{n}")),
            (_, other) => out.push_str(&format!("{other:?}")),
        }
        out
    }
}

impl From<&KeyEvent> for Chord {
    fn from(key: &KeyEvent) -> Self {
        Chord::new(key.code, key.modifiers)
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.label(Notation::Ascii))
    }
}

impl FromStr for Chord {
    type Err = String;

    /// Reads `Ctrl+S`, `Shift+Enter`, `F1`, `q`. Names and modifiers in any
    /// case; a letter on its own keeps its case.
    fn from_str(s: &str) -> Result<Self, String> {
        let bad = || format!("\"{s}\" is not a key (write it like Ctrl+S, Shift+Enter, F2 or q)");
        let mut rest = s.trim();
        let mut mods = KeyModifiers::NONE;
        while let Some((head, tail)) = rest
            .split_once(['+', '-'])
            .filter(|(h, t)| !h.is_empty() && !t.is_empty())
        {
            mods |= match head.to_ascii_lowercase().as_str() {
                "ctrl" => KeyModifiers::CONTROL,
                "shift" => KeyModifiers::SHIFT,
                "alt" => KeyModifiers::ALT,
                _ => return Err(bad()),
            };
            rest = tail;
        }
        let mut chars = rest.chars();
        let code = match (chars.next(), chars.next()) {
            (Some(c), None) if mods == KeyModifiers::SHIFT => KeyCode::Char(c.to_ascii_uppercase()),
            (Some(c), None) => KeyCode::Char(c),
            _ => match NAMED.iter().find(|n| n.0.eq_ignore_ascii_case(rest)) {
                Some(n) => n.2,
                None => rest
                    .strip_prefix(['F', 'f'])
                    .and_then(|n| n.parse().ok())
                    .filter(|n| (1..=12).contains(n))
                    .map(KeyCode::F)
                    .ok_or_else(bad)?,
            },
        };
        Ok(Chord::new(code, mods))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_labels() {
        for label in [
            "Ctrl+S",
            "Shift+Enter",
            "Ctrl+Enter",
            "Shift+Tab",
            "Space",
            "F1",
            "q",
            "G",
            "+",
            "-",
            "Ctrl++",
            "PgDn",
            "?",
        ] {
            assert_eq!(label.parse::<Chord>().unwrap().to_string(), label);
        }
        assert_eq!("ctrl-s".parse::<Chord>(), "Ctrl+S".parse());
        assert_eq!("shift+g".parse::<Chord>(), "G".parse());
        for bad in ["", "Hyper+X", "Entr", "F99", "Ctrl+"] {
            assert!(bad.parse::<Chord>().is_err(), "{bad}");
        }
        assert_eq!("Shift+Enter".parse::<Chord>().unwrap().label(Notation::Unicode), "⇧↵");
    }

    #[test]
    fn one_form_for_what_terminals_report_differently() {
        let of = |code, mods| Chord::from(&KeyEvent::new(code, mods));
        let g = of(KeyCode::Char('G'), KeyModifiers::NONE);
        assert_eq!(g, of(KeyCode::Char('G'), KeyModifiers::SHIFT));
        assert_eq!(
            of(KeyCode::BackTab, KeyModifiers::SHIFT),
            of(KeyCode::Tab, KeyModifiers::SHIFT)
        );
        assert_eq!(
            of(KeyCode::Up, KeyModifiers::SHIFT),
            of(KeyCode::Up, KeyModifiers::NONE)
        );
        assert_ne!(
            of(KeyCode::Enter, KeyModifiers::SHIFT),
            of(KeyCode::Enter, KeyModifiers::NONE)
        );
    }
}
