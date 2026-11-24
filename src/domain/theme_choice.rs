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
    /// Hot pink and electric blue on a deep purple night.
    Neon,
    /// Pastel chalk on a green-grey blackboard.
    Chalk,
    /// Coral and gold on charcoal, like coals in a grate.
    Ember,
    /// Seafoam and coral on deep navy.
    Ocean,
    /// Raspberry and warm tones on cream: the one light fun theme.
    Peach,
}

impl ThemeChoice {
    pub const ALL: [Self; 9] = [
        Self::Off,
        Self::Auto,
        Self::Light,
        Self::Dark,
        Self::Neon,
        Self::Chalk,
        Self::Ember,
        Self::Ocean,
        Self::Peach,
    ];

    /// The name shown in Settings and stored in the data file.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Auto => "auto",
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Neon => "neon",
            Self::Chalk => "chalk",
            Self::Ember => "ember",
            Self::Ocean => "ocean",
            Self::Peach => "peach",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|choice| choice.name().eq_ignore_ascii_case(name.trim()))
    }

    /// The next choice, wrapping from the last back to the first.
    pub fn next(self) -> Self {
        self.step(1)
    }

    /// The previous choice, wrapping from the first back to the last.
    pub fn previous(self) -> Self {
        self.step(Self::ALL.len() - 1)
    }

    fn step(self, by: usize) -> Self {
        let index = Self::ALL.iter().position(|&c| c == self).unwrap_or(0);
        Self::ALL[(index + by) % Self::ALL.len()]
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
    fn next_and_previous_cycle_through_every_choice() {
        let mut choice = ThemeChoice::Off;
        for want in ThemeChoice::ALL
            .into_iter()
            .skip(1)
            .chain([ThemeChoice::Off])
        {
            choice = choice.next();
            assert_eq!(choice, want);
            assert_eq!(choice.previous().next(), choice);
        }
        assert_eq!(ThemeChoice::Off.previous(), ThemeChoice::Peach);
    }
}
