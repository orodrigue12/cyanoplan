//! Counts the open questions (`- [ ] …` checkboxes) left in the design.

use std::sync::LazyLock;

use regex::Regex;

use crate::core::{Finding, Project};
use crate::i18n::Message;

pub const ID: &str = "open-questions";

static OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^- \[ \] \S").expect("valid regex"));

pub fn run(p: &Project) -> Vec<Finding> {
    let count: usize = p.docs().iter().map(|f| OPEN.find_iter(&f.text).count()).sum();
    if count == 0 {
        return Vec::new();
    }
    vec![Finding::info(ID, Message::OpenQuestions { count })]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::{TestProject, texts};

    #[test]
    fn empty_checkboxes_do_not_count() {
        let t = TestProject::new(&[("docs/a.md", "## Questions ouvertes\n\n- [ ] \n- [x] fait\n")]);
        assert!(run(&t.load()).is_empty());
    }

    #[test]
    fn counts_across_files() {
        let t = TestProject::new(&[("docs/a.md", "- [ ] Q1\n- [ ] Q2\n"), ("docs/b/c.md", "- [ ] Q3")]);
        assert_eq!(texts(&run(&t.load())), ["3 question(s) ouverte(s) à résoudre"]);
    }
}
