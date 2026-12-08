//! Every use case has a sequence or an activity diagram that mentions it.

use super::Context;
use crate::core::Finding;
use crate::i18n::Message;
use crate::model::ElementType;

pub const ID: &str = "usecase-without-behavior";

const BEHAVIOR_DIRS: [&str; 2] = ["docs/03-uml/sequences/", "docs/03-uml/activites/"];

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    ctx.model
        .elements_of(ElementType::UseCase)
        .into_iter()
        .filter(|uc| {
            !ctx.model
                .links_to(&uc.id)
                .any(|l| BEHAVIOR_DIRS.iter().any(|d| l.location.file.starts_with(d)))
        })
        .map(|uc| {
            Finding::new(
                ID,
                Message::UseCaseWithoutBehavior {
                    use_case: uc.id.clone(),
                },
            )
            .at(uc.location.clone())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::core::stats::USE_CASES_SHEETS;

    #[test]
    fn sequence_or_activity_pass() {
        let t = TestProject::new(&[
            (USE_CASES_SHEETS, "## UC-001 — a\n## UC-002 — b\n"),
            ("docs/03-uml/sequences/a.puml", "' Réf. : UC-001\n"),
            ("docs/03-uml/activites/b.puml", "title UC-002\n"),
        ]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn other_diagrams_do_not_count() {
        let t = TestProject::new(&[
            (USE_CASES_SHEETS, "## UC-001 — a\n"),
            ("docs/03-uml/classes.puml", "' UC-001\n"),
        ]);
        assert_eq!(
            t.texts(run),
            ["UC-001 n'a ni diagramme de séquence ni diagramme d'activité (03-uml/sequences/ ou 03-uml/activites/)"]
        );
    }
}
