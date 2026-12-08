//! Every screen (ECR) has a wireframe: a file under `07-ux-ui/` named after
//! it, or a wireframe that displays it.

use super::Context;
use crate::core::Finding;
use crate::i18n::Message;
use crate::model::{ElementType, LinkKind, Node};

pub const ID: &str = "screen-without-wireframe";

const UX_DIR: &str = "docs/07-ux-ui";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    let files = ctx.project.list(UX_DIR).join("\n");
    let screens: Vec<String> = ctx
        .model
        .elements_of(ElementType::Screen)
        .into_iter()
        .map(|e| e.id.clone())
        .filter(|id| !files.contains(id.as_str()))
        .filter(|id| {
            !ctx.model
                .links_to(id)
                .any(|l| l.kind == LinkKind::Displays && matches!(l.from, Node::File(_)))
        })
        .collect();
    if screens.is_empty() {
        return Vec::new();
    }
    vec![Finding::new(ID, Message::ScreensWithoutWireframe { screens })]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::core::stats::JOURNEYS_FILE;

    const SCREENS: (&str, &str) = (
        JOURNEYS_FILE,
        "| ID | Écran |\n|---|---|\n| ECR-001 | a |\n| ECR-002 | b |\n| ECR-003 | c |\n",
    );

    #[test]
    fn screens_with_wireframes_pass() {
        let t = TestProject::new(&[
            SCREENS,
            ("docs/07-ux-ui/wireframes/ECR-001-x.puml", ""),
            ("docs/07-ux-ui/wireframes/ECR-002-y.puml", ""),
            ("docs/07-ux-ui/wireframes/ECR-003-z.puml", ""),
        ]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn reports_screens_without_wireframe_in_one_finding() {
        let t = TestProject::new(&[SCREENS, ("docs/07-ux-ui/wireframes/ECR-002-x.puml", "")]);
        assert_eq!(t.texts(run), ["Écrans sans wireframe : ECR-001, ECR-003"]);
    }
}
