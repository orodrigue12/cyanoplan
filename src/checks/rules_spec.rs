//! Business rules (RG) are specified and traced:
//! - every `@RG-xxx` Gherkin tag refers to a rule of `regles.md`;
//! - every rule has a Gherkin scenario or a DMN table;
//! - every rule appears in the traceability matrix.

use std::sync::LazyLock;

use regex::Regex;

use crate::core::stats::{MATRIX_FILE, rule_ids};
use crate::core::{Finding, Project};
use crate::i18n::Message;

pub const ID: &str = "rules-spec";

static GHERKIN_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"@(RG-[0-9]+)(?-u:\b)").expect("valid regex"));
static DMN_REF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"RG[-_]([0-9]+)").expect("valid regex"));

pub fn run(p: &Project) -> Vec<Finding> {
    let defined = rule_ids(p);
    let mut findings = Vec::new();

    let mut tagged: Vec<String> = Vec::new();
    for feature in p.docs_ending_with(".feature") {
        for cap in GHERKIN_TAG.captures_iter(&feature.text) {
            let rule = cap[1].to_string();
            if !defined.contains(&rule) {
                findings.push(Finding::error(
                    ID,
                    Message::RuleTestedButUndefined {
                        rule: rule.clone(),
                        file: feature.rel.clone(),
                    },
                ));
            }
            tagged.push(rule);
        }
    }

    let in_dmn: Vec<String> = p
        .docs_ending_with(".dmn")
        .flat_map(|f| {
            DMN_REF
                .captures_iter(&f.text)
                .map(|c| format!("RG-{}", &c[1]))
                .collect::<Vec<_>>()
        })
        .collect();

    let matrix = p.read(MATRIX_FILE);
    for rule in defined {
        if !tagged.contains(&rule) && !in_dmn.contains(&rule) {
            findings.push(Finding::warning(
                ID,
                Message::RuleWithoutSpecification { rule: rule.clone() },
            ));
        }
        if !matrix.contains(&rule) {
            findings.push(Finding::warning(ID, Message::NotInMatrix { id: rule }));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::{TestProject, texts};
    use crate::core::Severity;

    const RULES: &str = "docs/02-regles-metier/regles.md";

    #[test]
    fn specified_and_traced_rules_pass() {
        let t = TestProject::new(&[
            (RULES, "| ID |\n|---|\n| RG-001 | a |\n| RG-002 | b |\n"),
            ("docs/02-regles-metier/features/a.feature", "@RG-001\nScénario: x\n"),
            ("docs/02-regles-metier/decisions/b.dmn", "<decision id=\"RG_002_x\"/>"),
            (MATRIX_FILE, "RG-001, RG-002"),
        ]);
        assert!(run(&t.load()).is_empty());
    }

    #[test]
    fn reports_unknown_tag_missing_spec_and_matrix() {
        let t = TestProject::new(&[
            (RULES, "| RG-001 | a |\n| RG-002 | b |\n"),
            ("docs/f.feature", "@RG-001 @RG-009\n@RG-009"),
            (MATRIX_FILE, "RG-001"),
        ]);
        let findings = run(&t.load());
        assert_eq!(
            texts(&findings),
            [
                "RG-009 est testée dans docs/f.feature mais absente de regles.md",
                "RG-009 est testée dans docs/f.feature mais absente de regles.md",
                "RG-002 n'a pas de spécification exécutable (scénario Gherkin @RG-002 ou table DMN)",
                "RG-002 n'apparaît pas dans la matrice de traçabilité",
            ]
        );
        assert_eq!(findings[0].severity, Severity::Error);
        assert_eq!(findings[2].severity, Severity::Warning);
    }
}
