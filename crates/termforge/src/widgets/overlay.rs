use std::time::{Duration, Instant};

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Padding, Paragraph, Wrap},
};

use crate::{
    Level, Theme,
    keys::{STANDARD_HELP, Section},
    layout,
};

fn popup_block<'a>(theme: &Theme, title: &'a str, accent: ratatui::style::Color) -> Block<'a> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(accent))
        .title(Span::styled(format!(" {title} "), Style::new().fg(accent).bold()))
        .padding(Padding::new(2, 2, 1, 1))
        .style(theme.popup())
}

/// The help overlay. The app's own sections first, then the standard ones.
/// Two columns when wide enough. `?` or `Esc` closes it.
pub fn help(f: &mut Frame, area: Rect, theme: &Theme, app_sections: &[Section]) {
    let sections: Vec<&Section> = app_sections.iter().chain(STANDARD_HELP.iter()).collect();
    let key_w = sections
        .iter()
        .flat_map(|s| s.bindings)
        .map(|b| b.keys.chars().count())
        .max()
        .unwrap_or(4)
        + 2;
    let render = |secs: &[&Section], desc_max: usize| -> Vec<Line<'static>> {
        let mut lines = Vec::new();
        for s in secs {
            if !lines.is_empty() {
                lines.push(Line::raw(""));
            }
            lines.push(Line::styled(s.title.to_string(), theme.header()));
            for b in s.bindings {
                lines.push(Line::from(vec![
                    Span::styled(format!("{:<key_w$}", b.keys), theme.key()),
                    Span::styled(ellipsize(b.desc, desc_max), theme.text()),
                ]));
            }
        }
        lines
    };

    // Sized to its content, not to the screen.
    const GAP: u16 = 4;
    const CHROME_W: u16 = 6; // borders + 2 columns padding each side
    const CHROME_H: u16 = 4; // borders + 1 row padding top and bottom
    let desc_w = sections
        .iter()
        .flat_map(|s| s.bindings)
        .map(|b| b.desc.chars().count())
        .max()
        .unwrap_or(0);
    let section_h = |s: &&Section| s.bindings.len() + 2;
    let total_h: usize = sections.iter().map(section_h).sum::<usize>().saturating_sub(1);

    // One column if it fits the height, else two. Two columns share the width
    // and cut long descriptions with an ellipsis rather than spill out.
    let max_w = area.width.saturating_sub(2);
    let two_cols = total_h as u16 + CHROME_H > area.height.saturating_sub(2)
        || area.width >= 2 * (key_w + desc_w) as u16 + GAP + CHROME_W;
    let col_w = if two_cols {
        ((key_w + desc_w) as u16).min(max_w.saturating_sub(GAP + CHROME_W) / 2)
    } else {
        ((key_w + desc_w) as u16).min(max_w.saturating_sub(CHROME_W))
    };
    let desc_max = (col_w as usize).saturating_sub(key_w);
    let (split, lines_h) = if two_cols {
        let mut best = (sections.len(), total_h);
        let mut acc = 0;
        for (i, s) in sections.iter().enumerate() {
            acc += section_h(s);
            let h = (acc - 1).max(total_h.saturating_sub(acc));
            if h < best.1 {
                best = (i + 1, h);
            }
        }
        best
    } else {
        (sections.len(), total_h)
    };
    let w = if two_cols { 2 * col_w + GAP } else { col_w } + CHROME_W;
    let r = layout::centered(area, w, lines_h as u16 + CHROME_H);
    f.render_widget(Clear, r);
    let block = popup_block(theme, "Help", theme.accent_alt)
        .title_bottom(Line::styled(" ? or Esc to close ", theme.dim()).alignment(Alignment::Right));
    let inner = block.inner(r);
    f.render_widget(block, r);

    if two_cols {
        let [a, b] = Layout::horizontal([Constraint::Length(col_w), Constraint::Length(col_w)])
            .spacing(GAP)
            .areas(inner);
        f.render_widget(Paragraph::new(render(&sections[..split], desc_max)), a);
        f.render_widget(Paragraph::new(render(&sections[split..], desc_max)), b);
    } else {
        f.render_widget(Paragraph::new(render(&sections, desc_max)), inner);
    }
}

fn ellipsize(s: &str, max: usize) -> String {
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
