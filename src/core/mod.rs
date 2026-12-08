//! Project loading and shared building blocks used by the commands and checks.

pub mod date;
pub mod finding;
pub mod fs;
pub mod ids;
pub mod project;
pub mod stats;

pub use finding::{Finding, Severity};
pub use project::{DocFile, Project};
pub use stats::Stats;
