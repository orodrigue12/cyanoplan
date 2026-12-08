//! Every mandatory design file exists. In a project created with a
//! profile, files of a layer it does not declare in `cyanoplan.json` (for
//! example `07-ux-ui` for an API) are not required.

use super::Context;
use crate::core::Finding;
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

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    REQUIRED
        .iter()
        .filter(|f| layer_of(f).is_none_or(|l| ctx.config.has_layer(l)))
        .filter(|f| !ctx.project.exists(f))
        .map(|f| Finding::new(ID, Message::MissingFile { path: (*f).to_string() }))
        .collect()
}

/// Layer folder of a design file: `docs/07-ux-ui/x` → `07-ux-ui`. The
/// traceability folder `99-tracabilite` belongs to every project.
pub fn layer_of(rel: &str) -> Option<&str> {
    let layer = rel.strip_prefix("docs/")?.split('/').next()?;
    (layer != "99-tracabilite" && rel.len() > 5 + layer.len()).then_some(layer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;

    #[test]
    fn all_present() {
        let files: Vec<(&str, &str)> = REQUIRED.iter().map(|f| (*f, "")).collect();
        let t = TestProject::new(&files);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn reports_missing_in_order() {
        let t = TestProject::new(&[("AGENTS.md", "")]);
        let out = t.texts(run);
        assert_eq!(out.len(), REQUIRED.len() - 1);
        assert_eq!(out[0], "Fichier manquant : cyanoplan.json");
        assert_eq!(out.last().unwrap(), "Fichier manquant : docs/99-tracabilite/matrice.md");
    }

    #[test]
    fn files_of_undeclared_layers_are_not_required() {
        let mut files: Vec<(&str, &str)> = REQUIRED
            .iter()
            .filter(|f| !f.contains("07-ux-ui"))
            .map(|f| (*f, ""))
            .collect();
        files.retain(|(f, _)| *f != "cyanoplan.json");
        files.push((
            "cyanoplan.json",
            r#"{"profile": "api", "layers": {"00-vision": "draft", "06-api": "draft"}}"#,
        ));
        let t = TestProject::new(&files);
        assert!(t.run(run).is_empty());
        assert_eq!(layer_of("docs/07-ux-ui/parcours.md"), Some("07-ux-ui"));
        assert_eq!(layer_of("docs/99-tracabilite/matrice.md"), None);
        assert_eq!(layer_of("AGENTS.md"), None);
    }
}
