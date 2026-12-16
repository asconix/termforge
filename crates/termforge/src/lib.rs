//! termforge: one look and one set of keys for every Ratatui app.
//!
//! - [`Theme`]: Kvile colors as semantic roles, in truecolor, ANSI or no color.
//! - [`keys`]: actions, the keymap registry, the standard keys.
//! - [`keyboard`]: telling Shift+Enter from Enter where the terminal can.
//! - [`widgets`]: the shared chrome (header, footer, help, dialogs, toasts, states).
//! - [`preflight`]: the prerequisites check at start.
//! - [`clipboard`]: copy to the system clipboard.
//! - [`symbols`]: the shared glyphs.
//!
//! The rules behind all of this are in `docs/` at the repo root.

pub mod clipboard;
pub mod keyboard;
pub mod keys;
pub mod layout;
pub mod palette;
pub mod preflight;
pub mod symbols;
pub mod theme;
pub mod widgets;

pub use theme::{ColorDepth, Level, Theme, Variant};
