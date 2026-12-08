//! Every identifier mentioned somewhere is defined in its source of truth.
//! An unknown `@RG-xxx` Gherkin tag keeps the v0.1 message.

use super::Context;
use crate::core::Finding;
use crate::core::stats::USE_CASES_DIAGRAM;
use crate::i18n::Message;
use crate::model::LinkKind;

pub const ID: &str = "unknown-reference";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    let mut seen: Vec<(&str, &str)> = Vec::new();
    let mut findings = Vec::new();
    for link in &ctx.model.links {
        if ctx.model.is_defined(&link.to) {
            continue;
        }
        // Use cases of the diagram without a sheet: see `usecase-without-sheet`.
        if link.location.file == USE_CASES_DIAGRAM && link.to.starts_with("UC-") {
            continue;
        }
        let key = (link.to.as_str(), link.location.file.as_str());
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let message = if link.kind == LinkKind::Tests && link.to.starts_with("RG-") {
            Message::RuleTestedButUndefined {
                rule: link.to.clone(),
                file: link.location.file.clone(),
            }
        } else {
            Message::UnknownReference {
                id: link.to.clone(),
                at: link.location.to_string(),
            }
        };
        findings.push(Finding::new(ID, message).at(link.location.clone()));
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;

    const RULES: (&str, &str) = (
        "docs/02-regles-metier/regles.md",
        "| ID | Énoncé |\n|---|---|\n| RG-001 | a |\n",
    );

    #[test]
    fn known_references_pass() {
        let t = TestProject::new(&[RULES, ("docs/a.md", "Voir RG-001.\n"), ("docs/f.feature", "@RG-001\n")]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn unknown_references_once_per_file() {
        let t = TestProject::new(&[
            RULES,
            ("docs/a.md", "x\nVoir RG-009 et ADR-0002.\nEncore RG-009.\n"),
            ("docs/f.feature", "@RG-099\n"),
            (USE_CASES_DIAGRAM, "usecase \"UC-001\" as U\n"),
        ]);
        assert_eq!(
            t.texts(run),
            [
                "RG-009 est cité dans docs/a.md:2 mais n'est défini nulle part",
                "ADR-0002 est cité dans docs/a.md:2 mais n'est défini nulle part",
                "RG-099 est testée dans docs/f.feature mais absente de regles.md",
            ]
        );
    }
}
