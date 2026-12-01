use std::{cmp::Ordering, fmt};

use super::{Muscle, Sets, Target, TrackedMuscles};

/// Where a muscle stands against the weekly target.
///
/// Built by [`Tracker::standing`](super::Tracker::standing) and
/// [`Tracker::standing_for`](super::Tracker::standing_for), which decide
/// whether the muscle is tracked. Displays as the status column: "3 to go",
/// "✓ on target", "✓ +2.5" or "untracked".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Standing {
    /// Logged, but not counted toward the target.
    Untracked,
    Below {
        to_go: Sets,
    },
    OnTarget,
    Over {
        by: Sets,
    },
}

impl Standing {
    /// Where `muscle` stands with `sets`: untracked, or measured against
    /// `target`. The one place that combines tracking with the target.
    pub(super) fn new(
        muscle: Muscle,
        sets: Sets,
        target: Target,
        tracked: &TrackedMuscles,
    ) -> Self {
        if tracked.is_tracked(muscle) {
            Self::tracked(sets, target)
        } else {
            Self::Untracked
        }
    }

    /// How a tracked muscle with `sets` compares with `target`.
    fn tracked(sets: Sets, target: Target) -> Self {
        let goal = target.sets();
        match sets.cmp(&goal) {
            Ordering::Less => Self::Below {
                to_go: goal.saturating_sub(sets),
            },
            Ordering::Equal => Self::OnTarget,
            Ordering::Greater => Self::Over {
                by: sets.saturating_sub(goal),
            },
        }
    }

    /// Tracked and at or over the target.
    pub const fn is_met(self) -> bool {
        matches!(self, Self::OnTarget | Self::Over { .. })
    }

    pub const fn is_tracked(self) -> bool {
        !matches!(self, Self::Untracked)
    }
}

/// Honours width and alignment flags.
impl fmt::Display for Standing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Untracked => "untracked".to_owned(),
            Self::Below { to_go } => format!("{to_go} to go"),
            Self::OnTarget => "✓ on target".to_owned(),
            Self::Over { by } => format!("✓ +{by}"),
        };
        f.pad(&text)
    }
}

/// How a group of muscles did in one week, for headers and summaries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Sets logged by every muscle in the group, tracked or not.
    pub total: Sets,
    /// Tracked muscles at or over the target.
    pub on_target: usize,
    /// Muscles in the group that count toward the target.
    pub tracked: usize,
    /// Sets the tracked muscles below the target still need between them.
    pub to_go: Sets,
}

impl Tally {
    /// Adds one muscle's week to the tally.
    pub(super) fn add(&mut self, sets: Sets, standing: Standing) {
        self.total = self.total + sets;
        if standing.is_tracked() {
            self.tracked += 1;
        }
        if standing.is_met() {
            self.on_target += 1;
        }
        if let Standing::Below { to_go } = standing {
            self.to_go = self.to_go + to_go;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standing_against_a_target_of_eight() {
        let target = Target::new(8).unwrap();
        let cases = [
            (
                0,
                Standing::Below {
                    to_go: Sets::whole(8),
                },
                "8 to go",
            ),
            (
                9,
                Standing::Below {
                    to_go: Sets::from_halves(7),
                },
                "3.5 to go",
            ),
            (16, Standing::OnTarget, "✓ on target"),
            (17, Standing::Over { by: Sets::HALF }, "✓ +0.5"),
            (22, Standing::Over { by: Sets::whole(3) }, "✓ +3"),
        ];
        for (halves, want, text) in cases {
            let got = Standing::tracked(Sets::from_halves(halves), target);
            assert_eq!(got, want, "{halves} half-sets");
            assert_eq!(got.to_string(), text, "{halves} half-sets");
            assert_eq!(got.is_met(), halves >= 16, "{halves} half-sets");
            assert!(got.is_tracked());
        }
    }

    #[test]
    fn untracked_is_never_met() {
        assert!(!Standing::Untracked.is_met());
        assert!(!Standing::Untracked.is_tracked());
        assert_eq!(Standing::Untracked.to_string(), "untracked");
    }

    #[test]
    fn tally_counts_tracked_and_met_muscles() {
        let mut tally = Tally::default();
        tally.add(Sets::whole(8), Standing::OnTarget);
        tally.add(
            Sets::whole(2),
            Standing::Below {
                to_go: Sets::whole(6),
            },
        );
        tally.add(Sets::whole(9), Standing::Untracked);
        assert_eq!(
            tally,
            Tally {
                total: Sets::whole(19),
                on_target: 1,
                tracked: 2,
                to_go: Sets::whole(6),
            }
        );
    }
}
