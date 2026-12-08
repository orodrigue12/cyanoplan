//! Every use case of the diagram has a sheet and appears in the matrix.

use regex::Regex;

use crate::core::stats::{MATRIX_FILE, USE_CASES_SHEETS, use_case_ids};
use crate::core::{Finding, Project};
use crate::i18n::Message;

pub const ID: &str = "use-cases";

pub fn run(p: &Project) -> Vec<Finding> {
    let sheets = p.read(USE_CASES_SHEETS);
    let matrix = p.read(MATRIX_FILE);
    let mut findings = Vec::new();
    for uc in use_case_ids(p) {
        let heading = Regex::new(&format!(r"(?m)^##\s+{}(?-u:\b)", regex::escape(&uc))).expect("valid regex");
        if !heading.is_match(&sheets) {
            findings.push(Finding::warning(
                ID,
                Message::UseCaseWithoutSheet { use_case: uc.clone() },
            ));
        }
        if !matrix.contains(&uc) {
            findings.push(Finding::warning(ID, Message::NotInMatrix { id: uc }));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::{TestProject, texts};
    use crate::core::stats::USE_CASES_DIAGRAM;

    #[test]
    fn documented_use_cases_pass() {
        let t = TestProject::new(&[
            (USE_CASES_DIAGRAM, "usecase \"UC-001\\nPasser\" as UC1"),
            (USE_CASES_SHEETS, "# Fiches\n\n## UC-001 — Passer une commande\n"),
            (MATRIX_FILE, "| EXI-001 | UC-001 |"),
        ]);
        assert!(run(&t.load()).is_empty());
    }

    #[test]
    fn reports_missing_sheet_and_matrix() {
        let t = TestProject::new(&[
            (USE_CASES_DIAGRAM, "UC-001 UC-002"),
            (USE_CASES_SHEETS, "## UC-001 x\n### UC-002 wrong level\n## UC-0020"),
            (MATRIX_FILE, "UC-002"),
        ]);
        assert_eq!(
            texts(&run(&t.load())),
            [
                "UC-001 n'apparaît pas dans la matrice de traçabilité",
                "UC-002 est dans le diagramme mais n'a pas de fiche dans cas-utilisation.md",
            ]
        );
    }
}
