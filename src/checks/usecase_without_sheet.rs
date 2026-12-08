//! Every use case drawn in the use case diagram has a sheet.

use super::Context;
use crate::core::Finding;
use crate::core::stats::USE_CASES_DIAGRAM;
use crate::i18n::Message;

pub const ID: &str = "usecase-without-sheet";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    let mut seen: Vec<&str> = Vec::new();
    ctx.model
        .links
        .iter()
        .filter(|l| l.location.file == USE_CASES_DIAGRAM && l.to.starts_with("UC-"))
        .filter(|l| !ctx.model.is_defined(&l.to))
        .filter(|l| {
            let new = !seen.contains(&l.to.as_str());
            seen.push(&l.to);
            new
        })
        .map(|l| Finding::new(ID, Message::UseCaseWithoutSheet { use_case: l.to.clone() }).at(l.location.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::core::stats::USE_CASES_SHEETS;

    #[test]
    fn documented_use_cases_pass() {
        let t = TestProject::new(&[
            (USE_CASES_DIAGRAM, "usecase \"UC-001\" as U1\n"),
            (USE_CASES_SHEETS, "## UC-001 — x\n"),
        ]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn reports_missing_sheet_once() {
        let t = TestProject::new(&[
            (
                USE_CASES_DIAGRAM,
                "usecase \"UC-001\" as U1\nusecase \"UC-002\" as U2\nnote: UC-002\n",
            ),
            (
                USE_CASES_SHEETS,
                "## UC-001 x\n### UC-002 mauvais niveau ? non, accepté\n## UC-0020\n",
            ),
        ]);
        // A heading of any level defines the use case.
        assert!(t.run(run).is_empty());
        let t = TestProject::new(&[
            (USE_CASES_DIAGRAM, "UC-001 UC-002\nUC-002"),
            (USE_CASES_SHEETS, "## UC-001 x\n"),
        ]);
        assert_eq!(
            t.texts(run),
            ["UC-002 est dans le diagramme mais n'a pas de fiche dans cas-utilisation.md"]
        );
    }
}
