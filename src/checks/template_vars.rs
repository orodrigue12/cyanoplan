//! No `{{VARIABLE}}` placeholder is left in the design files.

use std::sync::LazyLock;

use regex::Regex;

use super::Context;
use crate::core::Finding;
use crate::extract::line_of;
use crate::i18n::Message;
use crate::model::Location;

pub const ID: &str = "template-vars";

static PLACEHOLDER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{[A-Za-z0-9_]+\}\}").expect("valid regex"));

/// Reports the first unreplaced placeholder of each file under `docs/`.
pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    ctx.project
        .docs()
        .iter()
        .filter_map(|f| {
            PLACEHOLDER.find(&f.text).map(|m| {
                let variable = m.as_str().to_string();
                let at = Location::new(&f.rel, line_of(&f.text, &variable));
                Finding::new(
                    ID,
                    Message::UnreplacedVariable {
                        variable,
                        file: f.rel.clone(),
                    },
                )
                .at(at)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;

    #[test]
    fn clean_files_pass() {
        let t = TestProject::new(&[("docs/a.md", "Projet { x } {{ espace }}")]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn reports_first_placeholder_per_file() {
        let t = TestProject::new(&[("docs/b.md", "{{A}} {{B}}"), ("docs/a.md", "x {{PROJECT_NAME}}")]);
        assert_eq!(
            t.texts(run),
            [
                "Variable non remplacée {{PROJECT_NAME}} dans docs/a.md",
                "Variable non remplacée {{A}} dans docs/b.md"
            ]
        );
    }
}
