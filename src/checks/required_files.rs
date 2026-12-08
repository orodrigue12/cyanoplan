//! Every mandatory design file exists.

use crate::core::{Finding, Project};
use crate::i18n::Message;

pub const ID: &str = "required-files";

/// Files every Cyanoplan project must contain.
pub const REQUIRED: &[&str] = &[
    "AGENTS.md",
    "cyanoplan.json",
    "docs/00-vision/vision.md",
    "docs/00-vision/personas.md",
    "docs/00-vision/glossaire.md",
    "docs/01-domaine/context-map.cml",
    "docs/01-domaine/evenements.md",
    "docs/02-regles-metier/regles.md",
    "docs/03-uml/cas-utilisation.puml",
    "docs/03-uml/classes.puml",
    "docs/04-architecture/model.c4",
    "docs/05-donnees/schema.dbml",
    "docs/06-api/openapi.yaml",
    "docs/07-ux-ui/parcours.md",
    "docs/99-tracabilite/matrice.md",
];

pub fn run(p: &Project) -> Vec<Finding> {
    REQUIRED
        .iter()
        .filter(|f| !p.exists(f))
        .map(|f| Finding::error(ID, Message::MissingFile { path: (*f).to_string() }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::{TestProject, texts};

    #[test]
    fn all_present() {
        let files: Vec<(&str, &str)> = REQUIRED.iter().map(|f| (*f, "")).collect();
        let t = TestProject::new(&files);
        assert!(run(&t.load()).is_empty());
    }

    #[test]
    fn reports_missing_in_order() {
        let t = TestProject::new(&[("AGENTS.md", "")]);
        let out = texts(&run(&t.load()));
        assert_eq!(out.len(), REQUIRED.len() - 1);
        assert_eq!(out[0], "Fichier manquant : cyanoplan.json");
        assert_eq!(out.last().unwrap(), "Fichier manquant : docs/99-tracabilite/matrice.md");
    }
}
