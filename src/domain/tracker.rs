use jiff::civil::Date;

use super::{
    Catalog, Credit, Exercise, Growth, Insights, Muscle, Pace, Period, ProgressLevel, SetYield,
    Sets, Standing, Tally, Target, ThemeChoice, TrackedMuscles, TrainingLog, Week, insights,
};

/// How many recently logged exercises are offered first in the log sheet.
pub const RECENT_LIMIT: usize = 8;

/// Everything the user owns: exercises, logged sets and preferences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tracker {
    pub catalog: Catalog,
    pub log: TrainingLog,
    /// `None` until the user picks a goal on first launch.
    pub target: Option<Target>,
    /// The week the user started tracking; the home screen browses back to it.
    pub first_week: Option<Week>,
    /// Muscles that count toward targets; untracked ones are still logged.
    pub tracked: TrackedMuscles,
    pub theme: ThemeChoice,
    recents: Vec<String>,
}

impl Tracker {
    pub fn new(catalog: Catalog) -> Self {
        Self {
            catalog,
            log: TrainingLog::new(),
            target: None,
            first_week: None,
            tracked: TrackedMuscles::default(),
            theme: ThemeChoice::default(),
            recents: Vec::new(),
        }
    }

    /// The target in effect, falling back to the default before onboarding.
    pub fn target_or_default(&self) -> Target {
        self.target.unwrap_or_default()
    }

    /// Sets the weekly target, starting the tracked history this week if it
    /// hasn't started yet. Returns whether anything changed.
    pub fn choose_target(&mut self, target: Target, current: Week) -> bool {
        let mut changed = false;
        if self.target != Some(target) {
            self.target = Some(target);
            changed = true;
        }
        if self.first_week.is_none() {
            self.first_week = Some(current);
            changed = true;
        }
        changed
    }

    /// The oldest week with history: the first tracked week or the first
    /// logged one, whichever is older, and never later than `current`.
    pub fn earliest_week(&self, current: Week) -> Week {
        [self.first_week, self.log.earliest_week()]
            .into_iter()
            .flatten()
            .chain([current])
            .min()
            .unwrap_or(current)
    }

    /// `muscle`'s growth replayed from [`Self::earliest_week`] through
    /// `through`, with `current` as the week still in progress.
    pub fn growth(&self, muscle: Muscle, through: Week, current: Week) -> Growth {
        Growth::compute(
            &self.log,
            muscle,
            self.target_or_default(),
            self.earliest_week(current),
            through,
            current,
        )
    }

    /// Per-week averages and category summaries for the `period` ending
    /// with `current`.
    pub fn insights(&self, current: Week, period: Period) -> Insights {
        Insights::compute(
            &self.log,
            current,
            period,
            self.target_or_default(),
            &self.tracked,
        )
    }

    /// How each muscle fared in each of the `weeks` weeks ending with
    /// `current`, oldest first, in [`Muscle::ALL`] order. Weeks before
    /// [`Self::earliest_week`] and untracked muscles have no level.
    pub fn week_levels(
        &self,
        current: Week,
        weeks: usize,
    ) -> Vec<(Muscle, Vec<Option<ProgressLevel>>)> {
        insights::muscle_week_levels(
            &self.log,
            Some(self.earliest_week(current)),
            current,
            weeks,
            self.target_or_default(),
            &self.tracked,
        )
    }

    /// Where `muscle` stands in `week`, from the sets logged there.
    pub fn standing(&self, week: Week, muscle: Muscle) -> Standing {
        self.standing_for(muscle, self.log.sets(week, muscle))
    }

    /// Where `muscle` would stand with `sets` in a week: an average, a
    /// preview of a log, or the count before a change.
    pub fn standing_for(&self, muscle: Muscle, sets: Sets) -> Standing {
        Standing::new(muscle, sets, self.target_or_default(), &self.tracked)
    }

    /// Totals and on-target counts for `muscles` in `week`.
    pub fn tally(&self, week: Week, muscles: impl IntoIterator<Item = Muscle>) -> Tally {
        let mut tally = Tally::default();
        for muscle in muscles {
            tally.add(self.log.sets(week, muscle), self.standing(week, muscle));
        }
        tally
    }

    /// Exercise sets a day needed for the rest of `week`, counting `today`,
    /// for every tracked muscle to reach the target by Sunday, assuming sets
    /// keep crediting muscles the way the recent exercises do.
    ///
    /// Returns `None` once every tracked muscle is on target or the week is over.
    pub fn pace(&self, week: Week, today: Date) -> Option<Pace> {
        let tally = self.tally(week, Muscle::ALL);
        let goal = self.target_or_default().sets().saturating_mul(
            u32::try_from(tally.tracked).expect("there are only a handful of muscles"),
        );
        Pace::new(tally.to_go, goal, week.days_left(today), self.set_yield())
    }

    /// What one set earns tracked muscles, averaged over the recent exercises.
    pub fn set_yield(&self) -> SetYield {
        SetYield::average(self.recents().map(|exercise| {
            exercise
                .credits(1)
                .into_iter()
                .filter(|credit| self.tracked.is_tracked(credit.muscle))
                .map(|credit| credit.sets)
                .sum()
        }))
    }

    /// Logs `count` sets of the named exercise, returning what each muscle earned.
    ///
    /// Returns `None` if the exercise does not exist.
    pub fn log_sets(&mut self, week: Week, name: &str, count: u32) -> Option<Vec<Credit>> {
        let exercise = self.catalog.get(name)?;
        let credits = exercise.credits(count);
        let canonical = exercise.name().to_owned();
        self.log.log_exercise(week, exercise, count);
        self.remember(canonical);
        Some(credits)
    }

    /// Recently logged exercises that still exist, newest first.
    pub fn recents(&self) -> impl Iterator<Item = &Exercise> {
        self.recents
            .iter()
            .filter_map(|name| self.catalog.get(name))
    }

    pub fn recent_names(&self) -> &[String] {
        &self.recents
    }

    /// Restores the recent list from storage, keeping known names only.
    pub fn set_recents(&mut self, names: Vec<String>) {
        self.recents.clear();
        for name in names.into_iter().rev() {
            if self.catalog.get(&name).is_some() {
                self.remember(name);
            }
        }
    }

    pub fn forget_recent(&mut self, name: &str) {
        self.recents
            .retain(|recent| !recent.eq_ignore_ascii_case(name));
    }

    fn remember(&mut self, name: String) {
        self.forget_recent(&name);
        self.recents.insert(0, name);
        self.recents.truncate(RECENT_LIMIT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Category, Change, Role};

    #[test]
    fn standing_follows_tracking_and_target() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        let week = Week::new(2026, 44).unwrap();
        tracker.target = Some(Target::new(8).unwrap());
        tracker
            .log
            .adjust(week, Muscle::Chest, Change::Add(Sets::whole(8)));
        tracker
            .log
            .adjust(week, Muscle::Abs, Change::Add(Sets::whole(20)));
        tracker.tracked.toggle(Muscle::Abs).unwrap();

        assert_eq!(tracker.standing(week, Muscle::Chest), Standing::OnTarget);
        assert_eq!(
            tracker.standing(week, Muscle::Triceps),
            Standing::Below {
                to_go: Sets::whole(8)
            }
        );
        assert_eq!(tracker.standing(week, Muscle::Abs), Standing::Untracked);
        assert_eq!(
            tracker.standing_for(Muscle::Chest, Sets::whole(9)),
            Standing::Over { by: Sets::ONE }
        );
    }

    #[test]
    fn tally_skips_untracked_muscles_but_counts_their_sets() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        let week = Week::new(2026, 44).unwrap();
        tracker.target = Some(Target::new(8).unwrap());
        tracker
            .log
            .adjust(week, Muscle::Chest, Change::Add(Sets::whole(8)));
        tracker
            .log
            .adjust(week, Muscle::Abs, Change::Add(Sets::whole(20)));
        tracker.tracked.toggle(Muscle::Abs).unwrap();

        let all = tracker.tally(week, Muscle::ALL);
        assert_eq!(all.total, tracker.log.week_total(week));
        assert_eq!((all.on_target, all.tracked), (1, 14));

        let core = tracker.tally(week, Category::Core.muscles());
        assert_eq!(core.total, Sets::whole(20));
        assert_eq!(core.on_target, 0);
    }

    #[test]
    fn choosing_a_target_starts_history_once() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        let week = Week::new(2026, 44).unwrap();
        assert!(tracker.choose_target(Target::new(8).unwrap(), week));
        assert_eq!(tracker.first_week, Some(week));
        assert!(!tracker.choose_target(Target::new(8).unwrap(), week.next()));
        assert!(tracker.choose_target(Target::new(10).unwrap(), week.next()));
        assert_eq!(tracker.first_week, Some(week), "history keeps its start");
    }

    #[test]
    fn earliest_week_is_the_oldest_history_and_never_after_now() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        let week = Week::new(2026, 44).unwrap();
        assert_eq!(tracker.earliest_week(week), week, "no history yet");
        tracker.first_week = Some(week.previous());
        let logged = week.previous().previous();
        tracker
            .log
            .adjust(logged, Muscle::Chest, Change::Add(Sets::ONE));
        assert_eq!(tracker.earliest_week(week), logged);
        assert_eq!(tracker.earliest_week(logged.previous()), logged.previous());
    }

    #[test]
    fn growth_replays_from_the_earliest_week() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        let target = Target::new(8).unwrap();
        let start = Week::new(2026, 30).unwrap();
        tracker.choose_target(target, start);
        let mut week = start;
        for _ in 0..7 {
            tracker
                .log
                .adjust(week, Muscle::Chest, Change::Add(target.sets()));
            week = week.next();
        }
        let last = week.previous();
        assert_eq!(tracker.growth(Muscle::Chest, last, last).level(), 2);
        assert_eq!(tracker.growth(Muscle::Lats, last, last).level(), 1);
    }

    #[test]
    fn week_levels_start_at_the_earliest_week_and_skip_untracked() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        let week = Week::new(2026, 44).unwrap();
        tracker.choose_target(Target::new(8).unwrap(), week.previous());
        tracker.tracked.toggle(Muscle::Abs).unwrap();
        let levels = tracker.week_levels(week, 3);
        let row = |muscle| &levels.iter().find(|(m, _)| *m == muscle).unwrap().1;
        let low = Some(ProgressLevel::Low);
        assert_eq!(row(Muscle::Chest), &[None, low, low]);
        assert_eq!(row(Muscle::Abs), &[None; 3]);
    }

    #[test]
    fn insights_leave_untracked_muscles_out_of_completion() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        let week = Week::new(2026, 44).unwrap();
        tracker.target = Some(Target::new(8).unwrap());
        tracker
            .log
            .adjust(week, Muscle::Abs, Change::Add(Sets::whole(20)));
        let all_tracked = tracker.insights(week, Period::ThisWeek);
        tracker.tracked.toggle(Muscle::Abs).unwrap();
        let untracked = tracker.insights(week, Period::ThisWeek);
        assert_eq!(all_tracked.total, untracked.total);
        assert_ne!(all_tracked.categories, untracked.categories);
    }

    #[test]
    fn logging_updates_recents() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        let week = Week::new(2026, 44).unwrap();
        tracker.log_sets(week, "squat", 2).unwrap();
        tracker.log_sets(week, "bench press", 1).unwrap();
        tracker.log_sets(week, "Squat", 1).unwrap();

        let recents: Vec<&str> = tracker.recents().map(Exercise::name).collect();
        assert_eq!(recents, ["Squat", "Bench Press"]);
        assert_eq!(tracker.log.sets(week, Muscle::Quads), Sets::whole(3));
        assert!(tracker.log_sets(week, "Nope", 1).is_none());
    }

    #[test]
    fn recents_are_capped() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        let week = Week::new(2026, 44).unwrap();
        let names: Vec<String> = tracker
            .catalog
            .iter()
            .map(|e| e.name().to_owned())
            .collect();
        for name in &names {
            tracker.log_sets(week, name, 1);
        }
        assert_eq!(tracker.recents().count(), RECENT_LIMIT);
    }

    #[test]
    fn pace_counts_what_recent_exercises_credit_tracked_muscles() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        let week = Week::new(2026, 44).unwrap();
        let monday = week.monday();
        let before = tracker.pace(week, monday).unwrap().per_day;

        tracker.set_recents(vec!["Bench Press".into()]);
        let bench = tracker.catalog.get("Bench Press").unwrap();
        let tracked_credit: Sets = bench.credits(1).iter().map(|credit| credit.sets).sum();
        assert!(tracked_credit > Sets::ONE, "bench press is a compound lift");
        assert_eq!(
            tracker.set_yield(),
            SetYield::average([tracked_credit]),
            "everything is tracked by default"
        );
        let compound = tracker.pace(week, monday).unwrap().per_day;
        assert!(compound < before, "{compound} should be under {before}");

        for credit in bench.credits(1) {
            if credit.role == Role::Secondary {
                tracker.tracked.toggle(credit.muscle).unwrap();
            }
        }
        let primary_only: Sets = bench
            .credits(1)
            .iter()
            .filter(|credit| credit.role == Role::Primary)
            .map(|credit| credit.sets)
            .sum();
        assert_eq!(
            tracker.set_yield(),
            SetYield::average([primary_only]),
            "untracked muscles add nothing"
        );
    }

    #[test]
    fn stored_recents_skip_unknown_names() {
        let mut tracker = Tracker::new(Catalog::built_in().unwrap());
        tracker.set_recents(vec!["Squat".into(), "Gone".into(), "Deadlift".into()]);
        assert_eq!(tracker.recent_names(), ["Squat", "Deadlift"]);
    }
}
