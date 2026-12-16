//! The prerequisites check: what an app needs, what is missing, how to fix it.
//!
//! An app lists its [`Check`]s in one function and runs it at start.
//! [`Preflight`] is the overlay: it opens by itself when something required is
//! missing, numbers the points, groups them, and gives each missing one advice
//! and, where a shell command fixes it, `▶ run` and `⧉ copy`. See
//! `docs/layout.md` and the gallery for the wiring.

use std::{
    cell::{Cell, RefCell},
    env,
    io::{self, Write},
    path::PathBuf,
    process::{Command, ExitStatus},
};

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::{
        cursor::Show,
        event::{DisableMouseCapture, EnableMouseCapture, KeyEvent, MouseButton, MouseEvent, MouseEventKind},
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
    layout::{Alignment, Position, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Clear, Paragraph},
};

use crate::{
    Level, Theme, clipboard, keyboard,
    keys::{self, Action, Binding},
    layout, symbols,
    widgets::hint_spans,
    widgets::overlay::{ellipsize, popup_block},
};

/// For the app's own help section: the standard key that opens the check.
pub const BINDING: Binding = Binding::new("!", "prerequisites");

/// One prerequisite and whether it is met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub group: String,
    pub title: String,
    /// `Ok` met, `Err` missing and required, `Warn` missing but optional.
    pub level: Level,
    /// What was found, or what is wrong.
    pub detail: String,
    /// What to do when it is missing: concrete, one or two sentences.
    pub advice: String,
    /// The shell command that fixes it, if one does.
    pub command: Option<String>,
}

impl Check {
    /// A prerequisite the app tested itself. Required unless [`Check::optional`].
    pub fn new(group: impl Into<String>, title: impl Into<String>, met: bool) -> Self {
        Check {
            group: group.into(),
            title: title.into(),
            level: if met { Level::Ok } else { Level::Err },
            detail: String::new(),
            advice: String::new(),
            command: None,
        }
    }

    /// A program that must be on `PATH`.
    pub fn program(group: impl Into<String>, program: &str) -> Self {
        match find_program(program) {
            Some(path) => Check::new(group, program, true).detail(path.display().to_string()),
            None => Check::new(group, program, false).detail("not found on PATH"),
        }
    }

    /// What was found, or what is wrong.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    /// What to do when it is missing.
    pub fn advice(mut self, advice: impl Into<String>) -> Self {
        self.advice = advice.into();
        self
    }

    /// The shell command that fixes it. It runs exactly as written when the
    /// user presses `▶ run`, so write one that is safe to run twice.
    pub fn fix(mut self, command: impl Into<String>) -> Self {
        self.command = Some(command.into());
        self
    }

    /// The app works without it: shown as a warning, never opens the overlay.
    pub fn optional(mut self) -> Self {
        if self.level == Level::Err {
            self.level = Level::Warn;
        }
        self
    }

    pub fn met(&self) -> bool {
        self.level == Level::Ok
    }

    fn fixable(&self) -> bool {
        !self.met() && self.command.is_some()
    }
}

/// Where `program` is on `PATH`, if it is there and executable.
pub fn find_program(program: &str) -> Option<PathBuf> {
    let names: &[String] = &if cfg!(windows) {
        vec![format!("{program}.exe"), format!("{program}.cmd"), program.to_owned()]
    } else {
        vec![program.to_owned()]
    };
    env::split_paths(&env::var_os("PATH")?)
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|path| executable(path))
}

#[cfg(unix)]
fn executable(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn executable(path: &std::path::Path) -> bool {
    path.is_file()
}

/// What a key or click asks for. Pass it to [`Preflight::apply`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Outcome {
    #[default]
    None,
    /// Run this command in the user's terminal, then check again.
    Run(String),
    /// Copy this command.
    Copy(String),
    /// Run the checks again.
    Recheck,
}

/// Whether the mouse is captured. Lets go of it when dropped, so quitting (or a
/// panic) with the overlay open doesn't leave the shell printing mouse codes.
#[derive(Debug, Default)]
struct Mouse(bool);

impl Mouse {
    fn set(&mut self, on: bool) -> io::Result<()> {
        if self.0 != on {
            self.0 = on;
            if on {
                execute!(io::stdout(), EnableMouseCapture)?;
            } else {
                execute!(io::stdout(), DisableMouseCapture)?;
            }
        }
        Ok(())
    }
}

impl Drop for Mouse {
    fn drop(&mut self) {
        let _ = self.set(false);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hit {
    Run(usize),
    Copy(usize),
    Select(usize),
}

/// The prerequisites overlay. Keep one in the app state; while it is open it
/// takes every key and click.
#[derive(Debug, Default)]
pub struct Preflight {
    pub open: bool,
    checks: Vec<Check>,
    /// Index of the chosen check; one with a command when there is any.
    selected: usize,
    /// The last copy, run or recheck, shown in place of the summary.
    notice: Option<(Level, String)>,
    scroll: Cell<u16>,
    max_scroll: Cell<u16>,
    /// The next draw scrolls the chosen check into view.
    follow: Cell<bool>,
    /// What can be clicked, as last drawn.
    hits: RefCell<Vec<(Rect, Hit)>>,
    mouse: Mouse,
}

impl Preflight {
    /// Opens at once when something required is missing.
    pub fn new(checks: Vec<Check>) -> Self {
        let mut p = Preflight {
            open: checks.iter().any(|c| c.level == Level::Err),
            checks,
            ..Default::default()
        };
        p.select_fixable();
        p
    }

    pub fn checks(&self) -> &[Check] {
        &self.checks
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.notice = None;
        self.scroll.set(0);
        self.follow.set(true);
    }

    /// For a toast at start when only optional prerequisites are missing.
    pub fn summary(&self) -> Option<String> {
        let missing = self.checks.iter().filter(|c| !c.met()).count();
        (missing > 0 && !self.open).then(|| {
            let s = if missing == 1 { "" } else { "s" };
            format!("{missing} prerequisite{s} missing, ! shows how to fix")
        })
    }

    /// Takes the results of running the checks again.
    pub fn update(&mut self, checks: Vec<Check>) {
        self.checks = checks;
        self.select_fixable();
        self.notice = Some(match self.missing() {
            (0, 0) => (Level::Ok, "checked again: everything is there".into()),
            (0, n) => (Level::Warn, format!("checked again: {n} optional still missing")),
            (n, _) => (Level::Err, format!("checked again: {n} required still missing")),
        });
    }

    /// Takes the result of the chosen check's command and the checks run again.
    pub fn ran(&mut self, result: io::Result<ExitStatus>, checks: Vec<Check>) {
        let title = self
            .checks
            .get(self.selected)
            .map(|c| c.title.clone())
            .unwrap_or_default();
        let fixed = checks.iter().any(|c| c.title == title && c.met());
        self.update(checks);
        self.notice = Some(match result {
            _ if fixed => (Level::Ok, format!("{title}: fixed")),
            Ok(status) if status.success() => (
                Level::Warn,
                format!("{title}: the command worked, but it is still missing. Try a new shell"),
            ),
            Ok(status) => (Level::Err, format!("{title}: the command failed ({status})")),
            Err(error) => (Level::Err, format!("{title}: the command did not start: {error}")),
        });
    }

    /// Does what a key or click asked for. `checks` is the app's function that
    /// runs them all.
    pub fn apply(
        &mut self,
        outcome: Outcome,
        terminal: &mut DefaultTerminal,
        checks: impl FnOnce() -> Vec<Check>,
    ) -> io::Result<()> {
        match outcome {
            Outcome::None => {}
            Outcome::Copy(command) => self.copy(&command),
            Outcome::Recheck => self.update(checks()),
            Outcome::Run(command) => {
                self.mouse.set(false)?;
                let result = run_in_terminal(&command);
                terminal.clear()?;
                self.ran(result, checks());
            }
        }
        Ok(())
    }

    /// Captures the mouse while the overlay is open, and only then: captured,
    /// the terminal can't select text. Call it once per turn of the event loop.
    pub fn sync_mouse(&mut self) -> io::Result<()> {
        self.mouse.set(self.open)
    }

    /// Copies a command and says so.
    pub fn copy(&mut self, command: &str) {
        self.notice = Some(match clipboard::copy(command) {
            Ok(()) => (Level::Ok, format!("copied: {command}")),
            Err(error) => (Level::Err, format!("not copied: {error}")),
        });
    }

    /// Missing: (required, optional).
    fn missing(&self) -> (usize, usize) {
        let count = |level| self.checks.iter().filter(|c| c.level == level).count();
        (count(Level::Err), count(Level::Warn))
    }

    fn select_fixable(&mut self) {
        if !self.checks.get(self.selected).is_some_and(Check::fixable) {
            self.selected = self.checks.iter().position(Check::fixable).unwrap_or(0);
        }
        self.follow.set(true);
    }

    fn command(&self, i: usize) -> Option<String> {
        self.checks.get(i).filter(|c| c.fixable())?.command.clone()
    }

    fn scroll_by(&self, by: i32) {
        let to = i32::from(self.scroll.get()) + by;
        self.scroll.set(to.clamp(0, i32::from(self.max_scroll.get())) as u16);
        self.follow.set(false);
    }

    /// Moves to the next or previous check with a command; scrolls past the ends.
    fn step(&mut self, down: bool) {
        let fixable = |i: &usize| self.checks[*i].fixable();
        let to = if down {
            (self.selected + 1..self.checks.len()).find(fixable)
        } else {
            (0..self.selected.min(self.checks.len())).rev().find(fixable)
        };
        match to {
            Some(i) => {
                self.selected = i;
                self.follow.set(true);
            }
            None => self.scroll_by(if down { 1 } else { -1 }),
        }
    }

    /// Handles a key while open (call it before any other key handling).
    pub fn on_key(&mut self, key: &KeyEvent) -> Outcome {
        match keys::action(key) {
            Some(Action::Back | Action::Quit | Action::Help | Action::Prerequisites) => self.toggle(),
            Some(Action::Down) => self.step(true),
            Some(Action::Up) => self.step(false),
            Some(Action::HalfPageDown | Action::PageDown) => self.scroll_by(10),
            Some(Action::HalfPageUp | Action::PageUp) => self.scroll_by(-10),
            Some(Action::Top) => self.scroll_by(i32::MIN / 2),
            Some(Action::Bottom) => self.scroll_by(i32::MAX / 2),
            Some(Action::Confirm) => return self.command(self.selected).map_or(Outcome::None, Outcome::Run),
            Some(Action::Yank) => return self.command(self.selected).map_or(Outcome::None, Outcome::Copy),
            Some(Action::Refresh) => return Outcome::Recheck,
            _ => {}
        }
        Outcome::None
    }

    /// Handles the mouse while open (needs [`Preflight::sync_mouse`]).
    pub fn on_mouse(&mut self, mouse: &MouseEvent) -> Outcome {
        match mouse.kind {
            MouseEventKind::ScrollDown => self.scroll_by(2),
            MouseEventKind::ScrollUp => self.scroll_by(-2),
            MouseEventKind::Down(MouseButton::Left) => {
                let at = Position::new(mouse.column, mouse.row);
                let hit = self.hits.borrow().iter().find(|(r, _)| r.contains(at)).map(|h| h.1);
                if let Some(Hit::Run(i) | Hit::Copy(i) | Hit::Select(i)) = hit {
                    self.selected = i;
                }
                match hit {
                    Some(Hit::Run(i)) => return self.command(i).map_or(Outcome::None, Outcome::Run),
                    Some(Hit::Copy(i)) => return self.command(i).map_or(Outcome::None, Outcome::Copy),
                    _ => {}
                }
            }
            _ => {}
        }
        Outcome::None
    }

    /// The line under the title: the last notice, else how many are missing.
    fn intro(&self, theme: &Theme) -> Line<'static> {
        let (level, text) = self.notice.clone().unwrap_or_else(|| match self.missing() {
            (0, 0) => (Level::Ok, format!("All {} are there", self.checks.len())),
            (0, n) => (Level::Warn, format!("{n} optional missing: the app works without")),
            (n, 0) => (Level::Err, format!("{n} required missing")),
            (n, o) => (Level::Err, format!("{n} required and {o} optional missing")),
        });
        Line::from(vec![
            Span::styled(format!("{} ", level.symbol()), theme.status(level)),
            Span::styled(text, theme.text()),
        ])
    }

    /// Draws it over `area` (the whole screen) when open.
    pub fn render(&self, f: &mut Frame, area: Rect, theme: &Theme) {
        self.hits.borrow_mut().clear();
        if !self.open {
            return;
        }
        const CHROME_W: u16 = 6; // borders + 2 columns padding each side
        const CHROME_H: u16 = 4; // borders + 1 row padding top and bottom
        const HEAD: u16 = 2; // the intro and a blank line
        const INDENT: usize = 8; // under the title: cursor, number, symbol
        let run = format!(" {} run ", symbols::RUN);
        let copy = format!(" {} copy ", symbols::COPY);
        let run_w = Span::raw(run.as_str()).width() as u16;
        let copy_w = Span::raw(copy.as_str()).width() as u16;
        let buttons = run_w + 1 + copy_w;

        let w = area.width.saturating_sub(2).min(88);
        let text_w = w.saturating_sub(CHROME_W) as usize;

        // The scrolled rows, and where the clickable parts are in them.
        let mut lines: Vec<Line> = Vec::new();
        let mut hits: Vec<(usize, u16, u16, Hit)> = Vec::new(); // row, x, width
        let mut chosen = (0, 0); // rows of the chosen check
        let mut group = None;
        for (i, c) in self.checks.iter().enumerate() {
            if group != Some(&c.group) {
                group = Some(&c.group);
                if !lines.is_empty() {
                    lines.push(Line::raw(""));
                }
                let of_group = || self.checks.iter().filter(|o| o.group == c.group);
                let count = format!("{} of {}", of_group().filter(|o| o.met()).count(), of_group().count());
                let gap = text_w.saturating_sub(c.group.chars().count() + count.len());
                lines.push(Line::from(vec![
                    Span::styled(c.group.clone(), theme.header()),
                    Span::raw(" ".repeat(gap)),
                    Span::styled(count, theme.muted()),
                ]));
            }
            let first = lines.len();
            let active = i == self.selected && c.fixable();
            let title_style = match (active, c.met()) {
                (true, _) => theme.title(),
                (false, true) => theme.muted(),
                (false, false) => theme.text(),
            };
            let room = text_w.saturating_sub(INDENT + c.title.chars().count() + 2);
            lines.push(Line::from(vec![
                Span::styled(if active { symbols::CURSOR } else { " " }, theme.key()),
                Span::styled(format!("{:>3}. ", i + 1), theme.dim()),
                Span::styled(format!("{} ", c.level.symbol()), theme.status(c.level)),
                Span::styled(format!("{}  ", c.title), title_style),
                Span::styled(ellipsize(&c.detail, room), theme.dim()),
            ]));
            if c.met() {
                continue;
            }
            let indent = || Span::raw(" ".repeat(INDENT));
            for text in wrap(&c.advice, text_w.saturating_sub(INDENT)) {
                lines.push(Line::from(vec![indent(), Span::styled(text, theme.text())]));
            }
            if let Some(command) = &c.command {
                // Cut to fit on screen; run and copy always take all of it.
                let room = text_w.saturating_sub(INDENT + buttons as usize + 1);
                let shown = ellipsize(&format!("$ {command}"), room);
                let gap = room + 1 - Span::raw(shown.as_str()).width().min(room);
                let button = if active { theme.on(theme.accent) } else { theme.key() };
                let x = (text_w as u16).saturating_sub(buttons);
                hits.push((lines.len(), x, run_w, Hit::Run(i)));
                hits.push((lines.len(), x + run_w + 1, copy_w, Hit::Copy(i)));
                lines.push(Line::from(vec![
                    indent(),
                    Span::styled(shown, Style::new().fg(theme.highlight)),
                    Span::raw(" ".repeat(gap)),
                    Span::styled(run.clone(), button),
                    Span::raw(" "),
                    Span::styled(copy.clone(), button),
                ]));
                for row in first..lines.len() {
                    hits.push((row, 0, text_w as u16, Hit::Select(i)));
                }
            }
            if i == self.selected {
                chosen = (first, lines.len());
            }
        }

        let room_h = area.height.saturating_sub(2 + CHROME_H + HEAD) as usize;
        let visible = lines.len().min(room_h);
        let max_scroll = (lines.len() - visible) as u16;
        self.max_scroll.set(max_scroll);
        let mut scroll = self.scroll.get().min(max_scroll);
        if self.follow.take() && visible > 0 {
            // The whole chosen check, its first row above all.
            scroll = scroll
                .max((chosen.1.saturating_sub(visible)) as u16)
                .min(chosen.0 as u16);
            if chosen.0 <= 1 {
                scroll = 0; // keep the first group's name in view
            }
        }
        self.scroll.set(scroll);

        let r = layout::centered(area, w, visible as u16 + HEAD + CHROME_H);
        let accent = match self.missing() {
            (0, 0) => theme.ok,
            (0, _) => theme.warn,
            _ => theme.err,
        };
        let mut keys = vec![Span::raw(" ")];
        keys.extend(hint_spans(
            theme,
            &[
                Binding::new("Enter", "run"),
                Binding::new("y", "copy"),
                Binding::new("r", "check again"),
                Binding::new("Esc", "close"),
            ],
        ));
        keys.push(Span::raw(" "));
        let keys = Line::from(keys);
        let mut block = popup_block(theme, "Prerequisites", accent).title_bottom(keys.alignment(Alignment::Right));
        if max_scroll > 0 {
            let more = match (scroll > 0, scroll < max_scroll) {
                (true, true) => " ↑↓ more ",
                (false, _) => " ↓ more ",
                (true, false) => " ↑ more ",
            };
            block = block.title_top(Line::styled(more, theme.key()).alignment(Alignment::Right));
        }
        let inner = block.inner(r);
        f.render_widget(Clear, r);
        f.render_widget(block, r);
        let head = Rect {
            height: inner.height.min(1),
            ..inner
        };
        f.render_widget(self.intro(theme), head);
        let body = Rect {
            y: inner.y + HEAD.min(inner.height),
            height: inner.height.saturating_sub(HEAD),
            ..inner
        };
        f.render_widget(Paragraph::new(lines).scroll((scroll, 0)), body);

        *self.hits.borrow_mut() = hits
            .into_iter()
            .filter_map(|(row, x, width, hit)| {
                let y = row.checked_sub(scroll as usize).filter(|&y| y < body.height as usize)?;
                let rect = Rect::new(body.x + x, body.y + y as u16, width, 1);
                Some((rect.intersection(body), hit))
            })
            .collect();
    }
}

/// Breaks `text` at spaces into rows of at most `width` columns.
pub(crate) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match rows.last_mut() {
            Some(row) if Span::raw(row.as_str()).width() + 1 + Span::raw(word).width() <= width => {
                row.push(' ');
                row.push_str(word);
            }
            _ => rows.push(word.to_owned()),
        }
    }
    rows
}

/// Leaves the interface, runs `command` in the user's terminal (so it can ask
/// for a password and its output stays in the scrollback), waits for Enter and
/// comes back. `Ctrl-c` stops the command, not the app.
///
/// [`Preflight::apply`] calls this. An app that calls it itself must clear its
/// terminal afterwards (`terminal.clear()`).
pub fn run_in_terminal(command: &str) -> io::Result<ExitStatus> {
    let mut out = io::stdout();
    let enhanced = keyboard::suspend();
    disable_raw_mode()?;
    execute!(out, LeaveAlternateScreen, Show)?;
    let result = run_shell(command);
    enable_raw_mode()?;
    execute!(out, EnterAlternateScreen)?;
    keyboard::resume(enhanced)?;
    result
}

fn run_shell(command: &str) -> io::Result<ExitStatus> {
    // Ctrl-c goes to this process too. With a handler in place it doesn't end
    // the app; the command starts with the default and does end.
    #[cfg(unix)]
    let interrupt = signal_hook::flag::register(
        signal_hook::consts::SIGINT,
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    let mut out = io::stdout();
    writeln!(out, "\n$ {command}\n")?;
    out.flush()?;
    let (shell, flag) = if cfg!(windows) { ("cmd", "/C") } else { ("sh", "-c") };
    let result = Command::new(shell).arg(flag).arg(command).status();
    match &result {
        Ok(status) if status.success() => write!(out, "\n{} done.", symbols::OK)?,
        Ok(status) => write!(out, "\n{} failed: {status}.", symbols::ERR)?,
        Err(error) => write!(out, "\n{} did not start: {error}.", symbols::ERR)?,
    }
    write!(out, " Press Enter to go back. ")?;
    out.flush()?;
    io::stdin().read_line(&mut String::new())?;
    #[cfg(unix)]
    if let Ok(id) = interrupt {
        signal_hook::low_level::unregister(id);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend, crossterm::event::KeyCode, crossterm::event::KeyModifiers};

    fn checks() -> Vec<Check> {
        vec![
            Check::new("Tools", "git", true).detail("/usr/bin/git"),
            Check::new("Tools", "just", false)
                .detail("not found on PATH")
                .advice("Runs the recipes.")
                .fix("brew install just"),
            Check::new("Access", "token", false).advice("Create one on the website."),
            Check::new("Access", "key", false).fix("ssh-add").optional(),
        ]
    }

    fn draw(p: &Preflight, w: u16, h: u16) -> Vec<String> {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| p.render(f, f.area(), &Theme::default())).unwrap();
        let b = t.backend().buffer();
        (0..h).map(|y| (0..w).map(|x| b[(x, y)].symbol()).collect()).collect()
    }

    fn press(p: &mut Preflight, code: KeyCode) -> Outcome {
        p.on_key(&KeyEvent::from(code))
    }

    fn click(p: &mut Preflight, screen: &[String], row_with: &str, on: &str) -> Outcome {
        let (y, row) = screen.iter().enumerate().find(|(_, r)| r.contains(row_with)).unwrap();
        let x = row[..row.find(on).unwrap()].chars().count();
        p.on_mouse(&MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x as u16,
            row: y as u16,
            modifiers: KeyModifiers::NONE,
        })
    }

    #[test]
    fn opens_only_when_something_required_is_missing() {
        assert!(Preflight::new(checks()).open);
        let optional = vec![Check::new("a", "b", false).optional()];
        let p = Preflight::new(optional);
        assert!(!p.open);
        assert!(p.summary().is_some());
        assert!(!Preflight::new(vec![Check::new("a", "b", true)]).open);
    }

    #[test]
    fn numbers_groups_and_buttons() {
        let screen = draw(&Preflight::new(checks()), 80, 30);
        let all = screen.join("\n");
        for part in [
            "Tools",
            "1 of 2",
            "Access",
            "0 of 2",
            "1. ✓ git",
            "2. ✗ just",
            "3. ✗ token",
            "4. ▲ key",
        ] {
            assert!(all.contains(part), "{part}\n{all}");
        }
        let row = screen.iter().find(|r| r.contains("$ brew install just")).unwrap();
        assert!(row.contains("▶ run") && row.contains("⧉ copy"), "{all}");
        assert_eq!(all.matches("▶ run").count(), 2, "only checks with a command\n{all}");
    }

    #[test]
    fn keys_run_copy_and_skip_checks_without_a_command() {
        let mut p = Preflight::new(checks());
        assert_eq!(press(&mut p, KeyCode::Enter), Outcome::Run("brew install just".into()));
        press(&mut p, KeyCode::Char('j'));
        assert_eq!(press(&mut p, KeyCode::Char('y')), Outcome::Copy("ssh-add".into()));
        assert_eq!(press(&mut p, KeyCode::Char('r')), Outcome::Recheck);
        press(&mut p, KeyCode::Char('q'));
        assert!(!p.open);
    }

    #[test]
    fn buttons_are_clickable_also_when_scrolled() {
        let mut p = Preflight::new(checks());
        let screen = draw(&p, 80, 30);
        let run = click(&mut p, &screen, "$ brew", "▶ run");
        assert_eq!(run, Outcome::Run("brew install just".into()));
        assert_eq!(
            click(&mut p, &screen, "$ ssh-add", "⧉ copy"),
            Outcome::Copy("ssh-add".into())
        );

        let mut p = Preflight::new(checks());
        press(&mut p, KeyCode::Down);
        let screen = draw(&p, 62, 13);
        assert!(screen.iter().any(|r| r.contains("$ ssh-add")), "{}", screen.join("\n"));
        assert_eq!(
            click(&mut p, &screen, "$ ssh-add", "▶ run"),
            Outcome::Run("ssh-add".into())
        );
    }

    #[test]
    fn says_whether_the_fix_worked() {
        let mut p = Preflight::new(checks());
        let mut after = checks();
        after[1] = Check::new("Tools", "just", true);
        p.ran(Command::new("true").status(), after);
        assert_eq!(p.notice, Some((Level::Ok, "just: fixed".into())));
        assert_eq!(
            press(&mut p, KeyCode::Enter),
            Outcome::Run("ssh-add".into()),
            "moves on"
        );
        p.ran(Command::new("false").status(), checks());
        assert_eq!(p.notice.as_ref().unwrap().0, Level::Err);
    }

    #[test]
    fn finds_programs() {
        assert!(Check::program("a", if cfg!(windows) { "cmd" } else { "sh" }).met());
        assert!(!Check::program("a", "termforge-no-such-program").met());
    }

    #[test]
    fn survives_any_size() {
        let p = Preflight::new(checks());
        for (w, h) in [(1, 1), (10, 3), (30, 8), (200, 60)] {
            draw(&p, w, h);
        }
    }
}
