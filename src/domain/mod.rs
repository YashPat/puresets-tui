//! The tracker's rules, independent of the terminal: muscles, exercises,
//! weekly set totals and the summaries built from them.

mod catalog;
pub mod fuzzy;
#[expect(dead_code, reason = "the growth screens that consume it come next")]
mod growth;
mod insights;
mod log;
mod muscle;
mod sets;
mod standing;
mod theme_choice;
mod tracked;
mod tracker;
mod week;

pub use catalog::{Catalog, Credit, Exercise, ExerciseDraft, Origin, Role};
#[expect(
    unused_imports,
    reason = "re-exported for the growth screens that come next"
)]
pub use growth::{Growth, GrowthWeek, WEEKS_PER_LEVEL, WeekKind};
pub use insights::{
    CategorySummary, Direction, DosePoint, Goal, Insights, Period, ProgressLevel, Target,
    dose_response, muscle_week_levels,
};
pub use log::{Change, TrainingLog, WeekSets};
pub use muscle::{Category, Muscle};
pub use sets::Sets;
pub use standing::{Standing, Tally};
pub use theme_choice::ThemeChoice;
pub use tracked::{LastTracked, TrackedMuscles};
pub use tracker::Tracker;
pub use week::Week;
