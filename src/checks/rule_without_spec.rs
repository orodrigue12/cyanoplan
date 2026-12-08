//! Every business rule has an executable specification: a Gherkin scenario
//! tagged `@RG-xxx` or a DMN decision table.

use super::Context;
use crate::core::Finding;
use crate::i18n::Message;
use crate::model::{ElementType, LinkKind};

pub const ID: &str = "rule-without-spec";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    ctx.model
        .elements_of(ElementType::Rule)
        .into_iter()
        .filter(|rule| {
            !ctx.model.links_to(&rule.id).any(|l| {
                l.kind == LinkKind::Tests || (l.kind == LinkKind::Specifies && l.location.file.ends_with(".dmn"))
            })
        })
        .map(|rule| {
            Finding::new(ID, Message::RuleWithoutSpecification { rule: rule.id.clone() }).at(rule.location.clone())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;

    const RULES: (&str, &str) = (
        "docs/02-regles-metier/regles.md",
        "| ID | Énoncé |\n|---|---|\n| RG-001 | a |\n| RG-002 | b |\n| RG-003 | c |\n",
    );

    #[test]
    fn gherkin_or_dmn_is_enough() {
        let t = TestProject::new(&[
            RULES,
            ("docs/f.feature", "@RG-001 @RG-003\nScénario: x\n"),
            ("docs/d.dmn", "<definitions><decision id=\"RG_002_x\"/></definitions>"),
        ]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn a_mention_is_not_a_specification() {
        let t = TestProject::new(&[
            RULES,
            ("docs/f.feature", "# RG-002\n@RG-001\n"),
            ("docs/x.md", "RG-003"),
        ]);
        assert_eq!(
            t.texts(run),
            [
                "RG-002 n'a pas de spécification exécutable (scénario Gherkin @RG-002 ou table DMN)",
                "RG-003 n'a pas de spécification exécutable (scénario Gherkin @RG-003 ou table DMN)",
            ]
        );
    }
}
