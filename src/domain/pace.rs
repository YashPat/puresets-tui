use super::Sets;

/// Days in a week, the span a weekly target is spread over.
const DAYS_PER_WEEK: u32 = 7;

/// How much tracked muscle work one set earns, averaged over the exercises
/// the user has been doing.
///
/// A compound lift credits several muscles at once, so a bench press set
/// with chest, triceps and front delts tracked closes two muscle-sets of the
/// gap. Untracked muscles add nothing, since they have no target to close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetYield {
    /// Tracked credit one set of each exercise earns, added up.
    credit: Sets,
    /// Exercises the credit was added up over; never zero.
    exercises: u32,
}

impl SetYield {
    /// One muscle-set per set: what a single-muscle exercise earns, and the
    /// assumption when there is nothing to average.
    pub const ONE: Self = Self {
        credit: Sets::ONE,
        exercises: 1,
    };

    /// The average of what one set of each exercise credits tracked muscles.
    /// Exercises that credit nothing tracked are skipped, since nobody does
    /// them to close the gap; with none left this is [`Self::ONE`].
    pub fn average(per_set: impl IntoIterator<Item = Sets>) -> Self {
        let (credit, exercises) = per_set
            .into_iter()
            .filter(|credit| !credit.is_zero())
            .fold((Sets::ZERO, 0_u32), |(total, count), credit| {
                (total + credit, count + 1)
            });
        if exercises == 0 {
            Self::ONE
        } else {
            Self { credit, exercises }
        }
    }
}

/// The exercise sets a day still needed to reach every target by the end of
/// the week.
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
    /// The pace that closes `to_go` muscle-sets in `days_left` days when each
    /// set earns `set_yield` of them, measured against spreading the whole
    /// week's `goal` evenly over seven days.
    ///
    /// Returns `None` when nothing is owed or no days are left.
    pub fn new(to_go: Sets, goal: Sets, days_left: u32, set_yield: SetYield) -> Option<Self> {
        if to_go.is_zero() || days_left == 0 {
            return None;
        }
        // Exercise sets owed are to_go / (credit / exercises); per day, in
        // halves, that is 2 * to_go * exercises / (credit * days_left),
        // kept in integers so it rounds up exactly.
        let owed = 2 * u64::from(to_go.halves()) * u64::from(set_yield.exercises);
        let per_day_span = u64::from(set_yield.credit.halves()) * u64::from(days_left);
        let per_day =
            Sets::from_halves(u32::try_from(owed.div_ceil(per_day_span)).unwrap_or(u32::MAX));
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
        let pace = Pace::new(Sets::whole(140), goal, 7, SetYield::ONE).unwrap();
        assert_eq!(pace.per_day, Sets::whole(20));
        assert!(!pace.behind, "an untouched week on Monday is on pace");

        let sunday = Pace::new(Sets::whole(30), goal, 1, SetYield::ONE).unwrap();
        assert_eq!(sunday.per_day, Sets::whole(30));
        assert!(sunday.behind);
    }

    #[test]
    fn rounds_up_to_the_next_half_set() {
        let pace = Pace::new(Sets::whole(10), Sets::whole(70), 3, SetYield::ONE).unwrap();
        assert_eq!(pace.per_day, Sets::from_halves(7), "10 / 3 = 3.33 -> 3.5");
        assert!(!pace.behind, "3.33 a day is under the even 10 a day");
    }

    #[test]
    fn nothing_owed_or_no_days_left_has_no_pace() {
        assert_eq!(
            Pace::new(Sets::ZERO, Sets::whole(80), 4, SetYield::ONE),
            None
        );
        assert_eq!(
            Pace::new(Sets::whole(5), Sets::whole(80), 0, SetYield::ONE),
            None
        );
    }

    #[test]
    fn compound_sets_close_more_of_the_gap() {
        // One exercise earning 2 muscle-sets a set, one earning 1: 1.5 a set.
        let set_yield = SetYield::average([Sets::whole(2), Sets::ONE]);
        let pace = Pace::new(Sets::whole(30), Sets::whole(140), 4, set_yield).unwrap();
        assert_eq!(
            pace.per_day,
            Sets::whole(5),
            "30 / 1.5 = 20 sets over 4 days"
        );
    }

    #[test]
    fn half_credit_exercises_need_more_sets() {
        let set_yield = SetYield::average([Sets::HALF]);
        let pace = Pace::new(Sets::whole(10), Sets::whole(70), 5, set_yield).unwrap();
        assert_eq!(
            pace.per_day,
            Sets::whole(4),
            "10 / 0.5 = 20 sets over 5 days"
        );
    }

    #[test]
    fn untracked_only_exercises_are_left_out_of_the_average() {
        assert_eq!(SetYield::average([]), SetYield::ONE);
        assert_eq!(SetYield::average([Sets::ZERO]), SetYield::ONE);
        assert_eq!(
            SetYield::average([Sets::ZERO, Sets::whole(2)]),
            SetYield::average([Sets::whole(2)])
        );
    }
}
