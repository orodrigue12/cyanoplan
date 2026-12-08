//! Every screen (ECR) of the inventory has a wireframe file named after it.

use crate::core::stats::screen_ids;
use crate::core::{Finding, Project};
use crate::i18n::Message;

pub const ID: &str = "screens-wireframes";

const UX_DIR: &str = "docs/07-ux-ui";

pub fn run(p: &Project) -> Vec<Finding> {
    let files = p.list(UX_DIR).join("\n");
    let screens: Vec<String> = screen_ids(p)
        .into_iter()
        .filter(|id| !files.contains(id.as_str()))
        .collect();
    if screens.is_empty() {
        return Vec::new();
    }
    vec![Finding::info(ID, Message::ScreensWithoutWireframe { screens })]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::{TestProject, texts};
    use crate::core::Severity;
    use crate::core::stats::JOURNEYS_FILE;

    #[test]
    fn screens_with_wireframes_pass() {
        let t = TestProject::new(&[
            (JOURNEYS_FILE, "| ECR-001 | a |"),
            ("docs/07-ux-ui/wireframes/ECR-001-x.puml", ""),
        ]);
        assert!(run(&t.load()).is_empty());
    }

    #[test]
    fn reports_screens_without_wireframe_in_one_info() {
        let t = TestProject::new(&[
            (JOURNEYS_FILE, "| ECR-001 | a |\n| ECR-002 | b |\n| ECR-003 | c |"),
            ("docs/07-ux-ui/wireframes/ECR-002-x.puml", ""),
        ]);
        let findings = run(&t.load());
        assert_eq!(texts(&findings), ["Écrans sans wireframe : ECR-001, ECR-003"]);
        assert_eq!(findings[0].severity, Severity::Info);
    }
}
