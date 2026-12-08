//! Counters shown at the top of the `check` report, and paths of the
//! main design files.

use crate::model::{ElementType, Model};

pub const RULES_FILE: &str = "docs/02-regles-metier/regles.md";
pub const USE_CASES_DIAGRAM: &str = "docs/03-uml/cas-utilisation.puml";
pub const USE_CASES_SHEETS: &str = "docs/03-uml/cas-utilisation.md";
pub const EVENTS_FILE: &str = "docs/01-domaine/evenements.md";
pub const JOURNEYS_FILE: &str = "docs/07-ux-ui/parcours.md";
pub const MATRIX_FILE: &str = "docs/99-tracabilite/matrice.md";
pub const ASYNCAPI_FILE: &str = "docs/06-api/asyncapi.yaml";
pub const CONFIG_FILE: &str = "cyanoplan.json";

/// Number of elements of each kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub rules: usize,
    pub use_cases: usize,
    pub events: usize,
    pub screens: usize,
}

impl Stats {
    pub fn compute(model: &Model) -> Self {
        Self {
            rules: model.elements_of(ElementType::Rule).len(),
            use_cases: model.elements_of(ElementType::UseCase).len(),
            events: model.elements_of(ElementType::Event).len(),
            screens: model.elements_of(ElementType::Screen).len(),
        }
    }
}
