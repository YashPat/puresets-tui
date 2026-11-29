//! Short transitions. Each is a start instant and a length, and drawing asks
//! how far along it is at the app's clock, so the frame rate never changes
//! what a frame shows and tests can pin the time.

use std::time::{Duration, Instant};

use crate::domain::{Muscle, Sets, Week};

/// How long a Home bar takes to reach a new set count.
pub const BAR_DURATION: Duration = Duration::from_millis(220);
/// How long a row flashes when its muscle reaches the weekly target.
pub const PULSE_DURATION: Duration = Duration::from_millis(350);
/// How long each bar takes in a cascade, on launch or a change of week.
pub const CASCADE_DURATION: Duration = Duration::from_millis(420);
/// How much later each row of a cascade starts than the one above it.
pub const CASCADE_STAGGER: Duration = Duration::from_millis(28);
/// How long the header logo takes to build on launch.
pub const INTRO_DURATION: Duration = Duration::from_millis(700);

/// Whether transitions play. With motion off every change shows at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Motion {
    #[default]
    On,
    Off,
}

/// Progress through a transition is measured in thousandths.
const WHOLE: u32 = 1000;

/// One transition's timing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tween {
    start: Instant,
    duration: Duration,
}

impl Tween {
    pub const fn new(start: Instant, duration: Duration) -> Self {
        Self { start, duration }
    }

    pub fn is_running(self, now: Instant) -> bool {
        now < self.start + self.duration
    }

    /// Linear progress in thousandths, 0 before the start and 1000 after the end.
    pub fn linear(self, now: Instant) -> u32 {
        let elapsed = now.saturating_duration_since(self.start).as_millis();
        let total = self.duration.as_millis().max(1);
        u32::try_from(elapsed.min(total) * u128::from(WHOLE) / total).unwrap_or(WHOLE)
    }

    /// Eased progress in thousandths: quick to start, gentle to stop (cubic ease-out).
    pub fn eased(self, now: Instant) -> u32 {
        let rest = u64::from(WHOLE - self.linear(now));
        let rest_cubed = rest * rest * rest / u64::from(WHOLE * WHOLE);
        WHOLE - u32::try_from(rest_cubed).unwrap_or(WHOLE)
    }
}

/// How much of a set bar is drawn, in sixteenths of a set: fine enough for
/// eighth-block glyphs whether the bar uses one or two cells per set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Fill(u32);

impl Fill {
    pub const PER_SET: u32 = 16;

    pub const fn from_sixteenths(sixteenths: u32) -> Self {
        Self(sixteenths)
    }

    pub const fn sixteenths(self) -> u32 {
        self.0
    }

    /// The point `progress` thousandths of the way from `self` to `to`.
    fn toward(self, to: Self, progress: u32) -> Self {
        let (from, to) = (u64::from(self.0), u64::from(to.0));
        let progress = u64::from(progress.min(WHOLE));
        let between = if to >= from {
            from + (to - from) * progress / u64::from(WHOLE)
        } else {
            from - (from - to) * progress / u64::from(WHOLE)
        };
        Self::from_sixteenths(u32::try_from(between).unwrap_or(u32::MAX))
    }
}

impl From<Sets> for Fill {
    fn from(sets: Sets) -> Self {
        Self(sets.halves().saturating_mul(Self::PER_SET / 2))
    }
}

impl Fill {
    /// `progress` thousandths of the way from empty to `self`.
    pub fn scaled(self, progress: u32) -> Self {
        Self::default().toward(self, progress)
    }
}

/// Scales `value` by `progress` thousandths.
pub fn scale(value: u64, progress: u32) -> u64 {
    value * u64::from(progress.min(WHOLE)) / u64::from(WHOLE)
}

/// A screen's graphics growing in from empty, the item at `index` starting
/// [`CASCADE_STAGGER`] after the one before it, like a Home cascade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reveal {
    start: Instant,
}

impl Reveal {
    /// Items past this index start with the last one.
    const LAST: u32 = 14;

    pub const fn new(start: Instant) -> Self {
        Self { start }
    }

    /// Eased progress of item `index` at `now`, in thousandths.
    pub fn at(self, index: usize, now: Instant) -> u32 {
        let index = u32::try_from(index).unwrap_or(Self::LAST).min(Self::LAST);
        Tween::new(self.start + CASCADE_STAGGER * index, CASCADE_DURATION).eased(now)
    }

    pub fn is_running(self, now: Instant) -> bool {
        now < self.start + CASCADE_STAGGER * Self::LAST + CASCADE_DURATION
    }
}

/// A bar growing or shrinking from `from` to the muscle's current sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BarMove {
    from: Fill,
    tween: Tween,
}

impl BarMove {
    /// Where the bar is drawn at `now` on its way to `to`.
    fn at(self, to: Fill, now: Instant) -> Fill {
        self.from.toward(to, self.tween.eased(now))
    }
}

/// The Home bars still moving to a new count and the rows flashing for
/// reaching the target, each keyed by the week and muscle it shows.
///
/// Callers say what changed with [`Transitions::start`] and ask how to draw
/// a row with [`Transitions::fill`] and [`Transitions::is_pulsing`]; the
/// timing, easing and restarts stay in here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Transitions {
    bars: Vec<(Week, Muscle, BarMove)>,
    pulses: Vec<(Week, Muscle, Tween)>,
}

impl Transitions {
    /// Moves the bar for `muscle` in `week` from `from` sets to whatever it
    /// now shows, and flashes the row if the change reached the target. A bar
    /// already moving starts again from where it is drawn, so it never jumps.
    pub fn start(
        &mut self,
        now: Instant,
        week: Week,
        muscle: Muscle,
        from: Sets,
        reached: Reached,
    ) {
        let mut from = Fill::from(from);
        if let Some(index) = self
            .bars
            .iter()
            .position(|&(w, m, _)| (w, m) == (week, muscle))
        {
            let (.., bar) = self.bars.swap_remove(index);
            from = bar.at(from, now);
        }
        let tween = Tween::new(now, BAR_DURATION);
        self.bars.push((week, muscle, BarMove { from, tween }));
        if reached == Reached::Target {
            self.pulses.retain(|&(w, m, _)| (w, m) != (week, muscle));
            self.pulses
                .push((week, muscle, Tween::new(now, PULSE_DURATION)));
        }
    }

    /// Sweeps every bar in `week` whose sets differ from `from`, top row
    /// first, each starting a little after the one above it. Bars already
    /// moving in `week` start from where they are drawn.
    pub fn cascade(
        &mut self,
        now: Instant,
        week: Week,
        from: impl Fn(Muscle) -> Sets,
        to: impl Fn(Muscle) -> Sets,
    ) {
        let mut delay = Duration::ZERO;
        for muscle in Muscle::ALL {
            let (old, new) = (from(muscle), to(muscle));
            let mut start = Fill::from(old);
            if let Some(index) = self
                .bars
                .iter()
                .position(|&(w, m, _)| (w, m) == (week, muscle))
            {
                let (.., bar) = self.bars.swap_remove(index);
                start = bar.at(Fill::from(new), now);
            }
            if start != Fill::from(new) {
                let tween = Tween::new(now + delay, CASCADE_DURATION);
                self.bars
                    .push((week, muscle, BarMove { from: start, tween }));
            }
            delay += CASCADE_STAGGER;
        }
    }

    /// How full the bar for `muscle` in `week` is drawn at `now`, given the
    /// sets it shows once it settles.
    pub fn fill(&self, week: Week, muscle: Muscle, current: Sets, now: Instant) -> Fill {
        let current = Fill::from(current);
        self.bars
            .iter()
            .find(|&&(w, m, _)| (w, m) == (week, muscle))
            .map_or(current, |(.., bar)| bar.at(current, now))
    }

    /// Whether the row for `muscle` in `week` is flashing at `now`.
    pub fn is_pulsing(&self, week: Week, muscle: Muscle, now: Instant) -> bool {
        self.pulses
            .iter()
            .any(|&(w, m, pulse)| (w, m) == (week, muscle) && pulse.is_running(now))
    }

    /// Whether anything is still moving at `now`.
    pub fn is_running(&self, now: Instant) -> bool {
        self.bars.iter().any(|(.., bar)| bar.tween.is_running(now))
            || self.pulses.iter().any(|(.., pulse)| pulse.is_running(now))
    }

    /// Forgets the transitions that ended by `now`.
    pub fn settle(&mut self, now: Instant) {
        self.bars.retain(|(.., bar)| bar.tween.is_running(now));
        self.pulses.retain(|(.., pulse)| pulse.is_running(now));
    }
}

/// Whether a change brought a muscle up to its weekly target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reached {
    Target,
    Not,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eased_progress_runs_from_zero_to_whole() {
        let start = Instant::now();
        let tween = Tween::new(start, Duration::from_millis(200));
        assert_eq!(tween.eased(start), 0);
        assert_eq!(tween.eased(start + Duration::from_millis(200)), WHOLE);
        assert_eq!(tween.eased(start + Duration::from_secs(9)), WHOLE);
        let half = tween.eased(start + Duration::from_millis(100));
        assert!(half > 500, "ease-out is past halfway at half time: {half}");
        assert!(tween.is_running(start + Duration::from_millis(199)));
        assert!(!tween.is_running(start + Duration::from_millis(200)));
    }

    #[test]
    fn fill_moves_both_ways() {
        let low = Fill::from(Sets::whole(2));
        let high = Fill::from(Sets::whole(4));
        assert_eq!(low.sixteenths(), 32);
        assert_eq!(low.toward(high, 500).sixteenths(), 48);
        assert_eq!(high.toward(low, 500).sixteenths(), 48);
        assert_eq!(high.toward(low, WHOLE), low);
    }

    fn week() -> Week {
        Week::new(2026, 44).expect("week 44 of 2026 exists")
    }

    #[test]
    fn a_bar_eases_from_the_old_count_and_settles() {
        let start = Instant::now();
        let mut moves = Transitions::default();
        moves.start(start, week(), Muscle::Chest, Sets::whole(2), Reached::Not);

        let new = Sets::whole(4);
        assert_eq!(
            moves.fill(week(), Muscle::Chest, new, start),
            Fill::from(Sets::whole(2))
        );
        let mid = moves.fill(week(), Muscle::Chest, new, start + BAR_DURATION / 2);
        assert!(
            Fill::from(Sets::whole(2)) < mid && mid < Fill::from(new),
            "{mid:?}"
        );
        assert_eq!(
            moves.fill(week(), Muscle::Lats, new, start),
            Fill::from(new)
        );
        assert_eq!(
            moves.fill(week().next(), Muscle::Chest, new, start),
            Fill::from(new)
        );

        let end = start + BAR_DURATION;
        assert_eq!(moves.fill(week(), Muscle::Chest, new, end), Fill::from(new));
        assert!(!moves.is_running(end));
        moves.settle(end);
        assert_eq!(moves, Transitions::default());
    }

    #[test]
    fn a_restarted_bar_continues_from_where_it_is_drawn() {
        let start = Instant::now();
        let mut moves = Transitions::default();
        moves.start(start, week(), Muscle::Chest, Sets::ZERO, Reached::Not);
        let later = start + BAR_DURATION / 2;
        let drawn = moves.fill(week(), Muscle::Chest, Sets::whole(4), later);

        moves.start(later, week(), Muscle::Chest, Sets::whole(4), Reached::Not);
        assert_eq!(
            moves.fill(week(), Muscle::Chest, Sets::whole(6), later),
            drawn
        );
    }

    #[test]
    fn a_cascade_staggers_the_rows_and_skips_unchanged_bars() {
        let start = Instant::now();
        let mut moves = Transitions::default();
        let to = |muscle| {
            if muscle == Muscle::Abs {
                Sets::ZERO
            } else {
                Sets::whole(4)
            }
        };
        moves.cascade(start, week(), |_| Sets::ZERO, to);

        let at = |muscle, now| moves.fill(week(), muscle, to(muscle), now);
        let soon = start + CASCADE_STAGGER;
        assert!(
            at(Muscle::ALL[0], soon) > Fill::default(),
            "the top row moves first"
        );
        assert_eq!(
            at(Muscle::ALL[5], soon),
            Fill::default(),
            "lower rows wait their turn"
        );
        assert!(
            !moves.bars.iter().any(|&(_, m, _)| m == Muscle::Abs),
            "nothing to sweep"
        );

        // Abs is last and unchanged, so the row above it finishes last.
        let last_start = start + CASCADE_STAGGER * 13;
        let end = last_start + CASCADE_DURATION;
        assert!(moves.is_running(last_start + CASCADE_DURATION / 2));
        assert!(!moves.is_running(end));
        assert_eq!(at(Muscle::ALL[13], end), Fill::from(Sets::whole(4)));
    }

    #[test]
    fn a_reveal_staggers_items_and_ends() {
        let start = Instant::now();
        let reveal = Reveal::new(start);
        assert_eq!(reveal.at(0, start), 0);
        let soon = start + CASCADE_STAGGER;
        assert!(reveal.at(0, soon) > 0, "the first item moves first");
        assert_eq!(reveal.at(3, soon), 0, "later items wait their turn");
        let end = start + CASCADE_STAGGER * Reveal::LAST + CASCADE_DURATION;
        assert!(reveal.is_running(start + CASCADE_DURATION));
        assert!(!reveal.is_running(end));
        assert_eq!(reveal.at(99, end), WHOLE, "far items finish with the last");
        assert_eq!(
            Fill::from(Sets::whole(4)).scaled(500),
            Fill::from(Sets::whole(2))
        );
        assert_eq!(scale(10, 500), 5);
    }

    #[test]
    fn only_reaching_the_target_flashes_the_row() {
        let start = Instant::now();
        let mut moves = Transitions::default();
        moves.start(start, week(), Muscle::Chest, Sets::ZERO, Reached::Not);
        moves.start(start, week(), Muscle::Lats, Sets::ZERO, Reached::Target);

        assert!(!moves.is_pulsing(week(), Muscle::Chest, start));
        assert!(moves.is_pulsing(week(), Muscle::Lats, start));
        assert!(!moves.is_pulsing(week().next(), Muscle::Lats, start));
        assert!(!moves.is_pulsing(week(), Muscle::Lats, start + PULSE_DURATION));
        assert!(moves.is_running(start + BAR_DURATION));
        assert!(!moves.is_running(start + PULSE_DURATION));
    }
}
