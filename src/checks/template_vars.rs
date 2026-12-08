//! No `{{VARIABLE}}` placeholder is left in the design files.

use std::sync::LazyLock;

use regex::Regex;

use crate::core::{Finding, Project};
use crate::i18n::Message;

pub const ID: &str = "template-vars";

static PLACEHOLDER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{[A-Za-z0-9_]+\}\}").expect("valid regex"));

/// Reports the first unreplaced placeholder of each file under `docs/`.
pub fn run(p: &Project) -> Vec<Finding> {
    p.docs()
        .iter()
        .filter_map(|f| {
            PLACEHOLDER.find(&f.text).map(|m| {
                Finding::error(
                    ID,
                    Message::UnreplacedVariable {
                        variable: m.as_str().to_string(),
                        file: f.rel.clone(),
                    },
                )
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::{TestProject, texts};

    #[test]
    fn clean_files_pass() {
        let t = TestProject::new(&[("docs/a.md", "Projet { x } {{ espace }}")]);
        assert!(run(&t.load()).is_empty());
    }

    #[test]
    fn reports_first_placeholder_per_file() {
        let t = TestProject::new(&[("docs/b.md", "{{A}} {{B}}"), ("docs/a.md", "x {{PROJECT_NAME}}")]);
        assert_eq!(
            texts(&run(&t.load())),
            [
                "Variable non remplacée {{PROJECT_NAME}} dans docs/a.md",
                "Variable non remplacée {{A}} dans docs/b.md"
            ]
        );
    }
}
