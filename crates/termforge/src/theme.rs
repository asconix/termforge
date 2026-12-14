//! Semantic color roles on top of the Kvile palette.
//!
//! Apps ask for a *role* (`theme.err`, `theme.selected()`), never for a raw color.
//! That is what lets one app render in four Kvile variants and three color depths.

use ratatui::style::{Color, Modifier, Style};

use crate::palette::{self, Palette};

/// One of the four Kvile variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Variant {
    /// Night. The default.
    #[default]
    Natt,
    /// Dusk: softer, lower contrast dark.
    Skumring,
    /// Day: the light variant.
    Dag,
    /// High contrast dark.
    Kontrast,
}

impl Variant {
    pub const ALL: [Variant; 4] = [Variant::Natt, Variant::Skumring, Variant::Dag, Variant::Kontrast];

    pub fn palette(self) -> &'static Palette {
        match self {
            Variant::Natt => &palette::NATT,
            Variant::Skumring => &palette::SKUMRING,
            Variant::Dag => &palette::DAG,
            Variant::Kontrast => &palette::KONTRAST,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Variant::Natt => "natt",
            Variant::Skumring => "skumring",
            Variant::Dag => "dag",
            Variant::Kontrast => "kontrast",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.key().eq_ignore_ascii_case(s.trim()))
    }

    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|v| *v == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

/// How many colors the terminal gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorDepth {
    /// 24-bit RGB straight from Kvile. Paints its own background.
    #[default]
    TrueColor,
    /// The 16 named ANSI colors. Leaves the terminal background alone, so a
    /// terminal running a Kvile port still shows Kvile.
    Ansi16,
    /// No color at all (`NO_COLOR`). Meaning is carried by bold, reverse, underline and symbols.
    Mono,
}

impl ColorDepth {
    pub fn key(self) -> &'static str {
        match self {
            ColorDepth::TrueColor => "truecolor",
            ColorDepth::Ansi16 => "ansi",
            ColorDepth::Mono => "none",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "truecolor" | "24bit" | "rgb" => Some(ColorDepth::TrueColor),
            "ansi" | "16" => Some(ColorDepth::Ansi16),
            "none" | "mono" | "off" => Some(ColorDepth::Mono),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        match self {
            ColorDepth::TrueColor => ColorDepth::Ansi16,
            ColorDepth::Ansi16 => ColorDepth::Mono,
            ColorDepth::Mono => ColorDepth::TrueColor,
        }
    }
}

/// Status severity. Each level has a color *and* a symbol, so it reads without color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Ok,
    Warn,
    Err,
}

impl Level {
    pub fn symbol(self) -> &'static str {
        match self {
            Level::Info => crate::symbols::INFO,
            Level::Ok => crate::symbols::OK,
            Level::Warn => crate::symbols::WARN,
            Level::Err => crate::symbols::ERR,
        }
    }
}

/// The resolved theme: every UI role as a concrete [`Color`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub variant: Variant,
    pub depth: ColorDepth,

    // Surfaces, back to front.
    /// App background.
    pub bg: Color,
    /// Panels and the header and footer bars.
    pub surface: Color,
    /// Popups, dialogs, help, toasts.
    pub raised: Color,
    /// Unfocused borders and separators.
    pub border: Color,
    /// Background of the selected row or cell.
    pub selection: Color,

    // Text.
    /// Body text.
    pub fg: Color,
    /// Labels, secondary values, key descriptions.
    pub muted: Color,
    /// Least important text: placeholders, disabled items, timestamps.
    pub dim: Color,

    // Accents.
    /// Primary accent: focus, active tab, key caps, links, the cursor.
    pub accent: Color,
    /// Secondary accent: titles of overlays, marked or pinned items.
    pub accent_alt: Color,
    /// Search matches and other things to find on the screen.
    pub highlight: Color,

    // Status.
    pub info: Color,
    pub ok: Color,
    pub warn: Color,
    pub err: Color,

    /// Data series, in this order. Kvile checks these for colorblind separation,
    /// so use them in order and don't pick favorites.
    pub series: [Color; 8],
}

impl Theme {
    pub fn new(variant: Variant, depth: ColorDepth) -> Self {
        match depth {
            ColorDepth::TrueColor => Self::truecolor(variant),
            ColorDepth::Ansi16 => Self::ansi(variant),
            ColorDepth::Mono => Self::mono(variant),
        }
    }

    /// Reads, in order: `TERMFORGE_THEME` (natt, skumring, dag, kontrast),
    /// `NO_COLOR`, `TERMFORGE_COLOR` (truecolor, ansi, none), then guesses the depth
    /// from `COLORTERM` and `TERM_PROGRAM`. Command-line flags should override this.
    pub fn detect() -> Self {
        let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        let variant = env("TERMFORGE_THEME")
            .and_then(|v| Variant::parse(&v))
            .unwrap_or_default();
        let depth = if env("NO_COLOR").is_some() {
            ColorDepth::Mono
        } else if let Some(d) = env("TERMFORGE_COLOR").and_then(|v| ColorDepth::parse(&v)) {
            d
        } else if matches!(env("COLORTERM").as_deref(), Some("truecolor" | "24bit")) {
            ColorDepth::TrueColor
        } else if env("TERM_PROGRAM").as_deref() == Some("Apple_Terminal") || env("TERM").as_deref() == Some("linux") {
            ColorDepth::Ansi16
        } else {
            ColorDepth::TrueColor
        };
        Self::new(variant, depth)
    }

    fn truecolor(variant: Variant) -> Self {
        let p = variant.palette();
        let (n, a, s) = (&p.neutrals, &p.accents, &p.status);
        // Same status mapping as Kvile's own ports (roles.mjs): dark variants take
        // status colors from the brighter accents, light ones from the status set.
        let (ok, warn, err, info) = if p.dark {
            (a.string, a.number, a.error, a.function)
        } else {
            (s.success, s.warning, s.error, s.info)
        };
        Theme {
            variant,
            depth: ColorDepth::TrueColor,
            bg: n.bg,
            surface: n.surface,
            raised: n.raised,
            // Kvile's `border` (ramp step 3, about 1.25:1) is made for an editor's
            // one-pixel dividers; box-drawing lines are thinner and vanish. Step 6
            // (2.3-2.7:1) stays below muted text; Kontrast takes step 7, over 3:1
            // (ADR 0005).
            border: p.ramp[if variant == Variant::Kontrast { 7 } else { 6 }],
            selection: n.selection,
            fg: n.fg,
            muted: n.muted,
            dim: n.comment,
            accent: a.function,
            accent_alt: a.keyword,
            highlight: a.number,
            info,
            ok,
            warn,
            err,
            series: [
                a.function, a.string, a.number, a.keyword, a.r#type, a.special, a.constant, a.error,
            ],
        }
    }

    fn ansi(variant: Variant) -> Self {
        Theme {
            variant,
            depth: ColorDepth::Ansi16,
            bg: Color::Reset,
            surface: Color::Reset,
            raised: Color::Reset,
            border: Color::DarkGray,
            selection: Color::Reset,
            fg: Color::Reset,
            muted: Color::Gray,
            dim: Color::DarkGray,
            accent: Color::Blue,
            accent_alt: Color::Magenta,
            highlight: Color::Yellow,
            info: Color::Blue,
            ok: Color::Green,
            warn: Color::Yellow,
            err: Color::Red,
            series: [
                Color::Blue,
                Color::Green,
                Color::Yellow,
                Color::Magenta,
                Color::Cyan,
                Color::LightMagenta,
                Color::LightYellow,
                Color::Red,
            ],
        }
    }

    fn mono(variant: Variant) -> Self {
        let r = Color::Reset;
        Theme {
            variant,
            depth: ColorDepth::Mono,
            bg: r,
            surface: r,
            raised: r,
            border: r,
            selection: r,
            fg: r,
            muted: r,
            dim: r,
            accent: r,
            accent_alt: r,
            highlight: r,
            info: r,
            ok: r,
            warn: r,
            err: r,
            series: [r; 8],
        }
    }

    pub fn palette(&self) -> &'static Palette {
        self.variant.palette()
    }

    pub fn is_color(&self) -> bool {
        self.depth != ColorDepth::Mono
    }

    pub fn level(&self, level: Level) -> Color {
        match level {
            Level::Info => self.info,
            Level::Ok => self.ok,
            Level::Warn => self.warn,
            Level::Err => self.err,
        }
    }

    // ---- Styles. Prefer these over building styles in app code. ----

    /// Whole-screen base: body text on the app background.
    pub fn base(&self) -> Style {
        Style::new().fg(self.fg).bg(self.bg)
    }

    /// Header and footer bars.
    pub fn bar(&self) -> Style {
        Style::new().fg(self.muted).bg(self.surface)
    }

    /// Popups, dialogs, help, toasts.
    pub fn popup(&self) -> Style {
        Style::new().fg(self.fg).bg(self.raised)
    }

    pub fn text(&self) -> Style {
        Style::new().fg(self.fg)
    }

    pub fn muted(&self) -> Style {
        Style::new().fg(self.muted)
    }

    pub fn dim(&self) -> Style {
        let s = Style::new().fg(self.dim);
        if self.is_color() {
            s
        } else {
            s.add_modifier(Modifier::DIM)
        }
    }

    /// Panel and view titles: body color, bold. Color is reserved for meaning.
    pub fn title(&self) -> Style {
        Style::new().fg(self.fg).add_modifier(Modifier::BOLD)
    }

    /// Table and column headers.
    pub fn header(&self) -> Style {
        Style::new().fg(self.muted).add_modifier(Modifier::BOLD)
    }

    pub fn border(&self, focused: bool) -> Style {
        if focused {
            Style::new().fg(self.accent)
        } else {
            Style::new().fg(self.border)
        }
    }

    /// Title of a panel: accent and bold when focused.
    pub fn panel_title(&self, focused: bool) -> Style {
        if focused {
            Style::new().fg(self.accent).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(self.muted)
        }
    }

    /// Selected row in the focused list or table.
    pub fn selected(&self) -> Style {
        match self.depth {
            ColorDepth::TrueColor => Style::new().bg(self.selection).fg(self.fg).add_modifier(Modifier::BOLD),
            _ => Style::new().add_modifier(Modifier::REVERSED),
        }
    }

    /// Selected row in a list that does not have focus: still visible, clearly passive.
    pub fn selected_unfocused(&self) -> Style {
        match self.depth {
            ColorDepth::TrueColor => Style::new().bg(self.raised),
            _ => Style::new().add_modifier(Modifier::UNDERLINED),
        }
    }

    /// Active tab in the header.
    pub fn tab_active(&self) -> Style {
        Style::new().fg(self.accent).add_modifier(Modifier::BOLD)
    }

    pub fn tab_inactive(&self) -> Style {
        Style::new().fg(self.dim)
    }

    /// A key name in hints and help, e.g. the `q` in `q quit`.
    pub fn key(&self) -> Style {
        Style::new().fg(self.accent).add_modifier(Modifier::BOLD)
    }

    /// Search match.
    pub fn matched(&self) -> Style {
        match self.depth {
            ColorDepth::TrueColor => Style::new()
                .fg(self.highlight)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            _ => Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        }
    }

    /// Text in a status color.
    pub fn status(&self, level: Level) -> Style {
        let s = Style::new().fg(self.level(level));
        if level == Level::Err && !self.is_color() {
            s.add_modifier(Modifier::BOLD)
        } else {
            s
        }
    }

    /// A badge: status color as background. Use sparingly, at most one per row.
    pub fn badge(&self, level: Level) -> Style {
        self.on(self.level(level))
    }

    /// A label on a colored ground, such as a ` GPU ` tag in an accent or
    /// series color. Text in the background color; reversed without color.
    pub fn on(&self, ground: Color) -> Style {
        match self.depth {
            ColorDepth::TrueColor => Style::new().fg(self.bg).bg(ground).add_modifier(Modifier::BOLD),
            ColorDepth::Ansi16 => Style::new().fg(Color::Black).bg(ground).add_modifier(Modifier::BOLD),
            ColorDepth::Mono => Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD),
        }
    }

    pub fn series(&self, i: usize) -> Color {
        self.series[i % self.series.len()]
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::new(Variant::default(), ColorDepth::default())
    }
}
