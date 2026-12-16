use std::cell::Cell;
use std::time::{Duration, Instant};

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Padding, Paragraph, Wrap},
};

use ratatui::crossterm::event::KeyEvent;

use crate::{
    Level, Theme,
    keys::{self, Action, STANDARD_HELP, Section},
    layout,
};

pub(crate) fn popup_block<'a>(theme: &Theme, title: &'a str, accent: ratatui::style::Color) -> Block<'a> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(accent))
        .title(Span::styled(format!(" {title} "), Style::new().fg(accent).bold()))
        .padding(Padding::new(2, 2, 1, 1))
        .style(theme.popup())
}

/// The help overlay: the app's own sections first, then the standard ones.
///
/// Keep one in the app state. While it is open it takes every key
/// ([`Help::on_key`]): `?`, `Esc` and `q` close it, the movement keys scroll
/// it when it is taller than the screen.
#[derive(Debug, Default)]
pub struct Help {
    pub open: bool,
    scroll: u16,
    /// How far it can scroll, as last drawn.
    max_scroll: Cell<u16>,
}

impl Help {
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.scroll = 0;
    }

    /// Handles a key while open (call it before any other key handling).
    pub fn on_key(&mut self, key: &KeyEvent) {
        let max = self.max_scroll.get();
        match keys::action(key) {
            Some(Action::Help | Action::Back | Action::Quit) => self.toggle(),
            Some(Action::Down) => self.scroll = (self.scroll + 1).min(max),
            Some(Action::Up) => self.scroll = self.scroll.saturating_sub(1),
            Some(Action::HalfPageDown | Action::PageDown | Action::Toggle) => self.scroll = (self.scroll + 10).min(max),
            Some(Action::HalfPageUp | Action::PageUp) => self.scroll = self.scroll.saturating_sub(10),
            Some(Action::Top) => self.scroll = 0,
            Some(Action::Bottom) => self.scroll = max,
            _ => {}
        }
    }

    /// Draws it over `area` (the whole screen) when open. Sized to its content,
    /// two columns when one would be too tall.
    pub fn render(&self, f: &mut Frame, area: Rect, theme: &Theme, app_sections: &[Section]) {
        if !self.open {
            return;
        }
        const GAP: u16 = 4;
        const CHROME_W: u16 = 6; // borders + 2 columns padding each side
        const CHROME_H: u16 = 4; // borders + 1 row padding top and bottom
        let sections: Vec<&Section> = app_sections.iter().chain(STANDARD_HELP.iter()).collect();
        let section_h = |s: &&Section| s.bindings.len() + 2;
        let height = |secs: &[&Section]| secs.iter().map(section_h).sum::<usize>().saturating_sub(1);
        let widths = |secs: &[&Section]| {
            let all = || secs.iter().flat_map(|s| s.bindings);
            let key_w = all().map(|b| b.keys.chars().count()).max().unwrap_or(0) + 2;
            let desc_w = all().map(|b| b.desc.chars().count()).max().unwrap_or(0);
            (key_w, desc_w)
        };
        let total_h = height(&sections);
        let (kw, dw) = widths(&sections);

        let room_h = area.height.saturating_sub(2 + CHROME_H) as usize;
        let max_w = area.width.saturating_sub(2);
        let two_cols = total_h > room_h || max_w >= 2 * (kw + dw) as u16 + GAP + CHROME_W;
        // Split two columns where their heights are closest.
        let split = if two_cols {
            (1..sections.len())
                .min_by_key(|&i| height(&sections[..i]).max(height(&sections[i..])))
                .unwrap_or(sections.len())
        } else {
            sections.len()
        };
        let cols: Vec<&[&Section]> = if two_cols {
            vec![&sections[..split], &sections[split..]]
        } else {
            vec![&sections[..]]
        };
        let lines_h = cols.iter().map(|c| height(c)).max().unwrap_or(0);
        let gaps = GAP * (cols.len() as u16 - 1);
        let mut col_ws: Vec<(usize, usize)> = cols.iter().map(|c| widths(c)).collect();
        // Too wide: shorten the descriptions, the widest column first.
        let room_w = max_w.saturating_sub(CHROME_W + gaps) as usize;
        while col_ws.iter().map(|(k, d)| k + d).sum::<usize>() > room_w {
            let Some(widest) = col_ws.iter_mut().filter(|(_, d)| *d > 8).max_by_key(|(k, d)| k + d) else {
                break;
            };
            widest.1 -= 1;
        }
        let w = col_ws.iter().map(|(k, d)| (k + d) as u16).sum::<u16>() + gaps + CHROME_W;
        let visible = lines_h.min(room_h);
        let max_scroll = (lines_h - visible) as u16;
        self.max_scroll.set(max_scroll);
        let scroll = self.scroll.min(max_scroll);

        let r = layout::centered(area, w, visible as u16 + CHROME_H);
        f.render_widget(Clear, r);
        let mut block = popup_block(theme, "Help", theme.accent_alt)
            .title_bottom(Line::styled(" ? or Esc to close ", theme.dim()).alignment(Alignment::Right));
        if max_scroll > 0 {
            let more = match (scroll > 0, scroll < max_scroll) {
                (true, true) => " ↑↓ more ",
                (false, _) => " ↓ more (j) ",
                (true, false) => " ↑ more (k) ",
            };
            block = block.title_bottom(Line::styled(more, theme.key()).alignment(Alignment::Left));
        }
        let inner = block.inner(r);
        f.render_widget(block, r);

        let constraints = col_ws.iter().map(|(k, d)| Constraint::Length((k + d) as u16));
        let areas = Layout::horizontal(constraints).spacing(GAP).split(inner);
        for ((secs, (key_w, desc_w)), at) in cols.iter().zip(&col_ws).zip(areas.iter()) {
            let mut lines = Vec::new();
            for s in secs.iter() {
                if !lines.is_empty() {
                    lines.push(Line::raw(""));
                }
                lines.push(Line::styled(s.title.to_string(), theme.header()));
                for b in s.bindings {
                    lines.push(Line::from(vec![
                        Span::styled(format!("{:<key_w$}", b.keys), theme.key()),
                        Span::styled(ellipsize(b.desc, *desc_w), theme.text()),
                    ]));
                }
            }
            f.render_widget(Paragraph::new(lines).scroll((scroll, 0)), *at);
        }
    }
}

pub(crate) fn ellipsize(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push_str(crate::symbols::ELLIPSIS);
        out
    }
}

/// Confirmation dialog. `y`/`Enter` confirms, `n`/`Esc` cancels. Destructive
/// actions (`danger`) get the error color and name what will be lost in `body`.
pub fn confirm(f: &mut Frame, area: Rect, theme: &Theme, title: &str, body: &str, yes: &str, danger: bool) {
    let accent = if danger { theme.err } else { theme.accent };
    let w = 52.min(area.width.saturating_sub(4));
    let text_h = (body.chars().count() as u16).div_ceil(w.saturating_sub(6).max(1)) + 1;
    let r = layout::centered(area, w, text_h + 5);
    f.render_widget(Clear, r);
    let block = popup_block(theme, title, accent);
    let inner = block.inner(r);
    f.render_widget(block, r);
    let [text, _, buttons] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(1), Constraint::Length(1)]).areas(inner);
    f.render_widget(
        Paragraph::new(body.to_string())
            .style(theme.text())
            .wrap(Wrap { trim: true }),
        text,
    );
    let btn = Line::from(vec![
        Span::styled(" y ", theme.badge(if danger { Level::Err } else { Level::Info })),
        Span::styled(format!(" {yes}   "), theme.text()),
        Span::styled("n", theme.key()),
        Span::styled(" cancel", theme.muted()),
    ])
    .alignment(Alignment::Right);
    f.render_widget(Paragraph::new(btn), buttons);
}

/// A short message in the bottom right, above the footer. Disappears on its own:
/// 3 s for info and ok, 6 s for warnings and errors. Use for results of an action
/// ("Copied", "Saved"); persistent problems belong in the view itself.
#[derive(Debug, Clone)]
pub struct Toast {
    pub level: Level,
    pub text: String,
    pub since: Instant,
}

impl Toast {
    pub fn new(level: Level, text: impl Into<String>) -> Self {
        Toast {
            level,
            text: text.into(),
            since: Instant::now(),
        }
    }

    pub fn ttl(&self) -> Duration {
        match self.level {
            Level::Info | Level::Ok => Duration::from_secs(3),
            Level::Warn | Level::Err => Duration::from_secs(6),
        }
    }

    pub fn expired(&self) -> bool {
        self.since.elapsed() >= self.ttl()
    }

    /// `body` is the app body area (between header and footer).
    pub fn render(&self, f: &mut Frame, body: Rect, theme: &Theme) {
        let w = (self.text.chars().count() as u16 + 6)
            .min(body.width.saturating_sub(2))
            .max(10);
        let r = Rect {
            x: body.right().saturating_sub(w + 2),
            y: body.bottom().saturating_sub(4),
            width: w,
            height: 3,
        };
        let color = theme.level(self.level);
        f.render_widget(Clear, r);
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(color))
            .style(theme.popup());
        let line = Line::from(vec![
            Span::styled(format!(" {} ", self.level.symbol()), theme.status(self.level)),
            Span::styled(self.text.clone(), theme.text()),
        ]);
        f.render_widget(Paragraph::new(line).block(block), r);
    }
}
