//! Shared chrome and components. Each is a render function taking the [`Theme`]
//! so apps can't drift in spacing, borders or colors.
//!
//! [`Theme`]: crate::Theme

mod chrome;
pub(crate) mod overlay;
mod state;

pub use chrome::{footer, header, hint_spans, panel, panel_dense, scrollbar, search_bar, too_small};
pub use overlay::{Help, Toast, confirm};
pub use state::{empty, error, loading};
