use super::Sets;

/// Days in a week, the span a weekly target is spread over.
const DAYS_PER_WEEK: u32 = 7;

/// The sets a day still needed to reach every target by the end of the week.
///
/// Shown on the home screen as "6.5/day to go". It climbs as the week runs
/// out with sets still owed, which is the point: a nudge, not a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pace {
    /// Rounded up to the next half set, so keeping it closes the gap in time.
    pub per_day: Sets,
    /// Needs more a day than an even spread of the week's goal would.
    pub behind: bool,
}

impl Pace {
    /// The pace that closes `to_go` sets in `days_left` days, measured against
    /// spreading the whole week's `goal` evenly over seven days.
    ///
    /// Returns `None` when nothing is owed or no days are left.
    pub fn new(to_go: Sets, goal: Sets, days_left: u32) -> Option<Self> {
        if to_go.is_zero() || days_left == 0 {
            return None;
        }
        let per_day = Sets::from_halves(to_go.halves().div_ceil(days_left));
        // to_go / days_left > goal / 7, cross-multiplied to stay exact.
        let behind = u64::from(to_go.halves()) * u64::from(DAYS_PER_WEEK)
            > u64::from(goal.halves()) * u64::from(days_left);
        Some(Self { per_day, behind })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spreads_what_is_left_over_the_days_left() {
        let goal = Sets::whole(140);
        let pace = Pace::new(Sets::whole(140), goal, 7).unwrap();
        assert_eq!(pace.per_day, Sets::whole(20));
        assert!(!pace.behind, "an untouched week on Monday is on pace");

        let sunday = Pace::new(Sets::whole(30), goal, 1).unwrap();
        assert_eq!(sunday.per_day, Sets::whole(30));
        assert!(sunday.behind);
    }

    #[test]
    fn rounds_up_to_the_next_half_set() {
        let pace = Pace::new(Sets::whole(10), Sets::whole(70), 3).unwrap();
        assert_eq!(pace.per_day, Sets::from_halves(7), "10 / 3 = 3.33 -> 3.5");
        assert!(!pace.behind, "3.33 a day is under the even 10 a day");
    }

    #[test]
    fn nothing_owed_or_no_days_left_has_no_pace() {
        assert_eq!(Pace::new(Sets::ZERO, Sets::whole(80), 4), None);
        assert_eq!(Pace::new(Sets::whole(5), Sets::whole(80), 0), None);
    }
}
