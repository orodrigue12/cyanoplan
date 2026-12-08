//! Counters shown at the top of the `check` report, and the paths of the
//! files that define each kind of element.

use super::ids::{all_ids, table_ids};
use super::project::Project;

pub const RULES_FILE: &str = "docs/02-regles-metier/regles.md";
pub const USE_CASES_DIAGRAM: &str = "docs/03-uml/cas-utilisation.puml";
pub const USE_CASES_SHEETS: &str = "docs/03-uml/cas-utilisation.md";
pub const EVENTS_FILE: &str = "docs/01-domaine/evenements.md";
pub const JOURNEYS_FILE: &str = "docs/07-ux-ui/parcours.md";
pub const MATRIX_FILE: &str = "docs/99-tracabilite/matrice.md";
pub const ASYNCAPI_FILE: &str = "docs/06-api/asyncapi.yaml";
pub const CONFIG_FILE: &str = "cyanoplan.json";

/// Business rules defined in the rules catalogue.
pub fn rule_ids(p: &Project) -> Vec<String> {
    table_ids(&p.read(RULES_FILE), "RG")
}

/// Use cases drawn in the use case diagram.
pub fn use_case_ids(p: &Project) -> Vec<String> {
    all_ids(&p.read(USE_CASES_DIAGRAM), "UC")
}

/// Domain events defined in the event storming table.
pub fn event_ids(p: &Project) -> Vec<String> {
    table_ids(&p.read(EVENTS_FILE), "EVT")
}

/// Screens defined in the screen inventory.
pub fn screen_ids(p: &Project) -> Vec<String> {
    table_ids(&p.read(JOURNEYS_FILE), "ECR")
}

/// Number of elements of each kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub rules: usize,
    pub use_cases: usize,
    pub events: usize,
    pub screens: usize,
}

impl Stats {
    pub fn compute(p: &Project) -> Self {
        Self {
            rules: rule_ids(p).len(),
            use_cases: use_case_ids(p).len(),
            events: event_ids(p).len(),
            screens: screen_ids(p).len(),
        }
    }
}
