//! Telling `Shift+Enter` and `Ctrl+Enter` from `Enter`.
//!
//! Most terminals send the same byte for all three. Those with the Kitty
//! keyboard protocol tell them apart once asked. [`Keyboard::enable`] asks;
//! the key labels then show what this terminal can really send.

use std::{
    io,
    sync::{
        Once,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

use ratatui::crossterm::{
    event::{KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags},
    execute, terminal,
};

use crate::keys::Chord;

static ENHANCED: AtomicBool = AtomicBool::new(false);

/// Whether the terminal tells modified Enter apart now.
pub fn enhanced() -> bool {
    ENHANCED.load(Relaxed)
}

pub(crate) fn can_send(key: &Chord) -> bool {
    enhanced() || !key.needs_enhanced()
}

/// The keyboard protocol, on until this is dropped.
///
/// Create it right after `ratatui::init()` and drop it before
/// `ratatui::restore()`: terminals keep the setting per screen, so it has to
/// be undone on the alternate screen. A panic undoes it too.
#[derive(Debug)]
#[must_use = "dropping it turns the protocol off"]
pub struct Keyboard(());

impl Keyboard {
    /// Asks the terminal, and turns the protocol on if it has it. Where it
    /// doesn't (or there is no answer) nothing changes and the fallback keys
    /// apply. `TERMFORGE_KEYBOARD=legacy` never asks.
    pub fn enable() -> Self {
        let legacy = std::env::var("TERMFORGE_KEYBOARD").is_ok_and(|v| v == "legacy");
        if !legacy && terminal::supports_keyboard_enhancement().unwrap_or(false) && push().is_ok() {
            static HOOK: Once = Once::new();
            HOOK.call_once(|| {
                // ratatui's hook leaves the alternate screen, so go first.
                let next = std::panic::take_hook();
                std::panic::set_hook(Box::new(move |info| {
                    off();
                    next(info);
                }));
            });
        }
        Keyboard(())
    }
}

impl Drop for Keyboard {
    fn drop(&mut self) {
        off();
    }
}

fn push() -> io::Result<()> {
    // Enough for modified Enter. Reporting every key as an escape code would
    // also turn plain typing into codes, for nothing termforge needs.
    let flags = KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES;
    execute!(io::stdout(), PushKeyboardEnhancementFlags(flags))?;
    ENHANCED.store(true, Relaxed);
    Ok(())
}

fn off() {
    if ENHANCED.swap(false, Relaxed) {
        let _ = execute!(io::stdout(), PopKeyboardEnhancementFlags);
    }
}

/// Turns it off while another program has the terminal. Call on the
/// alternate screen; the result says whether to [`resume`].
pub(crate) fn suspend() -> bool {
    let on = enhanced();
    off();
    on
}

pub(crate) fn resume(was_on: bool) -> io::Result<()> {
    if was_on { push() } else { Ok(()) }
}
