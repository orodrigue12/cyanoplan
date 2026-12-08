//! Every non-functional requirement (ENF) is covered by an architecture
//! decision: an ADR cites it in its `Réf. :` line.

use super::Context;
use crate::core::Finding;
use crate::extract::markdown::ADR_DIR;
use crate::i18n::Message;
use crate::model::{ElementType, Node};

pub const ID: &str = "enf-without-adr";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    ctx.model
        .elements_of(ElementType::NonFunctional)
        .into_iter()
        .filter(|enf| !ctx.model.links_to(&enf.id).any(|l| cites(ctx, l)))
        .map(|enf| Finding::new(ID, Message::NfrWithoutAdr { nfr: enf.id.clone() }).at(enf.location.clone()))
        .collect()
}

fn cites(ctx: &Context<'_>, link: &crate::model::Link) -> bool {
    let from_adr = matches!(&link.from, Node::Element(id) if id.starts_with("ADR-"));
    if !from_adr || !link.location.file.starts_with(ADR_DIR) {
        return false;
    }
    ctx.project
        .docs()
        .iter()
        .find(|d| d.rel == link.location.file)
        .and_then(|d| d.text.lines().nth(link.location.line - 1))
        .is_some_and(|line| line.contains("Réf"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;

    const VISION: (&str, &str) = (
        "docs/00-vision/vision.md",
        "| ID | Catégorie | Exigence |\n|---|---|---|\n| ENF-001 | Perf | < 1 s |\n| ENF-002 | Dispo | 99,5 % |\n| ENF-003 | Sécu | chiffré |\n",
    );

    #[test]
    fn cited_in_ref_line_passes() {
        let t = TestProject::new(&[
            VISION,
            (
                "docs/04-architecture/adr/0002-x.md",
                "# ADR-0002 — Pile\n\n- **Réf. :** ENF-001, ENF-002\n",
            ),
            (
                "docs/04-architecture/adr/0003-y.md",
                "# ADR-0003 — Base\n- Réf. : ENF-003\n",
            ),
        ]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn other_mentions_do_not_count() {
        let t = TestProject::new(&[
            VISION,
            (
                "docs/04-architecture/adr/0002-x.md",
                "# ADR-0002 — Pile\n- Réf. : ENF-001\n\nVoir aussi ENF-002.\n",
            ),
            ("docs/04-architecture/model.c4", "// Réf. : ENF-003\n"),
        ]);
        assert_eq!(
            t.texts(run),
            [
                "ENF-002 n'est couverte par aucun ADR (à citer dans la ligne « Réf. : » d'un ADR)",
                "ENF-003 n'est couverte par aucun ADR (à citer dans la ligne « Réf. : » d'un ADR)",
            ]
        );
    }
}
