//! The tracker's rules, independent of the terminal: muscles, exercises,
//! weekly set totals and the summaries built from them.

mod catalog;
pub mod fuzzy;
mod growth;
mod insights;
mod log;
mod muscle;
mod pace;
mod sets;
mod standing;
mod theme_choice;
mod tracked;
mod tracker;
mod week;

pub use catalog::{Catalog, Credit, Exercise, ExerciseDraft, Origin, Role};
pub use growth::{Growth, WEEKS_PER_LEVEL};
pub use growth::{GrowthWeek, WeekKind};
pub use insights::{
    CategorySummary, Direction, DosePoint, Goal, Insights, Period, ProgressLevel, Target,
    dose_response,
};
pub use log::{Change, TrainingLog, WeekSets};
pub use muscle::{Category, Muscle};
pub use pace::{Pace, SetYield};
pub use sets::Sets;
pub use standing::{Standing, Tally};
pub use theme_choice::ThemeChoice;
pub use tracked::{LastTracked, TrackedMuscles};
pub use tracker::Tracker;
pub use week::Week;
