//! An identifier is defined only once.

use super::Context;
use crate::core::Finding;
use crate::i18n::Message;

pub const ID: &str = "duplicate-id";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    let defs = &ctx.model.definitions;
    defs.iter()
        .enumerate()
        .filter_map(|(i, d)| {
            let first = defs[..i].iter().find(|o| o.id == d.id)?;
            let message = Message::DuplicateId {
                id: d.id.clone(),
                first: first.location.to_string(),
                second: d.location.to_string(),
            };
            Some(Finding::new(ID, message).at(d.location.clone()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;

    const RULES: &str = "docs/02-regles-metier/regles.md";

    #[test]
    fn unique_ids_pass() {
        let t = TestProject::new(&[(RULES, "| ID | Énoncé |\n|---|---|\n| RG-001 | a |\n| RG-002 | b |\n")]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn duplicates_are_reported_at_the_second_definition() {
        let t = TestProject::new(&[(RULES, "| ID | Énoncé |\n|---|---|\n| RG-001 | a |\n| RG-001 | b |\n")]);
        let f = t.run(run);
        assert_eq!(
            crate::checks::test_support::texts(&f),
            ["RG-001 est défini deux fois : docs/02-regles-metier/regles.md:3 et docs/02-regles-metier/regles.md:4"]
        );
        assert_eq!(f[0].location.as_ref().unwrap().line, 4);
    }
}
