use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph},
};

use crate::{
    Level, Theme,
    keys::Binding,
    layout,
    preflight::wrap,
    symbols,
    widgets::overlay::{ellipsize, popup_block},
};

/// What a key did to an [`Input`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputEvent {
    /// Nothing the app has to act on.
    None,
    /// The text changed: give a new [`Input::note`] if there is one.
    Changed,
    /// `Enter`: the text, trimmed. Close the dialog and use it.
    Submit(String),
    /// `Esc`: close the dialog; the status line says "Cancelled."
    Cancel,
}

/// A dialog with one line of text to enter: a name, a number, a place to go
/// to, or the name that confirms a destructive action ([`Input::danger`]).
///
/// Keep an `Option<Input>` in the app state. While it is there it takes every
/// key after force quit ([`Input::on_key`]), since every letter is text.
/// `Enter` does nothing while the text is empty or [refused](Input::note).
#[derive(Debug, Clone)]
pub struct Input {
    title: String,
    body: String,
    action: String,
    placeholder: String,
    danger: bool,
    chars: Vec<char>,
    /// Before which character the next one goes.
    cursor: usize,
    note: Result<String, String>,
    /// `Enter` was pressed on text the note refuses.
    refused: bool,
}

impl Input {
    /// `title` says what is asked for ("Go to block"), `action` what `Enter`
    /// does ("go").
    pub fn new(title: impl Into<String>, action: impl Into<String>) -> Self {
        Input {
            title: title.into(),
            body: String::new(),
            action: action.into(),
            placeholder: String::new(),
            danger: false,
            chars: Vec::new(),
            cursor: 0,
            note: Ok(String::new()),
            refused: false,
        }
    }

    /// What to type and what happens then. `\n` starts a new line.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }

    /// Text to start from, with the cursor after it.
    pub fn value(mut self, value: &str) -> Self {
        self.chars = value.chars().filter(|c| !c.is_control()).collect();
        self.cursor = self.chars.len();
        self
    }

    /// An example, shown while nothing is typed.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Confirms something destructive: the error color.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// What the text means ("5 000 lines"), or with `Err` why it can't be
    /// used: `Enter` then does nothing but point at the reason. Set it when
    /// the dialog opens and at every [`InputEvent::Changed`].
    pub fn note(&mut self, note: Result<String, String>) {
        self.refused &= note.is_err();
        self.note = note;
    }

    /// The text as typed.
    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn on_key(&mut self, key: &KeyEvent) -> InputEvent {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let len = self.chars.len();
        match key.code {
            KeyCode::Esc => return InputEvent::Cancel,
            // Enter, and what submits a form. Not Shift+Enter: nothing here
            // offers a follow-up. A held key submits once.
            KeyCode::Enter if key.modifiers.contains(KeyModifiers::SHIFT) => {}
            KeyCode::Enter | KeyCode::Char('s') if key.code == KeyCode::Enter || ctrl => {
                if key.kind == KeyEventKind::Repeat {
                    return InputEvent::None;
                }
                let text = self.text().trim().to_owned();
                if self.note.is_err() {
                    self.refused = true;
                } else if !text.is_empty() {
                    return InputEvent::Submit(text);
                }
            }
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(len),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = len,
            KeyCode::Char('a') if ctrl => self.cursor = 0,
            KeyCode::Char('e') if ctrl => self.cursor = len,
            KeyCode::Char('u') if ctrl => {
                self.chars.drain(..self.cursor);
                self.cursor = 0;
            }
            KeyCode::Char('w') if ctrl => {
                let mut start = self.cursor;
                while start > 0 && self.chars[start - 1].is_whitespace() {
                    start -= 1;
                }
                while start > 0 && !self.chars[start - 1].is_whitespace() {
                    start -= 1;
                }
                self.chars.drain(start..self.cursor);
                self.cursor = start;
            }
            KeyCode::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.chars.remove(self.cursor);
            }
            KeyCode::Delete if self.cursor < len => {
                self.chars.remove(self.cursor);
            }
            KeyCode::Char(c) if !ctrl => {
                self.chars.insert(self.cursor, c);
                self.cursor += 1;
            }
            _ => {}
        }
        if self.chars.len() == len {
            return InputEvent::None;
        }
        self.refused = false;
        InputEvent::Changed
    }

    /// The field: the part of the text around the cursor that fits `width`.
    fn field(&self, theme: &Theme, width: usize) -> Line<'static> {
        let cell = Style::new().fg(theme.accent).add_modifier(Modifier::REVERSED);
        let mut spans = vec![Span::styled(format!("{} ", symbols::CURSOR), theme.key())];
        let room = width.saturating_sub(2);
        if self.chars.is_empty() {
            spans.push(Span::styled(" ", cell));
            spans.push(Span::styled(
                ellipsize(&self.placeholder, room.saturating_sub(1)),
                theme.dim(),
            ));
            return Line::from(spans);
        }
        let text = |r: &[char]| r.iter().collect::<String>();
        let wide = |r: &[char]| Span::raw(text(r)).width();
        let at = self.chars.get(self.cursor).copied().unwrap_or(' ');
        // Scroll just far enough to keep the cursor in sight.
        let mut start = 0;
        while wide(&self.chars[start..self.cursor]) + wide(&[at]) > room && start < self.cursor {
            start += 1;
        }
        let rest = &self.chars[(self.cursor + 1).min(self.chars.len())..];
        let left = room.saturating_sub(wide(&self.chars[start..self.cursor]) + wide(&[at]));
        let mut end = rest.len();
        while wide(&rest[..end]) > left {
            end -= 1;
        }
        spans.extend([
            Span::styled(text(&self.chars[start..self.cursor]), theme.title()),
            Span::styled(at.to_string(), cell),
            Span::styled(text(&rest[..end]), theme.title()),
        ]);
        Line::from(spans)
    }

    /// Draws it in the middle of `area` (the whole screen).
    pub fn render(&self, f: &mut Frame, area: Rect, theme: &Theme) {
        const CHROME_W: u16 = 6; // borders + 2 columns padding each side
        const CHROME_H: u16 = 4; // borders + 1 row padding top and bottom
        let w = 64.min(area.width.saturating_sub(4));
        let text_w = w.saturating_sub(CHROME_W) as usize;

        let mut lines: Vec<Line> = Vec::new();
        if !self.body.is_empty() {
            for paragraph in self.body.split('\n') {
                if paragraph.trim().is_empty() {
                    lines.push(Line::raw(""));
                }
                lines.extend(
                    wrap(paragraph, text_w)
                        .iter()
                        .map(|row| Line::styled(ellipsize(row, text_w), theme.text())),
                );
            }
            lines.push(Line::raw(""));
        }
        lines.push(self.field(theme, text_w));
        // Always one row for the note, so the dialog doesn't jump while typing.
        let (symbol, style, note) = match &self.note {
            Err(why) if self.refused => (symbols::ERR, theme.status(Level::Err), why),
            Ok(note) | Err(note) => (symbols::ARROW, theme.muted(), note),
        };
        if note.is_empty() {
            lines.push(Line::raw(""));
        }
        for (i, row) in wrap(note, text_w.saturating_sub(2)).iter().enumerate() {
            let lead = if i == 0 { symbol } else { " " };
            let row = ellipsize(row, text_w.saturating_sub(2));
            lines.push(Line::styled(format!("{lead} {row}"), style));
        }
        lines.push(Line::raw(""));
        let level = if self.danger { Level::Err } else { Level::Info };
        let buttons = Line::from(vec![
            Span::styled(" Enter ", theme.badge(level)),
            Span::styled(
                format!(" {}   ", Binding::owned("", self.action.clone()).label()),
                theme.text(),
            ),
            Span::styled("Esc", theme.key()),
            Span::styled(" Cancel", theme.muted()),
        ])
        .alignment(Alignment::Right);

        let r = layout::centered(area, w, lines.len() as u16 + 1 + CHROME_H);
        f.render_widget(Clear, r);
        let accent = if self.danger { theme.err } else { theme.accent };
        let block = popup_block(theme, &self.title, accent);
        let inner = block.inner(r);
        f.render_widget(block, r);
        // On a short screen the beginning of the body goes, not the field.
        let rows = inner.height.saturating_sub(1);
        let scroll = (lines.len() as u16).saturating_sub(rows);
        f.render_widget(
            Paragraph::new(lines).scroll((scroll, 0)),
            Rect { height: rows, ..inner },
        );
        let last = Rect {
            y: inner.y + rows,
            height: inner.height.min(1),
            ..inner
        };
        f.render_widget(buttons, last);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn draw(i: &Input, w: u16, h: u16) -> String {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| i.render(f, f.area(), &Theme::default())).unwrap();
        let b = t.backend().buffer();
        let rows: Vec<String> = (0..h).map(|y| (0..w).map(|x| b[(x, y)].symbol()).collect()).collect();
        rows.join("\n")
    }

    fn press(i: &mut Input, code: KeyCode) -> InputEvent {
        i.on_key(&KeyEvent::from(code))
    }

    fn ctrl(i: &mut Input, c: char) -> InputEvent {
        i.on_key(&KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL))
    }

    #[test]
    fn every_letter_is_text_and_enter_gives_it_trimmed() {
        let mut i = Input::new("Name", "save");
        for c in "q?! T ".chars() {
            assert_eq!(press(&mut i, KeyCode::Char(c)), InputEvent::Changed);
        }
        assert_eq!(press(&mut i, KeyCode::Enter), InputEvent::Submit("q?! T".into()));
        assert_eq!(press(&mut i, KeyCode::Esc), InputEvent::Cancel);
    }

    #[test]
    fn edits_at_the_cursor() {
        let mut i = Input::new("Name", "save").value("blåbær øl");
        press(&mut i, KeyCode::Left);
        press(&mut i, KeyCode::Backspace);
        assert_eq!(i.text(), "blåbær l");
        press(&mut i, KeyCode::Home);
        assert_eq!(press(&mut i, KeyCode::Backspace), InputEvent::None);
        press(&mut i, KeyCode::Delete);
        assert_eq!(i.text(), "låbær l");
        ctrl(&mut i, 'e');
        ctrl(&mut i, 'w');
        assert_eq!(i.text(), "låbær ");
        ctrl(&mut i, 'w');
        assert_eq!(i.text(), "");
        press(&mut i, KeyCode::Char('x'));
        assert_eq!(ctrl(&mut i, 'u'), InputEvent::Changed);
        assert_eq!(ctrl(&mut i, 'k'), InputEvent::None, "other Ctrl keys type nothing");
        assert_eq!(i.text(), "");
    }

    #[test]
    fn refuses_empty_and_bad_text_and_says_why() {
        let mut i = Input::new("Lines", "show").placeholder("e.g. 500");
        assert!(draw(&i, 80, 24).contains("e.g. 500"));
        assert_eq!(press(&mut i, KeyCode::Enter), InputEvent::None);
        press(&mut i, KeyCode::Char('x'));
        i.note(Err("not a number".into()));
        assert!(draw(&i, 80, 24).contains("→ not a number"), "quiet while typing");
        assert_eq!(press(&mut i, KeyCode::Enter), InputEvent::None);
        assert!(draw(&i, 80, 24).contains("✗ not a number"));
        press(&mut i, KeyCode::Backspace);
        press(&mut i, KeyCode::Char('5'));
        i.note(Ok("5 lines".into()));
        assert!(draw(&i, 80, 24).contains("→ 5 lines"));
        assert_eq!(press(&mut i, KeyCode::Enter), InputEvent::Submit("5".into()));
        assert_eq!(ctrl(&mut i, 's'), InputEvent::Submit("5".into()));
        let shifted = KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT);
        assert_eq!(i.on_key(&shifted), InputEvent::None, "no follow-up is offered");
    }

    #[test]
    fn long_text_scrolls_with_the_cursor() {
        let long: String = ('a'..='z').cycle().take(100).collect::<String>() + "END";
        let mut i = Input::new("Find", "find").value(&long);
        assert!(draw(&i, 80, 24).contains("END"));
        press(&mut i, KeyCode::Home);
        let screen = draw(&i, 80, 24);
        assert!(screen.contains("▸ abc") && !screen.contains("END"), "{screen}");
    }

    #[test]
    fn the_field_and_the_keys_stay_on_the_smallest_screen() {
        let i = Input::new("Erase ember?", "erase")
            .body("A long explanation of what is lost. ".repeat(20))
            .value("emb")
            .danger();
        let screen = draw(&i, layout::MIN_WIDTH, layout::MIN_HEIGHT);
        assert!(
            screen.contains("▸ emb") && screen.contains(" Enter  Erase   Esc Cancel"),
            "{screen}"
        );
        draw(&i, 10, 4);
        draw(&i, 1, 1);
    }
}
