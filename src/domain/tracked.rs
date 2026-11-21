use std::collections::BTreeSet;
use std::fmt;

use super::Muscle;

/// Which muscles count toward targets; the rest are still logged but ignored.
///
/// Stores the untracked set so the default (everything tracked) is empty.
/// At least one muscle always stays tracked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrackedMuscles {
    untracked: BTreeSet<Muscle>,
}

/// Untracking would leave no muscle tracked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "consumed by later untracked-muscles tasks")
)]
pub struct LastTracked;

impl fmt::Display for LastTracked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Keep at least one muscle tracked.")
    }
}

impl std::error::Error for LastTracked {}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "consumed by later untracked-muscles tasks")
)]
impl TrackedMuscles {
    /// Builds the set from the muscles to exclude.
    ///
    /// # Errors
    ///
    /// Returns [`LastTracked`] if that would leave no muscle tracked.
    pub fn from_untracked(muscles: impl IntoIterator<Item = Muscle>) -> Result<Self, LastTracked> {
        let untracked: BTreeSet<Muscle> = muscles.into_iter().collect();
        if untracked.len() >= Muscle::ALL.len() {
            return Err(LastTracked);
        }
        Ok(Self { untracked })
    }

    pub fn is_tracked(&self, muscle: Muscle) -> bool {
        !self.untracked.contains(&muscle)
    }

    /// Flips a muscle and returns its new tracked state.
    ///
    /// # Errors
    ///
    /// Returns [`LastTracked`] if untracking would leave none tracked.
    pub fn toggle(&mut self, muscle: Muscle) -> Result<bool, LastTracked> {
        if self.untracked.remove(&muscle) {
            return Ok(true);
        }
        if self.tracked_count() <= 1 {
            return Err(LastTracked);
        }
        self.untracked.insert(muscle);
        Ok(false)
    }

    /// Untracked muscles in display order.
    pub fn untracked(&self) -> impl Iterator<Item = Muscle> + '_ {
        self.untracked.iter().copied()
    }

    pub fn tracked_count(&self) -> usize {
        Muscle::ALL.len() - self.untracked.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_tracked_by_default() {
        let t = TrackedMuscles::default();
        assert!(Muscle::ALL.into_iter().all(|m| t.is_tracked(m)));
        assert_eq!(t.tracked_count(), 15);
    }

    #[test]
    fn toggle_flips_and_reports_state() {
        let mut t = TrackedMuscles::default();
        assert_eq!(t.toggle(Muscle::Abs), Ok(false));
        assert!(!t.is_tracked(Muscle::Abs));
        assert_eq!(t.tracked_count(), 14);
        assert_eq!(t.toggle(Muscle::Abs), Ok(true));
    }

    #[test]
    fn the_last_tracked_muscle_cannot_be_untracked() {
        let all_but_chest = Muscle::ALL.into_iter().filter(|&m| m != Muscle::Chest);
        let mut t = TrackedMuscles::from_untracked(all_but_chest).unwrap();
        assert_eq!(t.toggle(Muscle::Chest), Err(LastTracked));
        assert!(t.is_tracked(Muscle::Chest));
        assert_eq!(
            TrackedMuscles::from_untracked(Muscle::ALL),
            Err(LastTracked)
        );
    }

    #[test]
    fn untracked_lists_in_display_order() {
        let t = TrackedMuscles::from_untracked([Muscle::Abs, Muscle::Chest]).unwrap();
        assert_eq!(
            t.untracked().collect::<Vec<_>>(),
            [Muscle::Chest, Muscle::Abs]
        );
    }
}
