/// Which colours the user picked in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    /// The terminal's own 16 colours, as its theme maps them.
    #[default]
    Off,
    /// Light or dark to match the screen.
    Auto,
    Light,
    Dark,
}

impl ThemeChoice {
    pub const ALL: [Self; 4] = [Self::Off, Self::Auto, Self::Light, Self::Dark];

    /// The name shown in Settings and stored in the data file.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Auto => "auto",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|choice| choice.name().eq_ignore_ascii_case(name.trim()))
    }

    /// The next choice, wrapping from the last back to the first.
    pub fn next(self) -> Self {
        let index = Self::ALL.iter().position(|&c| c == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for choice in ThemeChoice::ALL {
            assert_eq!(ThemeChoice::from_name(choice.name()), Some(choice));
        }
        assert_eq!(ThemeChoice::from_name(" Dark "), Some(ThemeChoice::Dark));
        assert_eq!(ThemeChoice::from_name("solarized"), None);
    }

    #[test]
    fn next_cycles_through_every_choice() {
        let mut choice = ThemeChoice::Off;
        for want in [
            ThemeChoice::Auto,
            ThemeChoice::Light,
            ThemeChoice::Dark,
            ThemeChoice::Off,
        ] {
            choice = choice.next();
            assert_eq!(choice, want);
        }
    }
}
