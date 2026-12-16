//! Shared chrome and components. Each is a render function taking the [`Theme`]
//! so apps can't drift in spacing, borders or colors.
//!
//! [`Theme`]: crate::Theme

mod chrome;
mod dialog;
mod input;
pub(crate) mod overlay;
mod state;
mod status;

pub use chrome::{footer, header, hint_spans, panel, panel_dense, scrollbar, search_bar, too_small};
pub use dialog::{Dialog, DialogEvent};
pub use input::{Input, InputEvent};
pub use overlay::{Help, Toast};
pub use state::{empty, error, loading};
pub use status::StatusLine;
