//! What a panel shows when it has no data to show. Every panel has all three.

use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    text::Line,
    widgets::Paragraph,
};

use crate::{Level, Theme, layout, symbols};

fn centered_lines(f: &mut Frame, area: Rect, lines: Vec<Line>) {
    let r = layout::centered(area, area.width, lines.len() as u16);
    f.render_widget(Paragraph::new(lines).alignment(Alignment::Center), r);
}

/// Nothing here yet. Say what would be here and how to get it.
pub fn empty(f: &mut Frame, area: Rect, theme: &Theme, what: &str, how: &str) {
    centered_lines(
        f,
        area,
        vec![
            Line::styled(what.to_string(), theme.muted()),
            Line::styled(how.to_string(), theme.dim()),
        ],
    );
}

/// Waiting for data. Pass a tick that advances every ~80 ms.
pub fn loading(f: &mut Frame, area: Rect, theme: &Theme, tick: u64, what: &str) {
    centered_lines(
        f,
        area,
        vec![Line::from(vec![
            ratatui::text::Span::styled(
                format!("{} ", symbols::spinner(tick)),
                ratatui::style::Style::new().fg(theme.accent),
            ),
            ratatui::text::Span::styled(what.to_string(), theme.muted()),
        ])],
    );
}

/// Failed to load. Say what failed, why, and which key retries.
pub fn error(f: &mut Frame, area: Rect, theme: &Theme, what: &str, why: &str, retry: &str) {
    centered_lines(
        f,
        area,
        vec![
            Line::styled(format!("{} {what}", symbols::ERR), theme.status(Level::Err)),
            Line::styled(why.to_string(), theme.muted()),
            Line::raw(""),
            Line::styled(retry.to_string(), theme.dim()),
        ],
    );
}
