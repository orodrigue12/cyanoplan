//! Every business rule and every use case appears in the traceability
//! matrix (check of v0.1.0, kept).

use super::Context;
use crate::core::Finding;
use crate::core::stats::MATRIX_FILE;
use crate::i18n::Message;
use crate::model::ElementType;

pub const ID: &str = "not-in-matrix";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    let matrix = ctx.project.read(MATRIX_FILE);
    [ElementType::Rule, ElementType::UseCase]
        .into_iter()
        .flat_map(|kind| ctx.model.elements_of(kind))
        .filter(|e| !matrix.contains(&e.id))
        .map(|e| Finding::new(ID, Message::NotInMatrix { id: e.id.clone() }).at(e.location.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;

    #[test]
    fn reports_rules_and_use_cases_missing_from_matrix() {
        let t = TestProject::new(&[
            (
                "docs/02-regles-metier/regles.md",
                "| ID | É |\n|---|---|\n| RG-001 | a |\n| RG-002 | b |\n",
            ),
            ("docs/03-uml/cas-utilisation.md", "## UC-001 — a\n## UC-002 — b\n"),
            (MATRIX_FILE, "| x | UC-001 | RG-001 |\n"),
        ]);
        assert_eq!(
            t.texts(run),
            [
                "RG-002 n'apparaît pas dans la matrice de traçabilité",
                "UC-002 n'apparaît pas dans la matrice de traçabilité",
            ]
        );
    }
}
