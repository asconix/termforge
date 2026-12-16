//! termforge gallery: every element of the design system on one screen per topic.
//!
//! `cargo run -p gallery`. `T` cycles the Kvile variant, `c` the color depth,
//! `?` shows all keys. Use it to check a change to termforge against all variants
//! before an app picks it up.

use std::time::{Duration, Instant};

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Modifier, Style},
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        Axis, Bar, BarChart, BarGroup, Block, Cell, Chart, Dataset, Gauge, GraphType, LineGauge, List, ListItem,
        ListState, Paragraph, Row, Sparkline, Table, TableState,
    },
};
use termforge::{
    Level, Theme,
    keyboard::Keyboard,
    keys::{self, Action, Binding, Context, Entry, GLOBAL, Keymap, Resolved},
    layout,
    preflight::{Check, Outcome, Preflight},
    symbols,
    widgets::{self, Dialog, DialogEvent, Help, Input, InputEvent, StatusLine, Toast},
};

const VIEWS: [&str; 4] = ["Colors", "Lists", "Data", "States"];

/// Everything a key can do here: the standard actions and the gallery's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cmd {
    Std(Action),
    NextDepth,
    Toast(Level),
    Apply,
    Connect,
    AskLines,
    Erase,
    PanelState,
}

/// Each view is a context of its own.
const CONTEXTS: [Context; 4] = ["colors", "lists", "data", "states"];

/// All keys of the gallery. Footer and help are made from this.
fn keymap() -> Keymap<Cmd> {
    use Action::*;
    let own = |cmd, id, label, keys| Entry::new(cmd, id, label, keys).group("Gallery");
    // A standard action under the same id: the same keys, shown in the footer.
    let std = |action, id, label, keys, context| Entry::new(Cmd::Std(action), id, label, keys).context(context);
    let [colors, lists, data, states] = CONTEXTS;
    let mut map = Keymap::new(
        vec![
            own(Cmd::NextDepth, "next-depth", "next color depth", "c"),
            own(Cmd::Toast(Level::Info), "toast-info", "info toast", "i").row("toast by level"),
            own(Cmd::Toast(Level::Ok), "toast-ok", "ok toast", "o").row("toast by level"),
            own(Cmd::Toast(Level::Warn), "toast-warn", "warning toast", "w").row("toast by level"),
            own(Cmd::Toast(Level::Err), "toast-err", "error toast", "e").row("toast by level"),
            own(Cmd::Connect, "connect", "connect to VPN", "v")
                .context(states)
                .hint(),
            std(Delete, "delete", "delete snapshots", "Ctrl+D d", states)
                .group("Gallery")
                .hint()
                .confirm(),
            own(Cmd::Apply, "apply", "apply", "a").context(states).hint(),
            own(Cmd::AskLines, "ask-lines", "lines to show", "s")
                .context(states)
                .hint(),
            own(Cmd::Erase, "erase", "erase a host", "D").context(states),
            own(Cmd::PanelState, "panel-state", "panel state", "x")
                .context(states)
                .hint(),
        ],
        Cmd::Std,
    );
    map.offer(&Cmd::Std(Prerequisites), true);
    // Standard keys the footer of a view names.
    for (context, actions, label) in [
        (colors, &[CycleTheme][..], "theme"),
        (lists, &[Up, Down], "move"),
        (lists, &[Toggle], "mark"),
        (lists, &[Search], "search"),
        (lists, &[FocusNext], "panel"),
        (lists, &[Yank], "copy"),
        (data, &[Toggle], "pause, resume"),
        (data, &[Increase, Decrease], "gauge"),
    ] {
        let actions: Vec<Cmd> = actions.iter().copied().map(Cmd::Std).collect();
        map.name(context, &actions, label);
    }
    map
}

/// The gallery needs nothing: these show the overlay's states. The fixes only
/// touch a folder of this run in the temporary directory.
fn checks() -> Vec<Check> {
    let dir = std::env::temp_dir().join(format!("termforge-gallery-{}", std::process::id()));
    let config = dir.join("config.toml");
    vec![
        Check::program("Tools", "git").advice("Reads the repository. Install it from https://git-scm.com."),
        Check::program("Tools", "termforge-demo")
            .advice("A made-up program, so this point is always missing. The command only prints a line.")
            .fix("echo 'This would install termforge-demo.'"),
        Check::new("Configuration", "config file", config.is_file())
            .detail(config.display().to_string())
            .advice("The app reads its hosts from this file. Run the command to create an empty one.")
            .fix(format!("mkdir -p '{}' && touch '{}'", dir.display(), config.display())),
        Check::new("Configuration", "API token", false)
            .detail("not set")
            .advice("Create a token on the service's website under Settings, then add it to the config file. No command can do this, so there is no button.")
            .optional(),
    ]
}

const HOSTS: [(&str, &str, Level, f64, u64); 12] = [
    ("atlas", "eu-north-1", Level::Ok, 23.4, 412),
    ("borealis", "eu-north-1", Level::Ok, 61.0, 1_204),
    ("cirrus", "us-east-2", Level::Warn, 88.7, 9_870),
    ("delta", "us-east-2", Level::Ok, 12.1, 77),
    ("ember", "ap-south-1", Level::Err, 0.0, 0),
    ("fjord", "eu-north-1", Level::Ok, 44.9, 3_311),
    ("glacier", "eu-central-1", Level::Ok, 35.5, 2_048),
    ("harbor", "us-west-1", Level::Warn, 79.2, 15_002),
    ("isfjell", "eu-north-1", Level::Ok, 18.0, 640),
    ("juniper", "ap-south-1", Level::Ok, 52.3, 4_096),
    ("kvitfjell", "eu-north-1", Level::Info, 5.6, 12),
    ("lysning", "eu-central-1", Level::Ok, 66.1, 7_777),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum PanelState {
    Data,
    Empty,
    Loading,
    Error,
}

/// What the open dialog is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Question {
    Delete,
    Apply,
    Connect,
    /// Connected, but the page didn't open.
    OpenAgain,
}

/// Made-up tasks, to show the status line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Delete,
    Apply,
    Refresh,
    Erase,
    /// The VPN, and whether to open the page once it is up.
    Connect {
        open: bool,
    },
    OpenPage,
}

/// What the text in the open input dialog is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    Lines,
    Erase,
}

struct App {
    theme: Theme,
    view: usize,
    focus: usize,
    list: ListState,
    table: TableState,
    checked: Vec<bool>,
    search: Option<String>,
    query: String,
    help: Help,
    preflight: Preflight,
    /// What the prerequisites overlay asked for; the event loop does it.
    outcome: Outcome,
    keymap: Keymap<Cmd>,
    dialog: Option<(Question, Dialog)>,
    /// The page opens at the second try.
    tried_page: bool,
    input: Option<(Ask, Input)>,
    status: StatusLine,
    /// The running task and its age in ticks.
    job: Option<(Job, u64)>,
    toast: Option<Toast>,
    paused: bool,
    zoom: u16,
    tick: u64,
    series: Vec<Vec<f64>>,
    panel_state: PanelState,
    quit: bool,
}

impl App {
    fn new() -> Self {
        App {
            theme: Theme::detect(),
            view: 0,
            focus: 0,
            list: ListState::default().with_selected(Some(0)),
            table: TableState::default().with_selected(Some(0)),
            checked: vec![false; HOSTS.len()],
            search: None,
            query: String::new(),
            help: Help::default(),
            preflight: Preflight::new(checks()),
            outcome: Outcome::None,
            keymap: keymap(),
            dialog: None,
            tried_page: false,
            input: None,
            status: StatusLine::default(),
            job: None,
            toast: None,
            paused: false,
            zoom: 60,
            tick: 0,
            series: (0..3).map(|_| Vec::new()).collect(),
            panel_state: PanelState::Data,
            quit: false,
        }
    }

    fn panels(&self) -> usize {
        match self.view {
            1 => 3,
            _ => 1,
        }
    }

    fn on_tick(&mut self) {
        self.tick += 1;
        if self.toast.as_ref().is_some_and(Toast::expired) {
            self.toast = None;
        }
        self.run_job();
        if self.paused {
            return;
        }
        let t = self.tick as f64 / 6.0;
        let vals = [
            50.0 + 30.0 * (t / 3.0).sin() + 8.0 * (t * 1.7).sin(),
            40.0 + 20.0 * (t / 5.0).cos() + 5.0 * (t * 2.3).sin(),
            25.0 + 15.0 * (t / 2.0).sin().abs() + 4.0 * (t * 0.7).cos(),
        ];
        for (s, v) in self.series.iter_mut().zip(vals) {
            s.push(v.max(0.0));
            if s.len() > 200 {
                s.remove(0);
            }
        }
    }

    fn toast(&mut self, level: Level, text: impl Into<String>) {
        self.toast = Some(Toast::new(level, text));
    }

    fn start(&mut self, job: Job) {
        let text = match job {
            Job::Delete => "Deleting 3 snapshots of borealis…",
            Job::Apply => "Stopping 2 services on fjord…",
            Job::Refresh => "Asking 12 hosts…",
            Job::Erase => "Erasing ember…",
            Job::Connect { .. } => "Connecting to Frankfurt…",
            Job::OpenPage => "Opening the status page…",
        };
        if self.status.try_start(text) {
            self.job = Some((job, 0));
        }
    }

    /// Moves the running task on: with a percentage, in steps, or neither.
    fn run_job(&mut self) {
        let Some((job, age)) = &mut self.job else { return };
        *age += 1;
        match (*job, *age) {
            (Job::Delete, 50) => self.status.finish(Level::Ok, "Deleted 3 snapshots"),
            (Job::Delete, age) => return self.status.progress(age, 50),
            (Job::Apply, 20) => return self.status.update("Starting 2 services on fjord…"),
            (Job::Apply, 40) => self.status.finish(Level::Ok, "Applied"),
            (Job::Refresh, 25) => self
                .status
                .finish(Level::Err, "Couldn't reach ember: connection refused"),
            (Job::Connect { open: false }, 25) => self.status.finish(Level::Ok, "Connected"),
            // Only now that the connection is there, the page.
            (Job::Connect { open: true }, 25) => {
                self.job = Some((Job::OpenPage, 0));
                return self.status.update("Connected. Opening the status page…");
            }
            (Job::OpenPage, 20) if self.tried_page => {
                self.tried_page = false;
                self.status.finish(Level::Ok, "Opened the status page");
            }
            (Job::OpenPage, 20) => {
                self.tried_page = true;
                self.status.finish(Level::Warn, "Connected, but the page didn't open");
                let dialog = Dialog::new("Page not opened", "Try again")
                    .body("The VPN is connected, but the status page didn't answer. The connection stays.")
                    .cancel("Close");
                self.dialog = Some((Question::OpenAgain, dialog));
            }
            (Job::Erase, 25) => self.status.finish(Level::Ok, "Erased ember"),
            _ => return,
        }
        self.job = None;
    }

    /// What the typed text means, or why it can't be used.
    fn note(ask: Ask, text: &str) -> Result<String, String> {
        match ask {
            Ask::Lines => match text.trim().parse::<u64>() {
                _ if text.trim().is_empty() => Ok(String::new()),
                Ok(n @ 1..=100_000) => Ok(format!("the last {} lines", fmt_int(n))),
                Ok(_) => Err("from 1 to 100 000".into()),
                Err(_) => Err("not a number".into()),
            },
            Ask::Erase if text == "ember" => Ok(String::new()),
            Ask::Erase => Err("type ember to confirm".into()),
        }
    }

    fn ask(&mut self, ask: Ask) {
        let mut input = match ask {
            Ask::Lines => Input::new("Lines to show", "show")
                .body("How many lines of the log to keep on screen.")
                .placeholder("e.g. 500"),
            Ask::Erase => Input::new("Erase ember?", "erase")
                .body("Everything on ember is deleted and the host is set up again. This can't be undone.")
                .danger(),
        };
        input.note(Self::note(ask, &input.text()));
        self.input = Some((ask, input));
    }

    fn on_key(&mut self, key: KeyEvent) {
        // 1. Ctrl-C always wins.
        if keys::is_force_quit(&key) {
            self.quit = true;
            return;
        }
        // 2. Overlays swallow keys.
        if let Some((question, dialog)) = &mut self.dialog {
            let question = *question;
            let event = dialog.on_key(&key);
            if event != DialogEvent::None {
                self.dialog = None;
                self.answer(question, event);
            }
            return;
        }
        if let Some((ask, input)) = &mut self.input {
            let ask = *ask;
            match input.on_key(&key) {
                InputEvent::None => {}
                InputEvent::Changed => input.note(Self::note(ask, &input.text())),
                InputEvent::Submit(text) => {
                    self.input = None;
                    match ask {
                        Ask::Lines => self.status.report(Level::Ok, format!("Showing {text} lines")),
                        Ask::Erase => self.start(Job::Erase),
                    }
                }
                InputEvent::Cancel => {
                    self.input = None;
                    self.status.report(Level::Info, "Cancelled.");
                }
            }
            return;
        }
        if self.preflight.open {
            self.outcome = self.preflight.on_key(&key);
            return;
        }
        if self.help.open {
            self.help.on_key(&key);
            return;
        }
        if let Some(q) = self.search.as_mut() {
            match key.code {
                KeyCode::Esc => {
                    self.search = None;
                    self.query.clear();
                }
                KeyCode::Enter => self.search = None,
                KeyCode::Backspace => {
                    q.pop();
                    self.query = q.clone();
                }
                KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    q.push(c);
                    self.query = q.clone();
                    self.jump_match(true, true);
                }
                _ => {}
            }
            return;
        }
        // 3. The view's keys, then the global ones.
        let action = match self.keymap.resolve(&[CONTEXTS[self.view], GLOBAL], &key) {
            Resolved::None => return,
            Resolved::Disabled(_, why) => return self.status.report(Level::Warn, why),
            Resolved::Confirm(Cmd::Std(Action::Delete)) => return self.question(Question::Delete),
            Resolved::Confirm(_) => return,
            Resolved::Action(Cmd::Std(action)) => action,
            Resolved::Action(cmd) => return self.own(cmd),
        };
        let n = HOSTS.len();
        match action {
            Action::Quit => self.quit = true,
            Action::Help => self.help.toggle(),
            Action::Prerequisites => self.preflight.toggle(),
            Action::Back => {
                if !self.query.is_empty() {
                    self.query.clear();
                } else if self.focus > 0 {
                    self.focus = 0;
                }
            }
            Action::View(i) if (i as usize) < VIEWS.len() => self.set_view(i as usize),
            Action::View(_) => {}
            Action::NextView => self.set_view((self.view + 1) % VIEWS.len()),
            Action::PrevView => self.set_view((self.view + VIEWS.len() - 1) % VIEWS.len()),
            Action::FocusNext => self.focus = (self.focus + 1) % self.panels(),
            Action::FocusPrev => self.focus = (self.focus + self.panels() - 1) % self.panels(),
            Action::CycleTheme => {
                self.theme = Theme::new(self.theme.variant.next(), self.theme.depth);
                self.toast(Level::Info, self.theme.palette().name);
            }
            Action::Up
            | Action::Down
            | Action::Top
            | Action::Bottom
            | Action::HalfPageUp
            | Action::HalfPageDown
            | Action::PageUp
            | Action::PageDown => {
                let st = if self.view == 1 && self.focus == 2 {
                    self.table.selected_mut()
                } else {
                    self.list.selected_mut()
                };
                let cur = st.unwrap_or(0);
                let next = match action {
                    Action::Up => cur.saturating_sub(1),
                    Action::Down => (cur + 1).min(n - 1),
                    Action::Top => 0,
                    Action::Bottom => n - 1,
                    Action::HalfPageUp => cur.saturating_sub(5),
                    Action::HalfPageDown => (cur + 5).min(n - 1),
                    Action::PageUp => cur.saturating_sub(10),
                    _ => (cur + 10).min(n - 1),
                };
                *st = Some(next);
            }
            Action::Toggle => {
                if self.view == 2 {
                    self.paused = !self.paused;
                } else if let Some(i) = self.list.selected() {
                    self.checked[i] = !self.checked[i];
                }
            }
            Action::Confirm => {
                if self.view == 1 && self.focus == 0 {
                    self.focus = 1;
                }
            }
            Action::Search => {
                self.search = Some(String::new());
                self.query.clear();
                if self.view != 1 {
                    self.set_view(1);
                }
                self.focus = 0;
            }
            Action::NextMatch => self.jump_match(true, false),
            Action::PrevMatch => self.jump_match(false, false),
            Action::Refresh => self.start(Job::Refresh),
            Action::Yank => {
                let host = HOSTS[self.list.selected().unwrap_or(0)].0;
                self.toast(Level::Ok, format!("Copied {host}"));
            }
            Action::Increase => self.zoom = (self.zoom + 10).min(100),
            Action::Decrease => self.zoom = self.zoom.saturating_sub(10),
            Action::Reset => self.zoom = 60,
            // Handled before, or not offered.
            Action::Left
            | Action::Right
            | Action::Extended
            | Action::Submit
            | Action::Save
            | Action::Create
            | Action::Edit
            | Action::Delete => {}
        }
    }

    fn own(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Std(_) => {}
            Cmd::NextDepth => {
                let depth = self.theme.depth.next();
                self.theme = Theme::new(self.theme.variant, depth);
                self.toast(Level::Info, format!("Color depth: {}", depth.key()));
            }
            Cmd::Toast(level) => self.toast(
                level,
                match level {
                    Level::Info => "Synced 12 hosts",
                    Level::Ok => "Copied to clipboard",
                    Level::Warn => "cirrus is above 85 % CPU",
                    Level::Err => "ember: connection refused",
                },
            ),
            Cmd::Apply => self.question(Question::Apply),
            Cmd::Connect => self.question(Question::Connect),
            Cmd::AskLines => self.ask(Ask::Lines),
            Cmd::Erase => self.ask(Ask::Erase),
            Cmd::PanelState => {
                self.panel_state = match self.panel_state {
                    PanelState::Data => PanelState::Empty,
                    PanelState::Empty => PanelState::Loading,
                    PanelState::Loading => PanelState::Error,
                    PanelState::Error => PanelState::Data,
                }
            }
        }
    }

    fn question(&mut self, question: Question) {
        let dialog = match question {
            Question::Delete => Dialog::new("Delete snapshots?", "Delete")
                .body("3 snapshots of borealis will be deleted. This can't be undone.")
                .danger(),
            Question::Apply => Dialog::new("Apply changes?", "Apply").body("Restart 2 services on fjord."),
            Question::Connect => Dialog::new("Connect to VPN", "Connect")
                .body("Germany, Frankfurt\n\nConnect to this VPN profile?")
                .extended("Connect & Open"),
            Question::OpenAgain => return,
        };
        self.dialog = Some((question, dialog));
    }

    fn answer(&mut self, question: Question, event: DialogEvent) {
        match (question, event) {
            (_, DialogEvent::None) => {}
            (Question::OpenAgain, DialogEvent::Cancel) => self.status.report(Level::Info, "Still connected."),
            (_, DialogEvent::Cancel) => self.status.report(Level::Info, "Cancelled."),
            (Question::Delete, _) => self.start(Job::Delete),
            (Question::Apply, _) => self.start(Job::Apply),
            (Question::Connect, event) => self.start(Job::Connect {
                open: event == DialogEvent::Extended,
            }),
            (Question::OpenAgain, _) => self.start(Job::OpenPage),
        }
    }

    fn set_view(&mut self, v: usize) {
        self.view = v;
        self.focus = 0;
    }

    fn matches(&self) -> Vec<usize> {
        if self.query.is_empty() {
            return vec![];
        }
        let q = self.query.to_lowercase();
        HOSTS
            .iter()
            .enumerate()
            .filter(|(_, h)| h.0.contains(&q))
            .map(|(i, _)| i)
            .collect()
    }

    fn jump_match(&mut self, forward: bool, include_current: bool) {
        let m = self.matches();
        if m.is_empty() {
            return;
        }
        let cur = self.list.selected().unwrap_or(0);
        let next = if forward {
            m.iter()
                .copied()
                .find(|&i| if include_current { i >= cur } else { i > cur })
                .unwrap_or(m[0])
        } else {
            m.iter().rev().copied().find(|&i| i < cur).unwrap_or(*m.last().unwrap())
        };
        self.list.select(Some(next));
    }

    // ---------------------------------------------------------------- drawing

    fn draw(&mut self, f: &mut Frame) {
        let th = self.theme;
        let area = f.area();
        if layout::too_small(area, layout::MIN_WIDTH, layout::MIN_HEIGHT) {
            return widgets::too_small(f, area, &th, layout::MIN_WIDTH, layout::MIN_HEIGHT);
        }
        f.render_widget(Block::new().style(th.base()), area);
        let fr = layout::frame(area);

        let state = if self.paused {
            Span::styled(format!("{} paused", symbols::PAUSED), th.status(Level::Warn))
        } else {
            Span::styled(format!("{} live", symbols::ON), th.status(Level::Ok))
        };
        let right = Line::from(vec![
            state,
            Span::styled(format!(" {} ", symbols::SEP), th.dim()),
            Span::styled(th.variant.key(), th.muted()),
            Span::styled(format!(" {} ", symbols::SEP), th.dim()),
            Span::styled(th.depth.key(), th.muted()),
        ]);
        widgets::header(f, fr.header, &th, "gallery", &VIEWS, self.view, right);

        match self.view {
            0 => self.draw_colors(f, fr.body),
            1 => self.draw_lists(f, fr.body),
            2 => self.draw_data(f, fr.body),
            _ => self.draw_states(f, fr.body),
        }

        if let Some(q) = &self.search {
            let m = self.matches();
            let cur = self
                .list
                .selected()
                .and_then(|s| m.iter().position(|&i| i == s))
                .map_or(0, |p| p + 1);
            widgets::search_bar(f, fr.footer, &th, q, Some((cur, m.len())));
        } else {
            self.status
                .render(f, fr.footer, &th, self.keymap.hints(&[CONTEXTS[self.view]]), self.tick);
        }

        if let Some(t) = &self.toast {
            t.render(f, fr.body, &th);
        }
        if let Some((_, dialog)) = &self.dialog {
            dialog.render(f, area, &th);
        }
        if let Some((_, input)) = &self.input {
            input.render(f, area, &th);
        }
        let groups = self.keymap.help(&[CONTEXTS[self.view], GLOBAL]);
        self.help.render_keys(f, area, &th, &groups);
        self.preflight.render(f, area, &th);
    }

    fn draw_colors(&self, f: &mut Frame, area: Rect) {
        let th = &self.theme;
        let block = widgets::panel(th, "Roles", true);
        let inner = block.inner(area);
        f.render_widget(block, area);
        let [left, right] = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)])
            .spacing(3)
            .areas(inner);

        let swatch = |name: &'static str, c: ratatui::style::Color, note: &'static str| -> Line<'static> {
            let chip = if th.is_color() {
                Span::styled("    ", Style::new().bg(c))
            } else {
                Span::raw("    ")
            };
            Line::from(vec![
                chip,
                Span::raw("  "),
                Span::styled(format!("{name:<12}"), th.text()),
                Span::styled(note, th.dim()),
            ])
        };
        let h = |s: &'static str| Line::styled(s, th.header());
        let mut l = vec![
            h("Surfaces"),
            swatch("bg", th.bg, "app background"),
            swatch("surface", th.surface, "header, footer"),
            swatch("raised", th.raised, "popups, toasts"),
            swatch("border", th.border, "unfocused borders"),
            swatch("selection", th.selection, "selected row"),
            Line::raw(""),
            h("Text"),
            Line::from(vec![
                Span::styled("fg     ", th.text()),
                Span::styled("Body text, values, names", th.text()),
            ]),
            Line::from(vec![
                Span::styled("muted  ", th.muted()),
                Span::styled("Labels, key descriptions", th.muted()),
            ]),
            Line::from(vec![
                Span::styled("dim    ", th.dim()),
                Span::styled("Timestamps, placeholders", th.dim()),
            ]),
            Line::from(vec![
                Span::styled("title  ", th.title()),
                Span::styled("Titles are bold, not colored", th.title()),
            ]),
            Line::raw(""),
            h("Accents"),
            swatch("accent", th.accent, "focus, active tab, keys"),
            swatch("accent_alt", th.accent_alt, "overlay titles, marks"),
            swatch("highlight", th.highlight, "search matches"),
        ];
        let mut r = vec![
            h("Status"),
            Line::from(vec![
                Span::styled(format!("{} info ", symbols::INFO), th.status(Level::Info)),
                Span::styled("Syncing 12 hosts", th.text()),
            ]),
            Line::from(vec![
                Span::styled(format!("{} ok   ", symbols::OK), th.status(Level::Ok)),
                Span::styled("All checks passed", th.text()),
            ]),
            Line::from(vec![
                Span::styled(format!("{} warn ", symbols::WARN), th.status(Level::Warn)),
                Span::styled("Disk 87 % full", th.text()),
            ]),
            Line::from(vec![
                Span::styled(format!("{} err  ", symbols::ERR), th.status(Level::Err)),
                Span::styled("Connection refused", th.text()),
            ]),
            Line::raw(""),
            h("Badges"),
            Line::from(vec![
                Span::styled(" INFO ", th.badge(Level::Info)),
                Span::raw(" "),
                Span::styled(" OK ", th.badge(Level::Ok)),
                Span::raw(" "),
                Span::styled(" WARN ", th.badge(Level::Warn)),
                Span::raw(" "),
                Span::styled(" ERR ", th.badge(Level::Err)),
            ]),
            Line::raw(""),
            h("Series (use in this order)"),
        ];
        let mut series = vec![];
        for i in 0..8 {
            let cell = if th.is_color() {
                Span::styled("███", Style::new().fg(th.series(i)))
            } else {
                Span::raw(format!(" {} ", i + 1))
            };
            series.push(cell);
            series.push(Span::raw(" "));
        }
        r.push(Line::from(series));
        r.push(Line::raw(""));
        r.push(h("Keys and matches"));
        r.push(Line::from(widgets::hint_spans(
            th,
            &[Binding::new("Enter", "open"), Binding::new("Space", "mark")],
        )));
        r.push(Line::from(vec![
            Span::styled("host ", th.text()),
            Span::styled("fj", th.matched()),
            Span::styled("ord in eu-north-1", th.text()),
        ]));
        r.push(Line::raw(""));
        r.push(Line::styled(th.palette().name, th.panel_title(true)));
        r.push(Line::styled(
            format!("T next variant {} c next depth", symbols::SEP),
            th.dim(),
        ));
        l.truncate(left.height as usize);
        f.render_widget(Paragraph::new(l), left);
        f.render_widget(Paragraph::new(r), right);
    }

    fn draw_lists(&mut self, f: &mut Frame, area: Rect) {
        let th = self.theme;
        let [top, bottom] = Layout::vertical([Constraint::Fill(1), Constraint::Fill(1)]).areas(area);
        let [list_area, detail_area] = Layout::horizontal([Constraint::Length(34), Constraint::Fill(1)]).areas(top);
        let matches = self.matches();

        // List with marks, status symbol and search highlighting.
        let items: Vec<ListItem> = HOSTS
            .iter()
            .enumerate()
            .map(|(i, (name, _, lvl, _, _))| {
                let mark = if self.checked[i] {
                    symbols::CHECKED
                } else {
                    symbols::UNCHECKED
                };
                let mark_style = if self.checked[i] {
                    Style::new().fg(th.accent_alt)
                } else {
                    th.dim()
                };
                let mut spans = vec![
                    Span::styled(format!("{mark} "), mark_style),
                    Span::styled(format!("{} ", lvl.symbol()), th.status(*lvl)),
                ];
                spans.extend(highlight(name, &self.query, th.text(), th.matched()));
                ListItem::new(Line::from(spans))
            })
            .collect();
        let focused = self.focus == 0;
        let title = if matches.is_empty() {
            "Hosts".to_string()
        } else {
            format!("Hosts ({} match)", matches.len())
        };
        let marked = self.checked.iter().filter(|c| **c).count();
        let block = widgets::panel(&th, &title, focused)
            .title_bottom(Line::styled(format!(" {marked} marked "), th.dim()).alignment(Alignment::Right));
        let list = List::new(items)
            .block(block)
            .highlight_style(if focused {
                th.selected()
            } else {
                th.selected_unfocused()
            })
            .highlight_symbol(format!("{} ", symbols::CURSOR));
        f.render_stateful_widget(list, list_area, &mut self.list);
        widgets::scrollbar(
            f,
            list_area,
            &th,
            HOSTS.len(),
            list_area.height.saturating_sub(2) as usize,
            self.list.selected().unwrap_or(0),
        );

        // Detail: label/value pairs, labels muted and right-aligned.
        let (name, region, lvl, cpu, req) = HOSTS[self.list.selected().unwrap_or(0)];
        let kv = |k: &str, v: Span<'static>| Line::from(vec![Span::styled(format!("{k:>10}  "), th.muted()), v]);
        let detail = vec![
            kv("name", Span::styled(name, th.title())),
            kv("region", Span::styled(region, th.text())),
            kv(
                "status",
                Span::styled(format!("{} {:?}", lvl.symbol(), lvl).to_lowercase(), th.status(lvl)),
            ),
            kv("cpu", Span::styled(format!("{cpu:.1} %"), th.text())),
            kv("requests", Span::styled(fmt_int(req), th.text())),
            kv("seen", Span::styled("2026-12-14 08:41:07", th.dim())),
        ];
        f.render_widget(
            Paragraph::new(detail).block(widgets::panel(&th, "Detail", self.focus == 1)),
            detail_area,
        );

        // Table: header muted bold, numbers right-aligned, sort marker on the sorted column.
        let focused = self.focus == 2;
        let header = Row::new(vec![
            Cell::from("Host"),
            Cell::from("Region"),
            Cell::from(Line::from(format!("CPU % {}", symbols::SORT_DESC)).alignment(Alignment::Right)),
            Cell::from(Line::from("Requests").alignment(Alignment::Right)),
            Cell::from("Status"),
        ])
        .style(th.header());
        let rows = HOSTS.iter().map(|(n, r, l, c, q)| {
            Row::new(vec![
                Cell::from(Span::styled(*n, th.text())),
                Cell::from(Span::styled(*r, th.muted())),
                Cell::from(Line::styled(format!("{c:.1}"), th.text()).alignment(Alignment::Right)),
                Cell::from(Line::styled(fmt_int(*q), th.text()).alignment(Alignment::Right)),
                Cell::from(Span::styled(
                    format!("{} {:?}", l.symbol(), l).to_lowercase(),
                    th.status(*l),
                )),
            ])
        });
        let table = Table::new(
            rows,
            [
                Constraint::Length(12),
                Constraint::Length(14),
                Constraint::Length(9),
                Constraint::Length(10),
                Constraint::Fill(1),
            ],
        )
        .header(header)
        .column_spacing(2)
        .block(widgets::panel(&th, "Table", focused))
        .row_highlight_style(if focused {
            th.selected()
        } else {
            th.selected_unfocused()
        });
        f.render_stateful_widget(table, bottom, &mut self.table);
    }

    fn draw_data(&self, f: &mut Frame, area: Rect) {
        let th = &self.theme;
        let [top, bottom] = Layout::vertical([Constraint::Length(9), Constraint::Fill(1)]).areas(area);
        let [gauges, bars] = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).areas(top);

        // Gauges: color by threshold, not by decoration.
        let block = widgets::panel(th, "Gauges", true);
        let inner = block.inner(gauges);
        f.render_widget(block, gauges);
        let rows = Layout::vertical([Constraint::Length(1); 7]).split(inner);
        let level_for = |pct: f64| {
            if pct >= 85.0 {
                Level::Err
            } else if pct >= 70.0 {
                Level::Warn
            } else {
                Level::Ok
            }
        };
        let pct = self.zoom as f64;
        f.render_widget(
            Gauge::default()
                .ratio(pct / 100.0)
                .label(Span::styled(
                    format!("{pct:.0} %"),
                    Style::new().fg(th.fg).add_modifier(Modifier::BOLD),
                ))
                .gauge_style(Style::new().fg(th.level(level_for(pct))).bg(th.raised)),
            rows[0],
        );
        f.render_widget(Line::styled("+ - = change this gauge", th.dim()), rows[1]);
        for (i, (label, v)) in [("cpu", 42.0), ("memory", 74.0), ("disk", 91.0)]
            .into_iter()
            .enumerate()
        {
            f.render_widget(
                LineGauge::default()
                    .ratio(v / 100.0)
                    .label(Line::from(vec![
                        Span::styled(format!("{label:<7}"), th.muted()),
                        Span::styled(format!("{v:>3.0} % "), th.text()),
                    ]))
                    .filled_style(Style::new().fg(th.level(level_for(v))))
                    .unfilled_style(Style::new().fg(th.border)),
                rows[3 + i],
            );
        }

        // Bars: one series color per category, in order.
        let data: Vec<Bar> = ["mon", "tue", "wed", "thu", "fri"]
            .iter()
            .enumerate()
            .map(|(i, d)| {
                Bar::default()
                    .value([12, 19, 7, 15, 10][i])
                    .label(Line::from(*d))
                    .style(Style::new().fg(th.series(i)))
                    .value_style(Style::new().fg(th.bg).bg(th.series(i)))
            })
            .collect();
        f.render_widget(
            BarChart::default()
                .block(widgets::panel(th, "Bars", false))
                .data(BarGroup::default().bars(&data))
                .bar_width(5)
                .bar_gap(2)
                .label_style(th.muted()),
            bars,
        );

        // Line chart and sparkline, fed live.
        let [chart_area, spark_area] = Layout::vertical([Constraint::Fill(1), Constraint::Length(5)]).areas(bottom);
        let pts: Vec<Vec<(f64, f64)>> = self
            .series
            .iter()
            .map(|s| s.iter().enumerate().map(|(i, v)| (i as f64, *v)).collect())
            .collect();
        let names = ["eu-north", "us-east", "ap-south"];
        let ds = pts
            .iter()
            .enumerate()
            .map(|(i, p)| {
                Dataset::default()
                    .name(names[i])
                    .marker(Marker::Braille)
                    .graph_type(GraphType::Line)
                    .style(Style::new().fg(th.series(i)))
                    .data(p)
            })
            .collect();
        let axis = |title: &'static str, b: [f64; 2], labels: Vec<&'static str>| {
            Axis::default()
                .title(Span::styled(title, th.dim()))
                .style(Style::new().fg(th.border))
                .bounds(b)
                .labels(
                    labels
                        .into_iter()
                        .map(|l| Span::styled(l, th.dim()))
                        .collect::<Vec<_>>(),
                )
        };
        let title = if self.paused { "Latency (paused)" } else { "Latency" };
        f.render_widget(
            Chart::new(ds)
                .block(widgets::panel(th, title, false))
                .x_axis(axis("samples", [0.0, 200.0], vec!["0", "100", "200"]))
                .y_axis(axis("ms", [0.0, 100.0], vec!["0", "50", "100"]))
                .legend_position(Some(ratatui::widgets::LegendPosition::TopRight))
                .hidden_legend_constraints((Constraint::Percentage(50), Constraint::Percentage(50))),
            chart_area,
        );
        let spark: Vec<u64> = self.series[0].iter().map(|v| *v as u64).collect();
        let w = spark_area.width.saturating_sub(4) as usize;
        let spark = &spark[spark.len().saturating_sub(w)..];
        f.render_widget(
            Sparkline::default()
                .block(widgets::panel(th, "Throughput", false))
                .data(spark)
                .style(Style::new().fg(th.series(0))),
            spark_area,
        );
    }

    fn draw_states(&self, f: &mut Frame, area: Rect) {
        let th = &self.theme;
        let [a, b] = Layout::vertical([Constraint::Fill(1), Constraint::Fill(1)]).areas(area);
        let [p1, p2] = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).areas(a);
        let [p3, p4] = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).areas(b);

        let panel = |f: &mut Frame, r: Rect, title: &str, focus: bool| {
            let block = widgets::panel(th, title, focus);
            let inner = block.inner(r);
            f.render_widget(block, r);
            inner
        };
        let i = panel(f, p1, "Empty", false);
        widgets::empty(f, i, th, "No snapshots yet", "Ctrl+N takes the first one");
        let i = panel(f, p2, "Loading", false);
        widgets::loading(f, i, th, self.tick, "Fetching hosts…");
        let i = panel(f, p3, "Error", false);
        widgets::error(
            f,
            i,
            th,
            "Couldn't reach ember",
            "connection refused (10.0.4.17:22)",
            "r to retry",
        );

        let title = match self.panel_state {
            PanelState::Data => "Live panel: data",
            PanelState::Empty => "Live panel: empty",
            PanelState::Loading => "Live panel: loading",
            PanelState::Error => "Live panel: error",
        };
        let i = panel(f, p4, title, true);
        match self.panel_state {
            PanelState::Data => {
                let lines: Vec<Line> = HOSTS
                    .iter()
                    .take(i.height as usize)
                    .map(|(n, _, l, c, _)| {
                        Line::from(vec![
                            Span::styled(format!("{} ", l.symbol()), th.status(*l)),
                            Span::styled(format!("{n:<10}"), th.text()),
                            Span::styled(format!("{c:>5.1} %"), th.muted()),
                        ])
                    })
                    .collect();
                f.render_widget(Paragraph::new(lines), i);
            }
            PanelState::Empty => widgets::empty(f, i, th, "No hosts match", "Esc clears the filter"),
            PanelState::Loading => widgets::loading(f, i, th, self.tick, "Connecting…"),
            PanelState::Error => widgets::error(f, i, th, "Request failed", "HTTP 503 from api.example", "r to retry"),
        }
    }
}

/// Splits `text` into spans, styling the parts that match `query` (case-insensitive).
fn highlight<'a>(text: &'a str, query: &str, normal: Style, hit: Style) -> Vec<Span<'a>> {
    if query.is_empty() {
        return vec![Span::styled(text, normal)];
    }
    let lower = text.to_lowercase();
    let q = query.to_lowercase();
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(i) = lower[pos..].find(&q) {
        let s = pos + i;
        if s > pos {
            out.push(Span::styled(&text[pos..s], normal));
        }
        out.push(Span::styled(&text[s..s + q.len()], hit));
        pos = s + q.len();
    }
    if pos < text.len() {
        out.push(Span::styled(&text[pos..], normal));
    }
    out
}

/// Thousands separated by a thin space: 15 002.
fn fmt_int(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('\u{2009}');
        }
        out.push(c);
    }
    out
}

fn run(mut terminal: DefaultTerminal) -> std::io::Result<()> {
    let mut app = App::new();
    let tick = Duration::from_millis(80);
    let mut last = Instant::now();
    while !app.quit {
        terminal.draw(|f| app.draw(f))?;
        let timeout = tick.saturating_sub(last.elapsed());
        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) if keys::is_press(&key) => {
                    for k in keys::expand(key) {
                        app.on_key(k);
                    }
                }
                Event::Mouse(mouse) if app.preflight.open => app.outcome = app.preflight.on_mouse(&mouse),
                _ => {}
            }
        }
        let outcome = std::mem::take(&mut app.outcome);
        app.preflight.apply(outcome, &mut terminal, checks)?;
        app.preflight.sync_mouse()?;
        if last.elapsed() >= tick {
            app.on_tick();
            last = Instant::now();
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    // ratatui::init enters the alternate screen and raw mode and installs a panic
    // hook that restores the terminal first, so a crash never leaves it broken.
    let terminal = ratatui::init();
    // After init and gone before restore: the terminal keeps it per screen.
    let keyboard = Keyboard::enable();
    let result = run(terminal);
    drop(keyboard);
    ratatui::restore();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(app: &mut App, code: KeyCode) {
        app.on_key(KeyEvent::from(code));
    }

    fn app() -> App {
        let mut app = App::new();
        app.preflight.open = false;
        app.set_view(3);
        app
    }

    #[test]
    fn the_keymap_has_no_problems() {
        assert_eq!(keymap().problems(), []);
    }

    #[test]
    fn a_running_task_is_not_started_twice() {
        let mut app = app();
        app.start(Job::Apply);
        app.run_job();
        app.start(Job::Delete);
        assert_eq!(app.job, Some((Job::Apply, 1)));
    }

    #[test]
    fn connect_and_open_reports_partial_success_and_offers_a_retry() {
        let mut app = app();
        press(&mut app, KeyCode::Char('v'));
        press(&mut app, KeyCode::Char('o'));
        assert_eq!(app.job, Some((Job::Connect { open: true }, 0)));
        (0..45).for_each(|_| app.run_job());
        assert_eq!(app.dialog.as_ref().map(|d| d.0), Some(Question::OpenAgain));
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.job, Some((Job::OpenPage, 0)), "only the page, the VPN is up");
    }

    #[test]
    fn delete_asks_and_enter_alone_does_not_delete() {
        let mut app = app();
        press(&mut app, KeyCode::Char('d'));
        press(&mut app, KeyCode::Enter);
        assert!(app.dialog.is_none() && app.job.is_none());
    }
}
