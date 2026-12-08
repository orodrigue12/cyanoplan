//! Gherkin: `@RG-xxx` tags mean the scenario tests the rule; other
//! identifiers (comments, steps) are plain references.

use super::Sink;
use crate::core::DocFile;
use crate::model::{Format, LinkKind, Model};

pub fn extract(file: &DocFile, model: &mut Model) -> Format {
    let mut sink = Sink::new(model, &file.rel);
    let node = sink.file_node();
    for (i, line) in file.text.lines().enumerate() {
        let t = line.trim_start();
        let kind = if t.starts_with('@') {
            LinkKind::Tests
        } else {
            LinkKind::References
        };
        if kind == LinkKind::Tests {
            for tag in t.split_whitespace().filter_map(|w| w.strip_prefix('@')) {
                sink.link_all(&node, tag, kind, i + 1, None);
            }
        } else {
            sink.link_all(&node, line, kind, i + 1, None);
        }
    }
    Format::Gherkin
}

#[cfg(test)]
mod tests {
    use crate::extract::test_support::{links, run};

    #[test]
    fn tags_test_rules_and_comments_reference() {
        let text = "# language: fr\n# Réf. : UC-001\n@commande\nFonctionnalité: x\n  @RG-001 @RG-002\n  Scénario: y\n    Alors l'événement EVT-005 est émis\n";
        let (m, _) = run("docs/02-regles-metier/features/commande.feature", text);
        assert_eq!(
            links(&m),
            [
                "file -references-> UC-001 @2",
                "file -tests-> RG-001 @5",
                "file -tests-> RG-002 @5",
                "file -references-> EVT-005 @7"
            ]
        );
    }

    #[test]
    fn tag_glued_to_text_is_ignored() {
        let (m, _) = run("docs/a.feature", "@commande\nScénario: email@RG-001x\n");
        assert!(m.links.is_empty());
    }
}
