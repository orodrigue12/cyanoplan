//! Every use case is related to at least one screen (ECR), unless its sheet
//! says it has none: `| Écrans | — (traitement automatique) |`. Projects
//! without a `07-ux-ui` layer (an API, for example) have no screens.

use super::Context;
use crate::core::Finding;
use crate::i18n::Message;
use crate::model::ElementType;

pub const ID: &str = "usecase-without-screen";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    if !ctx.config.has_layer("07-ux-ui") {
        return Vec::new();
    }
    ctx.model
        .elements_of(ElementType::UseCase)
        .into_iter()
        .filter(|uc| ctx.model.related(&uc.id, ElementType::Screen).is_empty())
        .filter(|uc| {
            !ctx.model.sheet(&uc.id).any(|f| {
                let v = f.value.trim().to_lowercase();
                f.name.to_lowercase().starts_with("écran")
                    && (v.starts_with('—') || v.starts_with('-') || v.starts_with("aucun"))
            })
        })
        .map(|uc| {
            Finding::new(
                ID,
                Message::UseCaseWithoutScreen {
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
    use crate::core::stats::{JOURNEYS_FILE, USE_CASES_SHEETS};

    const SHEETS: &str = "## UC-001 — a\n| Champ | Contenu |\n|---|---|\n| Écrans | ECR-001 |\n\n## UC-002 — b\n| Champ | Contenu |\n|---|---|\n| Écrans | — (traitement automatique) |\n\n## UC-003 — c\n\n## UC-004 — d\n";

    #[test]
    fn screens_from_sheet_inventory_or_explicit_none() {
        let t = TestProject::new(&[
            (USE_CASES_SHEETS, SHEETS),
            (
                JOURNEYS_FILE,
                "| ID | Écran | UC |\n|---|---|---|\n| ECR-001 | x | UC-001 |\n| ECR-002 | y | UC-003 |\n",
            ),
        ]);
        assert_eq!(
            t.texts(run),
            ["UC-004 n'est relié à aucun écran ECR (si c'est voulu, écris « — » dans le champ Écrans de sa fiche)"]
        );
    }
}
