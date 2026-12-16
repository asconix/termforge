use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
};

use crate::{
    Level, Theme,
    keys::Hints,
    symbols,
    widgets::{
        chrome::{footer, footer_bar, footer_room},
        overlay::{Toast, ellipsize},
    },
};

/// The footer row with feedback: what is running, how far it is, how it ended.
///
/// Keep one in the app state and draw it in place of [`footer`]. A message
/// takes the place of the hints on the left; help and quit stay. It only
/// reports: whatever needs an answer opens an overlay (`docs/layout.md`).
///
/// ```
/// # use termforge::{Level, widgets::StatusLine};
/// let mut status = StatusLine::default();
/// status.start("Copying 12 files…");
/// status.progress(3, 12);
/// status.finish(Level::Ok, "Copied 12 files");
/// ```
#[derive(Debug, Clone, Default)]
pub struct StatusLine {
    task: Option<Task>,
    /// How something ended. Covers a running task until it expires.
    result: Option<Toast>,
}

#[derive(Debug, Clone)]
struct Task {
    text: String,
    percent: Option<u8>,
}

impl StatusLine {
    /// A task starts. It stays until [`finish`](Self::finish) or
    /// [`stop`](Self::stop), and takes the place of an earlier task or result.
    pub fn start(&mut self, text: impl Into<String>) {
        self.result = None;
        self.task = Some(Task {
            text: text.into(),
            percent: None,
        });
    }

    /// Like [`start`](Self::start), but only when nothing runs: otherwise it
    /// says so and returns false, and the action must not be started again.
    #[must_use = "false: the task must not start"]
    pub fn try_start(&mut self, text: impl Into<String>) -> bool {
        if let Some(task) = &self.task {
            let text = format!("Still busy: {}", task.text);
            self.report(Level::Warn, text);
            return false;
        }
        self.start(text);
        true
    }

    /// The running task is at another step ("Connecting…"). Keeps the percentage.
    pub fn update(&mut self, text: impl Into<String>) {
        if let Some(task) = &mut self.task {
            task.text = text.into();
        }
    }

    /// How far the running task is, shown as a percentage. 100 % only when
    /// all is done; a `total` of 0 shows none.
    pub fn progress(&mut self, done: u64, total: u64) {
        if let Some(task) = &mut self.task {
            task.percent = (total > 0).then(|| (u128::from(done.min(total)) * 100 / u128::from(total)) as u8);
        }
    }

    /// The task ended: shows how, for 3 s (info, ok) or 6 s (warn, err).
    pub fn finish(&mut self, level: Level, text: impl Into<String>) {
        self.task = None;
        self.report(level, text);
    }

    /// Shows a result without ending the running task, which comes back after it.
    pub fn report(&mut self, level: Level, text: impl Into<String>) {
        self.result = Some(Toast::new(level, text));
    }

    /// The task ended with nothing to say.
    pub fn stop(&mut self) {
        self.task = None;
    }

    /// Whether a task is running.
    pub fn busy(&self) -> bool {
        self.task.is_some()
    }

    /// Whether it shows a message instead of the hints. While it does, redraw
    /// on a tick: the spinner turns and a result goes away by itself.
    pub fn active(&self) -> bool {
        self.busy() || self.result().is_some()
    }

    fn result(&self) -> Option<&Toast> {
        self.result.as_ref().filter(|r| !r.expired())
    }

    /// Draws the footer row: the message if there is one, else `hints`.
    /// `tick` advances every ~80 ms.
    pub fn render<'a>(&self, f: &mut Frame, area: Rect, theme: &Theme, hints: impl Into<Hints<'a>>, tick: u64) {
        let hints = hints.into();
        let room = footer_room(area, &hints);
        let (symbol, style, text, percent) = match (self.result(), &self.task) {
            (Some(r), _) => (r.level.symbol(), theme.status(r.level), &r.text, None),
            (None, Some(t)) => (
                symbols::spinner(tick),
                Style::new().fg(theme.accent),
                &t.text,
                t.percent,
            ),
            (None, None) => return footer(f, area, theme, hints),
        };
        // The percentage stays when the text is too long.
        let percent = percent.map(|p| format!("  {p} %")).unwrap_or_default();
        let text = ellipsize(text, room.saturating_sub(3 + percent.len()));
        let line = Line::from(vec![
            Span::styled(format!(" {symbol} "), style),
            Span::styled(text, theme.text()),
            Span::styled(percent, theme.muted()),
        ]);
        footer_bar(f, area, theme, line, &hints);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Binding;
    use ratatui::{Terminal, backend::TestBackend};
    use std::time::{Duration, Instant};

    fn draw(s: &StatusLine, w: u16) -> String {
        let mut t = Terminal::new(TestBackend::new(w, 1)).unwrap();
        let hints = [Binding::new("s", "sort")];
        t.draw(|f| s.render(f, f.area(), &Theme::default(), &hints, 0)).unwrap();
        let b = t.backend().buffer();
        (0..w).map(|x| b[(x, 0)].symbol()).collect()
    }

    #[test]
    fn hints_then_task_then_result_then_hints() {
        let mut s = StatusLine::default();
        assert!(draw(&s, 80).starts_with(" s Sort") && !s.active());
        s.start("Copying files…");
        assert!(draw(&s, 80).starts_with(" ⠋ Copying files… "));
        s.progress(1, 3);
        let row = draw(&s, 80);
        assert!(row.contains("Copying files…  33 %"), "{row}");
        assert!(row.trim_end().ends_with("? Help  Ctrl+Q Quit"), "{row}");
        s.finish(Level::Ok, "Copied 3 files");
        assert!(draw(&s, 80).starts_with(" ✓ Copied 3 files") && !s.busy() && s.active());
        s.result.as_mut().unwrap().since = Instant::now().checked_sub(Duration::from_secs(4)).unwrap();
        assert!(draw(&s, 80).starts_with(" s Sort") && !s.active());
    }

    #[test]
    fn a_report_covers_the_running_task_for_a_while() {
        let mut s = StatusLine::default();
        s.start("Indexing…");
        s.report(Level::Warn, "Skipped a file");
        assert!(draw(&s, 80).contains("▲ Skipped a file") && s.busy());
        s.result = None;
        assert!(draw(&s, 80).contains("Indexing…"));
        assert!(!s.try_start("Indexing…"), "not twice");
        assert!(draw(&s, 80).contains("▲ Still busy: Indexing…"));
        s.stop();
        assert!(s.try_start("Indexing…"));
    }

    #[test]
    fn long_text_is_cut_but_the_percentage_and_the_right_side_stay() {
        let mut s = StatusLine::default();
        s.start("x".repeat(200));
        s.progress(199, 200);
        let row = draw(&s, 60);
        assert!(
            row.contains("x…  99 %") && row.contains(" ? Help  Ctrl+Q Quit"),
            "{row}"
        );
        s.progress(5, 0);
        assert!(!draw(&s, 60).contains('%'));
    }
}
