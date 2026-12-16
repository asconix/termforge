use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Padding, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState},
};

use crate::{
    Theme,
    keys::{Binding, Hints, standard},
    layout, symbols,
};

/// A bordered panel. Rounded corners, one column of padding, title on the top left.
/// The focused panel gets an accent border and title; there is only ever one.
pub fn panel(theme: &Theme, title: &str, focused: bool) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme.border(focused))
        .title(Span::styled(format!(" {title} "), theme.panel_title(focused)))
        .padding(Padding::horizontal(1))
        .style(Style::new().bg(theme.bg).fg(theme.fg))
}

/// A panel without the column of padding, for dense data (wide tables, bars)
/// that must fit 80 columns. Use [`panel`] unless a column really matters.
pub fn panel_dense(theme: &Theme, title: &str, focused: bool) -> Block<'static> {
    panel(theme, title, focused).padding(Padding::ZERO)
}

/// Header bar: app name, views (numbered, so `1`-`9` is discoverable), and a
/// right-aligned status line (connection, mode, theme).
pub fn header(f: &mut Frame, area: Rect, theme: &Theme, app: &str, views: &[&str], active: usize, right: Line) {
    f.render_widget(Block::new().style(theme.bar()), area);
    let right_w = right.width() as u16 + 1;
    let room = area.width.saturating_sub(right_w + 1) as usize;
    // Full names when they fit; otherwise only the active view keeps its name.
    let tabs = |compact: bool| {
        let mut spans = vec![
            Span::styled(format!(" {app} "), theme.title()),
            Span::styled("│ ", theme.dim()),
        ];
        for (i, v) in views.iter().enumerate() {
            let (style, label) = if i == active {
                (theme.tab_active(), format!("{} {v}", i + 1))
            } else if compact {
                (theme.tab_inactive(), format!("{}", i + 1))
            } else {
                (theme.tab_inactive(), format!("{} {v}", i + 1))
            };
            spans.push(Span::styled(label, style));
            spans.push(Span::raw(if compact { " " } else { "  " }));
        }
        Line::from(spans)
    };
    let mut line = tabs(false);
    if line.width() > room {
        line = tabs(true);
    }
    // The views come first: when even their numbers don't fit beside the
    // status, the status gives way.
    let show_right = line.width() <= room;
    f.render_widget(
        Paragraph::new(line),
        Rect {
            width: if show_right { room as u16 } else { area.width },
            ..area
        },
    );
    if show_right {
        f.render_widget(
            Paragraph::new(right.alignment(Alignment::Right)),
            Rect {
                width: area.width.saturating_sub(1),
                ..area
            },
        );
    }
}

/// Footer hints that fit in `width` columns; the rest are dropped from the end,
/// so put the most important hint first.
fn fitting(hints: &[Binding], width: usize) -> &[Binding] {
    let mut used = 0;
    for (i, b) in hints.iter().enumerate() {
        used += b.keys.chars().count() + b.desc.chars().count() + 3;
        if used > width {
            return &hints[..i];
        }
    }
    hints
}

/// `Key Label` pairs, joined by two spaces.
pub fn hint_spans<'a>(theme: &Theme, hints: &[Binding]) -> Vec<Span<'a>> {
    let mut spans = Vec::new();
    for (i, b) in hints.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled(b.keys.to_string(), theme.key()));
        spans.push(Span::styled(format!(" {}", b.label()), theme.muted()));
    }
    spans
}

/// Footer bar: up to ~6 hints for the focused view on the left, help and quit
/// on the right. The right part never changes, so it's where people look.
/// An app that runs tasks draws a [`StatusLine`](super::StatusLine) instead.
///
/// `hints` are from [`Keymap::hints`](crate::keys::Keymap::hints), or written
/// out (`&[Binding]`), with the standard help and quit keys.
pub fn footer<'a>(f: &mut Frame, area: Rect, theme: &Theme, hints: impl Into<Hints<'a>>) {
    let hints = hints.into();
    let mut left = vec![Span::raw(" ")];
    left.extend(hint_spans(theme, fitting(&hints.left, footer_room(area, &hints))));
    footer_bar(f, area, theme, Line::from(left), &hints);
}

fn right_hints(hints: &Hints) -> Vec<Binding> {
    if hints.right.is_empty() {
        standard().hints(&[]).right
    } else {
        hints.right.clone()
    }
}

/// Columns on the left of the footer, beside help and quit.
pub(crate) fn footer_room(area: Rect, hints: &Hints) -> usize {
    let right: usize = right_hints(hints)
        .iter()
        .map(|b| b.keys.chars().count() + b.desc.chars().count() + 3)
        .sum();
    (area.width as usize).saturating_sub(right + 2)
}

/// The footer with `left` on it, at most [`footer_room`] columns.
pub(crate) fn footer_bar(f: &mut Frame, area: Rect, theme: &Theme, left: Line, hints: &Hints) {
    f.render_widget(Block::new().style(theme.bar()), area);
    f.render_widget(Paragraph::new(left), area);
    let right = hint_spans(theme, &right_hints(hints));
    let right = Line::from(right).alignment(Alignment::Right);
    f.render_widget(
        Paragraph::new(right),
        Rect {
            width: area.width.saturating_sub(1),
            ..area
        },
    );
}

/// Search input, shown in place of the footer while `/` is active.
pub fn search_bar(f: &mut Frame, area: Rect, theme: &Theme, query: &str, matches: Option<(usize, usize)>) {
    f.render_widget(Block::new().style(theme.bar()), area);
    let mut spans = vec![
        Span::styled(" /", theme.key()),
        Span::styled(query.to_string(), theme.text()),
        Span::styled("█", Style::new().fg(theme.accent)),
    ];
    if let Some((cur, total)) = matches {
        let s = if total == 0 {
            "no matches".to_string()
        } else {
            format!("{cur}/{total}")
        };
        spans.push(Span::styled(format!("  {s}"), theme.muted()));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
    let right = hint_spans(theme, &[Binding::new("Enter", "keep"), Binding::new("Esc", "clear")]);
    f.render_widget(
        Paragraph::new(Line::from(right).alignment(Alignment::Right)),
        Rect {
            width: area.width.saturating_sub(1),
            ..area
        },
    );
}

/// Shown instead of the app when the terminal is below the minimum size.
pub fn too_small(f: &mut Frame, area: Rect, theme: &Theme, min_w: u16, min_h: u16) {
    f.render_widget(Block::new().style(theme.base()), area);
    let lines = vec![
        Line::styled(
            format!("{} Terminal too small", symbols::WARN),
            theme.status(crate::Level::Warn),
        ),
        Line::styled(
            format!("{}x{}, needs {min_w}x{min_h}", area.width, area.height),
            theme.muted(),
        ),
    ];
    let r = layout::centered(area, area.width, 2);
    f.render_widget(Paragraph::new(lines).alignment(Alignment::Center), r);
}

/// Vertical scrollbar on the right border of a panel. Draws nothing when all
/// `total` rows fit in `viewport`: a scrollbar always means there is more.
pub fn scrollbar(f: &mut Frame, area: Rect, theme: &Theme, total: usize, viewport: usize, position: usize) {
    if total <= viewport {
        return;
    }
    let mut state = ScrollbarState::new(total).position(position);
    let bar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(None)
        .end_symbol(None)
        .track_symbol(Some("│"))
        .track_style(Style::new().fg(theme.border))
        .thumb_symbol("┃")
        .thumb_style(Style::new().fg(theme.muted));
    f.render_stateful_widget(
        bar,
        area.inner(ratatui::layout::Margin {
            horizontal: 0,
            vertical: 1,
        }),
        &mut state,
    );
}
