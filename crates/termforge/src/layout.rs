//! Screen layout: the fixed frame every app uses, and helpers for popups.

use ratatui::layout::{Constraint, Layout, Rect};

/// Below this the app shows the "terminal too small" screen instead of its UI.
pub const MIN_WIDTH: u16 = 60;
pub const MIN_HEIGHT: u16 = 16;

/// The three fixed regions: header (1 row), body, footer (1 row).
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub header: Rect,
    pub body: Rect,
    pub footer: Rect,
}

pub fn frame(area: Rect) -> Frame {
    let [header, body, footer] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0), Constraint::Length(1)]).areas(area);
    Frame { header, body, footer }
}

pub fn too_small(area: Rect, min_w: u16, min_h: u16) -> bool {
    area.width < min_w || area.height < min_h
}

/// A rect of at most `w` x `h`, centered in `area`.
pub fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect {
        x: area.x + (area.width - w) / 2,
        y: area.y + (area.height - h) / 2,
        width: w,
        height: h,
    }
}

/// A rect of `pct_w`% x `pct_h`% of `area`, centered, for large overlays like help.
pub fn centered_pct(area: Rect, pct_w: u16, pct_h: u16) -> Rect {
    centered(area, area.width * pct_w / 100, area.height * pct_h / 100)
}
