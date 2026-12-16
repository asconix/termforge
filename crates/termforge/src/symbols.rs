//! The one set of glyphs every app uses. All are in JetBrains Mono and the
//! common system monospace fonts; no Nerd Font is required.

pub const OK: &str = "✓";
pub const ERR: &str = "✗";
pub const WARN: &str = "▲";
pub const INFO: &str = "●";

/// Running, connected, on.
pub const ON: &str = "●";
/// Stopped, disconnected, off.
pub const OFF: &str = "○";
/// Paused.
pub const PAUSED: &str = "⏸";

/// Prefix of the selected row.
pub const CURSOR: &str = "▸";
/// Checkbox states for multi-select.
pub const CHECKED: &str = "[x]";
pub const UNCHECKED: &str = "[ ]";
/// Tree nodes.
pub const EXPANDED: &str = "▾";
pub const COLLAPSED: &str = "▸";

pub const SORT_ASC: &str = "▲";
pub const SORT_DESC: &str = "▼";
pub const ELLIPSIS: &str = "…";
/// Separates items in bars: `natt · ansi · 12 items`.
pub const SEP: &str = "·";
pub const ARROW: &str = "→";

/// Runs a command. Always followed by the word: `▶ run`.
pub const RUN: &str = "▶";
/// Copies to the clipboard. The one glyph JetBrains Mono lacks (terminals take
/// it from a system font), so always followed by the word: `⧉ copy`.
pub const COPY: &str = "⧉";

/// Braille spinner frames, one per tick (~80 ms).
pub const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub fn spinner(tick: u64) -> &'static str {
    SPINNER[(tick % SPINNER.len() as u64) as usize]
}
