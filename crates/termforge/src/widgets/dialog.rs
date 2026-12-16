use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::{Alignment, Rect},
    text::{Line, Span},
    widgets::{Clear, Paragraph},
};

use crate::{
    Level, Theme, keyboard,
    keys::{Binding, Chord, Notation},
    layout,
    preflight::wrap,
    symbols,
    widgets::{
        chrome::hint_spans,
        overlay::{ellipsize, popup_block},
    },
};

/// What a key did to a [`Dialog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogEvent {
    /// The dialog stays open.
    None,
    /// `Esc` or the cancel button: close it, do nothing.
    Cancel,
    /// Close it and do the action.
    Primary,
    /// Close it, do the action and then the follow-up the button names.
    Extended,
}

#[derive(Debug, Clone)]
struct Button {
    event: DialogEvent,
    label: String,
    /// Why it can't be pressed now.
    disabled: Option<String>,
}

/// A question with named buttons: cancel, the action, and optionally the
/// action with a follow-up ("Connect & Open").
///
/// `Tab`, `Shift+Tab` and the arrows move between the buttons, `Enter`
/// presses the marked one. The action is marked at first, or cancel if it is
/// [destructive](Dialog::danger). Every button is reachable this way in every
/// terminal; `Shift+Enter` (or `o`) presses the follow-up directly, `y` the
/// action, `Esc` and `n` cancel.
///
/// Keep an `Option<Dialog>` in the app state; while it is there it takes every
/// key after force quit.
#[derive(Debug, Clone)]
pub struct Dialog {
    title: String,
    body: String,
    danger: bool,
    buttons: Vec<Button>,
    focus: usize,
}

impl Dialog {
    /// `title` is the question or what is missing, `action` names what
    /// happens ("Delete", not "Yes").
    pub fn new(title: impl Into<String>, action: impl Into<String>) -> Self {
        let button = |event, label| Button {
            event,
            label,
            disabled: None,
        };
        Dialog {
            title: title.into(),
            body: String::new(),
            danger: false,
            buttons: vec![
                button(DialogEvent::Cancel, "Cancel".into()),
                button(DialogEvent::Primary, action.into()),
            ],
            focus: 1,
        }
    }

    /// What happens, and what is lost. `\n` starts a new line.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }

    /// Adds the action with a follow-up. The label names both.
    pub fn extended(mut self, label: impl Into<String>) -> Self {
        self.buttons.push(Button {
            event: DialogEvent::Extended,
            label: label.into(),
            disabled: None,
        });
        self
    }

    /// Another name for cancel, such as "Close" when there is nothing to undo.
    pub fn cancel(mut self, label: impl Into<String>) -> Self {
        self.buttons[0].label = label.into();
        self
    }

    /// Destructive or irreversible: the error color, and cancel is marked.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self.focus = 0;
        self
    }

    /// The button can't be pressed now; the dialog says why.
    pub fn disable(mut self, button: DialogEvent, why: impl Into<String>) -> Self {
        if let Some(b) = self
            .buttons
            .iter_mut()
            .find(|b| b.event == button && b.event != DialogEvent::Cancel)
        {
            b.disabled = Some(why.into());
        }
        if self.buttons[self.focus].disabled.is_some() {
            self.focus = 0;
        }
        self
    }

    fn step(&mut self, by: usize) {
        let n = self.buttons.len();
        loop {
            self.focus = (self.focus + by) % n;
            if self.buttons[self.focus].disabled.is_none() {
                return;
            }
        }
    }

    fn press(&self, event: DialogEvent) -> DialogEvent {
        match self.buttons.iter().find(|b| b.event == event) {
            Some(b) if b.disabled.is_none() => event,
            _ => DialogEvent::None,
        }
    }

    pub fn on_key(&mut self, key: &KeyEvent) -> DialogEvent {
        let back = self.buttons.len() - 1;
        let moved = match key.code {
            KeyCode::BackTab | KeyCode::Left => back,
            KeyCode::Tab if key.modifiers.contains(KeyModifiers::SHIFT) => back,
            KeyCode::Tab | KeyCode::Right => 1,
            _ => 0,
        };
        if moved > 0 {
            self.step(moved);
            return DialogEvent::None;
        }
        // A held key must not answer, least of all the one that opened this.
        if key.kind != KeyEventKind::Press {
            return DialogEvent::None;
        }
        match key.code {
            KeyCode::Esc => DialogEvent::Cancel,
            KeyCode::Enter if key.modifiers == KeyModifiers::SHIFT => self.press(DialogEvent::Extended),
            KeyCode::Enter if key.modifiers.is_empty() => self.press(self.buttons[self.focus].event),
            KeyCode::Char(c) if (key.modifiers - KeyModifiers::SHIFT).is_empty() => match c.to_ascii_lowercase() {
                'n' => DialogEvent::Cancel,
                'y' => self.press(DialogEvent::Primary),
                'o' => self.press(DialogEvent::Extended),
                _ => DialogEvent::None,
            },
            _ => DialogEvent::None,
        }
    }

    /// The keys under the buttons, only those this terminal can send.
    fn hints(&self) -> Vec<Binding> {
        let mut hints = vec![
            Binding::owned("Esc", self.buttons[0].label.clone()),
            Binding::new("Enter", "press"),
        ];
        if self.press(DialogEvent::Extended) == DialogEvent::Extended {
            let key = if keyboard::enhanced() {
                Chord::new(KeyCode::Enter, KeyModifiers::SHIFT).label(Notation::current())
            } else {
                "o".into()
            };
            hints.insert(2, Binding::owned(key, self.buttons[2].label.clone()));
        }
        hints.push(Binding::new("Tab", "next"));
        hints
    }

    /// Draws it in the middle of `area` (the whole screen).
    pub fn render(&self, f: &mut Frame, area: Rect, theme: &Theme) {
        const CHROME_W: u16 = 6; // borders + 2 columns padding each side
        const CHROME_H: u16 = 4; // borders + 1 row padding top and bottom
        const GAP: usize = 2;
        let width = |b: &Button| Span::raw(b.label.as_str()).width() + 4;
        let row_w = self.buttons.iter().map(width).sum::<usize>() + GAP * (self.buttons.len() - 1);
        let mut hints = self.hints();
        let content_w = row_w.max(Line::from(hint_spans(theme, &hints)).width());
        let w = (content_w as u16 + CHROME_W)
            .clamp(52, 64)
            .min(area.width.saturating_sub(4));
        let text_w = w.saturating_sub(CHROME_W) as usize;

        let mut text: Vec<Line> = Vec::new();
        for paragraph in self.body.split('\n').filter(|_| !self.body.is_empty()) {
            if paragraph.trim().is_empty() {
                text.push(Line::raw(""));
            }
            let rows = wrap(paragraph, text_w);
            text.extend(rows.iter().map(|r| Line::styled(ellipsize(r, text_w), theme.text())));
        }
        for b in &self.buttons {
            if let Some(why) = &b.disabled {
                let rows = wrap(&format!("{} {}: {why}", symbols::WARN, b.label), text_w);
                text.extend(rows.into_iter().map(|r| Line::styled(r, theme.status(Level::Warn))));
            }
        }

        let level = if self.danger { Level::Err } else { Level::Info };
        let button = |i: usize, b: &Button| {
            let label = ellipsize(&b.label, text_w.saturating_sub(4));
            if i == self.focus {
                // The mark shows the focus without color too.
                Span::styled(format!("[{}{label} ]", symbols::CURSOR), theme.badge(level))
            } else if b.disabled.is_some() {
                Span::styled(format!("[ {label} ]"), theme.dim())
            } else {
                Span::styled(format!("[ {label} ]"), theme.text())
            }
        };
        let buttons = self.buttons.iter().enumerate().map(|(i, b)| button(i, b));
        let mut foot: Vec<Line> = if row_w <= text_w {
            let mut spans = Vec::new();
            for b in buttons {
                if !spans.is_empty() {
                    spans.push(Span::raw(" ".repeat(GAP)));
                }
                spans.push(b);
            }
            vec![Line::from(spans)]
        } else {
            buttons.map(Line::from).collect()
        };
        foot.push(Line::raw(""));
        // Whole hints only: a cut key would name another one. What the
        // buttons show anyway goes first.
        for what in ["next", "press"] {
            if Line::from(hint_spans(theme, &hints)).width() > text_w {
                hints.retain(|h| h.desc != what);
            }
        }
        foot.push(Line::from(hint_spans(theme, &hints)).alignment(Alignment::Right));

        let foot_h = foot.len() as u16;
        let h = text.len() as u16 + 1 + foot_h + CHROME_H;
        let r = layout::centered(area, w, h);
        f.render_widget(Clear, r);
        let accent = if self.danger { theme.err } else { theme.accent };
        let block = popup_block(theme, &self.title, accent);
        let inner = block.inner(r);
        f.render_widget(block, r);
        // On a short screen the text is cut, not the buttons.
        let foot_h = foot_h.min(inner.height);
        let body = Rect {
            height: inner.height - foot_h,
            ..inner
        };
        let last = Rect {
            y: inner.y + body.height,
            height: foot_h,
            ..inner
        };
        f.render_widget(Paragraph::new(text), body);
        f.render_widget(Paragraph::new(foot), last);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn draw(d: &Dialog, w: u16, h: u16) -> String {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| d.render(f, f.area(), &Theme::default())).unwrap();
        let b = t.backend().buffer();
        let rows: Vec<String> = (0..h).map(|y| (0..w).map(|x| b[(x, y)].symbol()).collect()).collect();
        rows.join("\n")
    }

    fn press(d: &mut Dialog, code: KeyCode) -> DialogEvent {
        d.on_key(&KeyEvent::from(code))
    }

    fn shift_enter(d: &mut Dialog) -> DialogEvent {
        d.on_key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT))
    }

    fn vpn() -> Dialog {
        Dialog::new("Connect to VPN", "Connect")
            .body("Connect to this VPN profile?")
            .extended("Connect & Open")
    }

    #[test]
    fn every_button_is_reached_with_tab_and_enter() {
        let mut d = vpn();
        assert_eq!(press(&mut d, KeyCode::Enter), DialogEvent::Primary);
        press(&mut d, KeyCode::Tab);
        assert!(draw(&d, 80, 24).contains("[ Cancel ]  [ Connect ]  [▸Connect & Open ]"));
        assert_eq!(press(&mut d, KeyCode::Enter), DialogEvent::Extended);
        press(&mut d, KeyCode::Tab);
        assert_eq!(press(&mut d, KeyCode::Enter), DialogEvent::Cancel);
        press(&mut d, KeyCode::BackTab);
        assert_eq!(press(&mut d, KeyCode::Enter), DialogEvent::Extended);
    }

    #[test]
    fn shortcuts_press_what_is_offered_only() {
        let mut d = vpn();
        assert_eq!(shift_enter(&mut d), DialogEvent::Extended);
        assert_eq!(press(&mut d, KeyCode::Char('o')), DialogEvent::Extended);
        assert_eq!(press(&mut d, KeyCode::Char('y')), DialogEvent::Primary);
        assert_eq!(press(&mut d, KeyCode::Esc), DialogEvent::Cancel);
        let mut plain = Dialog::new("Apply changes?", "Apply");
        assert_eq!(shift_enter(&mut plain), DialogEvent::None);
        assert_eq!(press(&mut plain, KeyCode::Char('o')), DialogEvent::None);
        assert_eq!(press(&mut plain, KeyCode::Char('q')), DialogEvent::None);
        let ctrl_y = KeyEvent::new(KeyCode::Char('y'), KeyModifiers::CONTROL);
        assert_eq!(plain.on_key(&ctrl_y), DialogEvent::None);
    }

    #[test]
    fn a_destructive_one_starts_on_cancel_and_a_held_key_answers_nothing() {
        let mut d = Dialog::new("Delete?", "Delete").danger();
        assert_eq!(press(&mut d, KeyCode::Enter), DialogEvent::Cancel);
        press(&mut d, KeyCode::Right);
        let held = KeyEvent::new_with_kind(KeyCode::Enter, KeyModifiers::NONE, KeyEventKind::Repeat);
        assert_eq!(d.on_key(&held), DialogEvent::None);
        assert_eq!(press(&mut d, KeyCode::Enter), DialogEvent::Primary);
    }

    #[test]
    fn a_disabled_button_says_why_and_no_key_presses_it() {
        let mut d = vpn().disable(DialogEvent::Extended, "no page is set");
        let screen = draw(&d, 80, 24);
        assert!(screen.contains("▲ Connect & Open: no page is set"), "{screen}");
        assert_eq!(shift_enter(&mut d), DialogEvent::None);
        assert_eq!(press(&mut d, KeyCode::Char('o')), DialogEvent::None);
        press(&mut d, KeyCode::Tab);
        assert_eq!(press(&mut d, KeyCode::Enter), DialogEvent::Cancel, "skipped");
    }

    #[test]
    fn shows_the_fallback_key_and_fits_the_smallest_screen() {
        let screen = draw(&vpn(), 80, 24);
        assert!(screen.contains("Esc Cancel  Enter Press  o Connect & Open"), "{screen}");
        let long = vpn().body("A long explanation of what happens. ".repeat(20));
        let screen = draw(&long, layout::MIN_WIDTH, layout::MIN_HEIGHT);
        assert!(
            screen.contains("[▸Connect ]") && screen.contains("Esc Cancel"),
            "{screen}"
        );
        let screen = draw(&vpn(), 36, 20);
        assert!(screen.contains("[ Connect & Open ]"), "stacked\n{screen}");
        draw(&vpn(), 10, 4);
        draw(&vpn(), 1, 1);
    }
}
