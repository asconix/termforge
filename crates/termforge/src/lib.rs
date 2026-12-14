//! termforge: one look and one set of keys for every Ratatui app.
//!
//! - [`Theme`]: Kvile colors as semantic roles, in truecolor, ANSI or no color.
//! - [`keys`]: the standard key map and help sections.
//! - [`widgets`]: the shared chrome (header, footer, help, dialogs, toasts, states).
//! - [`symbols`]: the shared glyphs.
//!
//! The rules behind all of this are in `docs/` at the repo root.

pub mod keys;
pub mod layout;
pub mod palette;
pub mod symbols;
pub mod theme;
pub mod widgets;

pub use theme::{ColorDepth, Level, Theme, Variant};
