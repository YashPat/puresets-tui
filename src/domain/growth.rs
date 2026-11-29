//! Per-muscle growth levels, replayed from the weekly set history.

use super::{Muscle, Sets, Target, TrainingLog, Week};

/// Hypertrophy weeks needed to gain one level.
pub const WEEKS_PER_LEVEL: u32 = 7;

/// The highest level a muscle can reach.
const MAX_LEVEL: u32 = 99;

/// How a week counted toward growth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekKind {
    /// Target met.
    Hypertrophy,
    /// First missed week of a run: progress stalls.
    Deload,
    /// A further consecutive missed week: costs one hypertrophy week.
    Missed,
    /// The current week, not yet at target.
    InProgress,
}

/// One replayed week and the growth state after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrowthWeek {
    pub week: Week,
    pub sets: Sets,
    pub kind: WeekKind,
    /// Level after this week.
    pub level: u32,
    /// Hypertrophy weeks toward the next level after this week.
    pub progress: u32,
    /// This week raised the level.
    pub leveled_up: bool,
    /// A `Missed` week that actually removed progress.
    pub lost: bool,
}

/// A muscle's growth history, oldest week first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Growth {
    weeks: Vec<GrowthWeek>,
}

impl Growth {
    /// Replays `start..=through`. `current` is today's week: if it is reached
    /// and its sets are below target, that week is `InProgress`. If
    /// `through < start`, the result has no weeks.
    pub fn compute(
        log: &TrainingLog,
        muscle: Muscle,
        target: Target,
        start: Week,
        through: Week,
        current: Week,
    ) -> Self {
        let mut weeks = Vec::new();
        let (mut level, mut progress, mut misses_in_row) = (1, 0, 0_u32);
        let mut week = start;
        while week <= through {
            let sets = log.sets(week, muscle);
            let mut leveled_up = false;
            let mut lost = false;
            let kind = if sets >= target.sets() {
                misses_in_row = 0;
                if level < MAX_LEVEL {
                    progress += 1;
                    if progress == WEEKS_PER_LEVEL {
                        level += 1;
                        progress = 0;
                        leveled_up = true;
                    }
                }
                WeekKind::Hypertrophy
            } else if week == current {
                WeekKind::InProgress
            } else {
                misses_in_row += 1;
                if misses_in_row == 1 {
                    WeekKind::Deload
                } else {
                    lost = progress > 0;
                    progress = progress.saturating_sub(1);
                    WeekKind::Missed
                }
            };
            weeks.push(GrowthWeek {
                week,
                sets,
                kind,
                level,
                progress,
                leveled_up,
                lost,
            });
            week = week.next();
        }
        Self { weeks }
    }

    /// The level after the last replayed week; 1 when there are none.
    pub fn level(&self) -> u32 {
        self.weeks.last().map_or(1, |week| week.level)
    }

    /// Hypertrophy weeks toward the next level; 0 when there are no weeks.
    pub fn progress(&self) -> u32 {
        self.weeks.last().map_or(0, |week| week.progress)
    }

    /// Up to `count` weeks, newest first.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the weekly rows that consume it come next")
    )]
    pub fn recent(&self, count: usize) -> impl Iterator<Item = &GrowthWeek> {
        self.weeks.iter().rev().take(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Change;

    const MUSCLE: Muscle = Muscle::Chest;

    fn target() -> Target {
        Target::new(10).unwrap()
    }

    fn first() -> Week {
        Week::new(2026, 1).unwrap()
    }

    fn far_future() -> Week {
        Week::new(2030, 1).unwrap()
    }

    fn weeks_from_start(count: usize) -> Vec<Week> {
        std::iter::successors(Some(first()), |week| Some(week.next()))
            .take(count)
            .collect()
    }

    /// Which week counts as the current one.
    #[derive(Clone, Copy)]
    enum Today {
        LastWeek,
        Later,
    }

    /// `H` hits the target, `m` misses it; no week is in progress.
    fn run(pattern: &str) -> Growth {
        build(pattern, Today::Later)
    }

    /// Like `run`, but the final week is the current one.
    fn run_current(pattern: &str) -> Growth {
        build(pattern, Today::LastWeek)
    }

    fn build(pattern: &str, today: Today) -> Growth {
        let weeks = weeks_from_start(pattern.chars().count());
        let mut log = TrainingLog::new();
        for (week, symbol) in weeks.iter().zip(pattern.chars()) {
            if symbol == 'H' {
                log.adjust(*week, MUSCLE, Change::Add(target().sets()));
            }
        }
        let through = *weeks.last().unwrap();
        let current = match today {
            Today::LastWeek => through,
            Today::Later => far_future(),
        };
        Growth::compute(&log, MUSCLE, target(), first(), through, current)
    }

    fn kinds(growth: &Growth) -> Vec<WeekKind> {
        growth.weeks.iter().map(|week| week.kind).collect()
    }

    #[test]
    fn empty_log_never_loses_anything() {
        let growth = run("mmmmm");
        assert_eq!(growth.level(), 1);
        assert_eq!(growth.progress(), 0);
        assert_eq!(
            kinds(&growth),
            [
                WeekKind::Deload,
                WeekKind::Missed,
                WeekKind::Missed,
                WeekKind::Missed,
                WeekKind::Missed
            ]
        );
        assert!(growth.weeks.iter().all(|week| !week.lost));
    }

    #[test]
    fn seven_hypertrophy_weeks_level_up() {
        let growth = run("HHHHHHH");
        assert_eq!((growth.level(), growth.progress()), (2, 0));
        assert!(growth.weeks[6].leveled_up);
        assert!(growth.weeks[..6].iter().all(|week| !week.leveled_up));
    }

    #[test]
    fn a_single_miss_is_a_free_deload() {
        let growth = run("HHHHmHHH");
        assert_eq!((growth.level(), growth.progress()), (2, 0));
        assert_eq!(growth.weeks[4].kind, WeekKind::Deload);
    }

    #[test]
    fn a_second_consecutive_miss_costs_progress() {
        let growth = run("HHHmm");
        assert_eq!(growth.progress(), 2);
        assert_eq!(
            kinds(&growth),
            [
                WeekKind::Hypertrophy,
                WeekKind::Hypertrophy,
                WeekKind::Hypertrophy,
                WeekKind::Deload,
                WeekKind::Missed
            ]
        );
        assert!(growth.weeks[4].lost);
    }

    #[test]
    fn misses_at_zero_progress_lose_nothing() {
        let growth = run("Hmmmm");
        assert_eq!((growth.level(), growth.progress()), (1, 0));
        assert_eq!(growth.weeks[1].kind, WeekKind::Deload);
        // The first Missed week removes the H's progress; the next has none left.
        assert!(growth.weeks[2].lost);
        assert_eq!(growth.weeks[3].kind, WeekKind::Missed);
        assert!(!growth.weeks[3].lost);
    }

    #[test]
    fn separate_deloads_are_both_free() {
        assert_eq!(run("HHmHm").progress(), 3);
    }

    #[test]
    fn current_week_below_target_is_in_progress() {
        let growth = run_current("HHm");
        assert_eq!(growth.weeks[2].kind, WeekKind::InProgress);
        assert_eq!((growth.level(), growth.progress()), (1, 2));
    }

    #[test]
    fn in_progress_week_does_not_extend_a_miss_run() {
        let growth = run_current("HHmm");
        assert_eq!(growth.weeks[2].kind, WeekKind::Deload);
        assert_eq!(growth.weeks[3].kind, WeekKind::InProgress);
        assert_eq!(growth.progress(), 2);
    }

    #[test]
    fn current_week_at_target_is_hypertrophy() {
        let growth = run_current("HHH");
        assert_eq!(growth.weeks[2].kind, WeekKind::Hypertrophy);
        assert_eq!(growth.progress(), 3);
    }

    #[test]
    fn through_before_start_has_no_weeks() {
        let log = TrainingLog::new();
        let growth = Growth::compute(
            &log,
            MUSCLE,
            target(),
            first().next(),
            first(),
            far_future(),
        );
        assert!(growth.weeks.is_empty());
        assert_eq!((growth.level(), growth.progress()), (1, 0));
    }

    #[test]
    fn recent_is_newest_first_and_bounded() {
        let growth = run("HHHHH");
        let recent: Vec<Week> = growth.recent(3).map(|week| week.week).collect();
        assert_eq!(
            recent,
            weeks_from_start(5)[2..]
                .iter()
                .rev()
                .copied()
                .collect::<Vec<_>>()
        );
        assert_eq!(growth.recent(10).count(), 5);
    }

    #[test]
    fn fourteen_weeks_reach_level_three() {
        assert_eq!(run(&"H".repeat(14)).level(), 3);
    }

    #[test]
    fn level_is_capped() {
        let weeks = 98 * 7 + 20;
        assert_eq!(run(&"H".repeat(weeks)).level(), MAX_LEVEL);
    }

    #[test]
    fn target_is_inclusive_and_half_sets_fall_short() {
        let week = first();
        let mut log = TrainingLog::new();
        log.adjust(week, MUSCLE, Change::Add(Sets::from_halves(19)));
        let short = Growth::compute(&log, MUSCLE, target(), week, week, far_future());
        assert_eq!(short.weeks[0].kind, WeekKind::Deload);
        log.adjust(week, MUSCLE, Change::Add(Sets::HALF));
        let exact = Growth::compute(&log, MUSCLE, target(), week, week, far_future());
        assert_eq!(exact.weeks[0].kind, WeekKind::Hypertrophy);
    }
}
