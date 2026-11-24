use ratatui::style::{Color, Modifier, Style};

use crate::{
    app::ToastKind,
    appearance::Appearance,
    domain::{Category, ProgressLevel, ThemeChoice},
};

/// Every style the UI uses, so colour can be switched off in one place.
///
/// On truecolor terminals the light and dark palettes paint their own
/// background and use Apple's system colours, like the iOS app, in the shade
/// that reads on it. Elsewhere the 16 ANSI colours stand in on the terminal's
/// own background, which its theme maps to shades that suit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    palette: Palette,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Palette {
    Ansi,
    Mono,
    Rgb(&'static Tones),
}

/// How many colours the terminal can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSupport {
    /// `NO_COLOR` is set or the terminal is `dumb`.
    None,
    Ansi,
    TrueColor,
}

impl ColorSupport {
    pub fn from_env() -> Self {
        let no_color = std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
        let dumb = std::env::var("TERM").is_ok_and(|term| term == "dumb");
        let truecolor = std::env::var("COLORTERM")
            .is_ok_and(|value| value.eq_ignore_ascii_case("truecolor") || value == "24bit");
        if no_color || dumb {
            Self::None
        } else if truecolor {
            Self::TrueColor
        } else {
            Self::Ansi
        }
    }
}

/// The hues the UI picks from. Each palette maps them to its own shades.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hue {
    Blue,
    Green,
    Red,
    Orange,
    Cyan,
    Purple,
}

/// One full-colour palette, tuned for a light or a dark background.
#[derive(Debug, PartialEq, Eq)]
struct Tones {
    /// The screen behind everything, and the text on it.
    background: Color,
    text: Color,
    /// Sheets and dialogs, raised a step off the background.
    surface: Color,
    blue: Color,
    green: Color,
    red: Color,
    orange: Color,
    cyan: Color,
    purple: Color,
    /// Secondary text: labels, hints, units.
    secondary: Color,
    /// The unfilled part of a progress bar.
    track: Color,
    border: Color,
    /// The current tab's background, and the text drawn on it.
    pill: Color,
    on_pill: Color,
}

/// Apple's accessible light-mode shades: darker than the defaults so text
/// stays readable on white and cream backgrounds.
static LIGHT: Tones = Tones {
    background: Color::Rgb(0xF2, 0xF2, 0xF7),
    text: Color::Rgb(0x1C, 0x1C, 0x1E),
    surface: Color::Rgb(0xFF, 0xFF, 0xFF),
    blue: Color::Rgb(0x00, 0x5C, 0xD6),
    green: Color::Rgb(0x24, 0x8A, 0x3D),
    red: Color::Rgb(0xD7, 0x00, 0x15),
    orange: Color::Rgb(0xC9, 0x34, 0x00),
    cyan: Color::Rgb(0x00, 0x71, 0xA4),
    purple: Color::Rgb(0x89, 0x44, 0xAB),
    secondary: Color::Rgb(0x6E, 0x6E, 0x73),
    track: Color::Rgb(0xC7, 0xC7, 0xCC),
    border: Color::Rgb(0xAE, 0xAE, 0xB2),
    pill: Color::Rgb(0x00, 0x5C, 0xD6),
    on_pill: Color::Rgb(0xFF, 0xFF, 0xFF),
};

/// Apple's dark-mode shades, lifted where the default is hard to read as text.
static DARK: Tones = Tones {
    background: Color::Rgb(0x1C, 0x1C, 0x1E),
    text: Color::Rgb(0xF2, 0xF2, 0xF7),
    surface: Color::Rgb(0x2C, 0x2C, 0x2E),
    blue: Color::Rgb(0x40, 0x9C, 0xFF),
    green: Color::Rgb(0x30, 0xD1, 0x58),
    red: Color::Rgb(0xFF, 0x69, 0x61),
    orange: Color::Rgb(0xFF, 0x9F, 0x0A),
    cyan: Color::Rgb(0x64, 0xD2, 0xFF),
    purple: Color::Rgb(0xCD, 0x7B, 0xF6),
    secondary: Color::Rgb(0x98, 0x98, 0x9D),
    track: Color::Rgb(0x48, 0x48, 0x4A),
    border: Color::Rgb(0x63, 0x63, 0x66),
    // The default system blue: deep enough for white text, which the
    // lifted text blue above is not.
    pill: Color::Rgb(0x0A, 0x84, 0xFF),
    on_pill: Color::Rgb(0xFF, 0xFF, 0xFF),
};

impl Theme {
    pub const COLOR: Self = Self {
        palette: Palette::Ansi,
    };
    pub const MONO: Self = Self {
        palette: Palette::Mono,
    };
    pub const LIGHT: Self = Self {
        palette: Palette::Rgb(&LIGHT),
    };
    pub const DARK: Self = Self {
        palette: Palette::Rgb(&DARK),
    };

    /// The theme for the user's choice, as far as the terminal can show it.
    /// `detected` is the screen's appearance, used by [`ThemeChoice::Auto`].
    /// Full colour needs truecolor; without it ANSI colours follow whatever
    /// the terminal's own theme is.
    pub fn new(support: ColorSupport, choice: ThemeChoice, detected: Option<Appearance>) -> Self {
        let appearance = match choice {
            ThemeChoice::Off => None,
            ThemeChoice::Auto => detected,
            ThemeChoice::Light => Some(Appearance::Light),
            ThemeChoice::Dark => Some(Appearance::Dark),
        };
        match (support, appearance) {
            (ColorSupport::None, _) => Self::MONO,
            (ColorSupport::TrueColor, Some(Appearance::Light)) => Self::LIGHT,
            (ColorSupport::TrueColor, Some(Appearance::Dark)) => Self::DARK,
            (ColorSupport::Ansi | ColorSupport::TrueColor, _) => Self::COLOR,
        }
    }

    /// Which full-colour palette is in use, if either.
    pub fn appearance(self) -> Option<Appearance> {
        match self.palette {
            Palette::Rgb(tones) if *tones == LIGHT => Some(Appearance::Light),
            Palette::Rgb(_) => Some(Appearance::Dark),
            Palette::Ansi | Palette::Mono => None,
        }
    }

    fn color(self, hue: Hue) -> Option<Color> {
        match self.palette {
            Palette::Mono => None,
            Palette::Ansi => Some(match hue {
                Hue::Blue => Color::Blue,
                Hue::Green => Color::Green,
                Hue::Red => Color::Red,
                Hue::Orange => Color::Yellow,
                Hue::Cyan => Color::Cyan,
                Hue::Purple => Color::Magenta,
            }),
            Palette::Rgb(tones) => Some(match hue {
                Hue::Blue => tones.blue,
                Hue::Green => tones.green,
                Hue::Red => tones.red,
                Hue::Orange => tones.orange,
                Hue::Cyan => tones.cyan,
                Hue::Purple => tones.purple,
            }),
        }
    }

    fn fg(self, hue: Hue) -> Style {
        match self.color(hue) {
            Some(color) => Style::new().fg(color),
            None => Style::new(),
        }
    }

    /// Laid over the whole screen first: the palette's background and text
    /// colour, or nothing, leaving the terminal's own.
    pub fn base(self) -> Style {
        match self.palette {
            Palette::Rgb(tones) => Style::new().fg(tones.text).bg(tones.background),
            Palette::Ansi | Palette::Mono => Style::new(),
        }
    }

    /// The inside of a sheet or dialog.
    pub fn surface(self) -> Style {
        match self.palette {
            Palette::Rgb(tones) => Style::new().fg(tones.text).bg(tones.surface),
            Palette::Ansi | Palette::Mono => Style::new(),
        }
    }

    #[expect(
        clippy::unused_self,
        reason = "every style is a method, so call sites read alike"
    )]
    pub fn text(self) -> Style {
        Style::new()
    }

    /// Faded default foreground. With ANSI colours this is the dim attribute,
    /// not `DarkGray` (ANSI bright black): many dark themes map it to black or
    /// to the background, which hides the text.
    pub fn dim(self) -> Style {
        match self.palette {
            Palette::Rgb(tones) => Style::new().fg(tones.secondary),
            Palette::Ansi | Palette::Mono => Style::new().add_modifier(Modifier::DIM),
        }
    }

    /// The unfilled part of a progress bar: quieter than secondary text.
    pub fn track(self) -> Style {
        match self.palette {
            Palette::Rgb(tones) => Style::new().fg(tones.track),
            Palette::Ansi | Palette::Mono => self.dim(),
        }
    }

    #[expect(
        clippy::unused_self,
        reason = "every style is a method, so call sites read alike"
    )]
    pub fn bold(self) -> Style {
        Style::new().add_modifier(Modifier::BOLD)
    }

    pub fn accent(self) -> Style {
        self.fg(Hue::Blue).add_modifier(Modifier::BOLD)
    }

    pub fn heading(self) -> Style {
        self.bold().add_modifier(Modifier::UNDERLINED)
    }

    pub fn key(self) -> Style {
        self.fg(Hue::Blue).add_modifier(Modifier::BOLD)
    }

    pub fn border(self) -> Style {
        match self.palette {
            Palette::Rgb(tones) => Style::new().fg(tones.border),
            Palette::Ansi | Palette::Mono => self.dim(),
        }
    }

    pub fn focus_border(self) -> Style {
        self.fg(Hue::Blue)
    }

    /// The highlighted row of a list.
    pub fn selected(self) -> Style {
        match self.palette {
            Palette::Mono => Style::new().add_modifier(Modifier::REVERSED),
            Palette::Ansi | Palette::Rgb(_) => self.fg(Hue::Blue).add_modifier(Modifier::BOLD),
        }
    }

    /// Laid over whatever is under the pointer. Underline reads the same with
    /// or without colour and leaves each part's own colours alone.
    #[expect(
        clippy::unused_self,
        reason = "every style is a method, so call sites read alike"
    )]
    pub fn hover(self) -> Style {
        Style::new().add_modifier(Modifier::UNDERLINED)
    }

    /// The current tab: a filled accent pill in full colour, reversed video
    /// otherwise.
    pub fn tab_active(self) -> Style {
        let style = Style::new().add_modifier(Modifier::BOLD);
        match self.palette {
            Palette::Rgb(tones) => style.fg(tones.on_pill).bg(tones.pill),
            Palette::Ansi | Palette::Mono => style.add_modifier(Modifier::REVERSED),
        }
    }

    /// Letters of a name that matched the search. Bold and underlined read
    /// on any row, selected or not, with or without colour.
    #[expect(
        clippy::unused_self,
        reason = "every style is a method, so call sites read alike"
    )]
    pub fn matched(self) -> Style {
        Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    }

    pub fn success(self) -> Style {
        self.fg(Hue::Green)
    }

    /// A brief flash on a row that just reached its target. Reversed video
    /// shows without colour too; the ✓ beside it says the same thing.
    pub fn pulse(self) -> Style {
        self.success()
            .add_modifier(Modifier::BOLD | Modifier::REVERSED)
    }

    pub fn error(self) -> Style {
        self.fg(Hue::Red).add_modifier(Modifier::BOLD)
    }

    pub fn toast(self, kind: ToastKind) -> Style {
        match kind {
            ToastKind::Info => self.accent(),
            ToastKind::Success => self.success().add_modifier(Modifier::BOLD),
            ToastKind::Error => self.error(),
        }
    }

    pub fn category(self, category: Category) -> Style {
        let hue = match category {
            Category::Push => Hue::Cyan,
            Category::Pull => Hue::Orange,
            Category::Legs => Hue::Purple,
            Category::Core => Hue::Blue,
        };
        self.fg(hue).add_modifier(Modifier::BOLD)
    }

    /// Whether colour alone can tell levels apart; without it, glyphs must.
    pub fn has_color(self) -> bool {
        self.palette != Palette::Mono
    }

    /// Progress colours follow the iOS app: red, orange, then on-target hues.
    pub fn level(self, level: ProgressLevel) -> Style {
        self.fg(match level {
            ProgressLevel::Low => Hue::Red,
            ProgressLevel::Medium => Hue::Orange,
            ProgressLevel::Good => Hue::Green,
            ProgressLevel::Excellent => Hue::Cyan,
            ProgressLevel::Overkill => Hue::Purple,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_keeps_terminal_colours_and_full_colour_needs_truecolor() {
        use Appearance::{Dark, Light};
        use ColorSupport::{Ansi, None as NoColor, TrueColor};
        let cases = [
            (TrueColor, ThemeChoice::Off, Some(Dark), Theme::COLOR),
            (NoColor, ThemeChoice::Dark, None, Theme::MONO),
            (Ansi, ThemeChoice::Light, None, Theme::COLOR),
            (TrueColor, ThemeChoice::Auto, None, Theme::COLOR),
            (TrueColor, ThemeChoice::Auto, Some(Light), Theme::LIGHT),
            (TrueColor, ThemeChoice::Auto, Some(Dark), Theme::DARK),
            (TrueColor, ThemeChoice::Light, Some(Dark), Theme::LIGHT),
            (TrueColor, ThemeChoice::Dark, None, Theme::DARK),
        ];
        for (support, choice, detected, want) in cases {
            assert_eq!(
                Theme::new(support, choice, detected),
                want,
                "{support:?}, {choice:?}, detected {detected:?}"
            );
        }
        assert_eq!(Theme::LIGHT.appearance(), Some(Light));
        assert_eq!(Theme::DARK.appearance(), Some(Dark));
        assert_eq!(Theme::COLOR.appearance(), None);
    }

    #[test]
    fn only_full_colour_paints_a_background() {
        assert_eq!(
            Theme::COLOR.base(),
            Style::new(),
            "off keeps the terminal's"
        );
        assert_eq!(Theme::MONO.base(), Style::new());
        assert_ne!(Theme::LIGHT.base().bg, Theme::DARK.base().bg);
    }

    #[test]
    fn light_and_dark_shade_the_same_hue_differently() {
        assert_ne!(
            Theme::LIGHT.level(ProgressLevel::Low),
            Theme::DARK.level(ProgressLevel::Low),
            "each palette suits its own background"
        );
    }
}
