//! Counts the open questions (`- [ ] …` checkboxes) left in the design.

use std::sync::LazyLock;

use regex::Regex;

use super::Context;
use crate::core::Finding;
use crate::i18n::Message;

pub const ID: &str = "open-questions";

static OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^- \[ \] \S").expect("valid regex"));

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    let count: usize = ctx.project.docs().iter().map(|f| OPEN.find_iter(&f.text).count()).sum();
    if count == 0 {
        return Vec::new();
    }
    vec![Finding::new(ID, Message::OpenQuestions { count })]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;

    #[test]
    fn empty_checkboxes_do_not_count() {
        let t = TestProject::new(&[("docs/a.md", "## Questions ouvertes\n\n- [ ] \n- [x] fait\n")]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn counts_across_files() {
        let t = TestProject::new(&[("docs/a.md", "- [ ] Q1\n- [ ] Q2\n"), ("docs/b/c.md", "- [ ] Q3")]);
        assert_eq!(t.texts(run), ["3 question(s) ouverte(s) à résoudre"]);
    }
}
