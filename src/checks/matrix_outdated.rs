//! The traceability matrix is what `cyanoplan trace` would generate.

use super::Context;
use crate::core::Finding;
use crate::i18n::{Lang, Message, catalog};
use crate::model::Location;
use crate::trace::{MATRIX_FILE, START, current_block, render_block};

pub const ID: &str = "matrix-outdated";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    if !ctx.project.exists(MATRIX_FILE) {
        return Vec::new();
    }
    let text = ctx.project.read(MATRIX_FILE);
    let (expected, _) = render_block(ctx.model, catalog(Lang::default()));
    if current_block(&text).as_deref() == Some(expected.as_str()) {
        return Vec::new();
    }
    let line = text.lines().position(|l| l.contains(START)).map_or(1, |i| i + 1);
    vec![Finding::new(ID, Message::MatrixOutdated).at(Location::new(MATRIX_FILE, line))]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::core::Project;
    use crate::extract::extract;
    use crate::i18n::French;
    use crate::trace::update;

    const SHEETS: (&str, &str) = ("docs/03-uml/cas-utilisation.md", "## UC-001 — a\n");

    #[test]
    fn generated_matrix_passes_and_stale_one_fails() {
        let t = TestProject::new(&[SHEETS, (MATRIX_FILE, "# M\n\n| a |\n|---|\n| UC-001 |\n")]);
        assert_eq!(
            t.texts(run),
            ["La matrice de traçabilité n'est pas à jour : lance « cyanoplan trace »"]
        );

        let project = Project::load(t.dir.path());
        let (block, _) = render_block(&extract(&project), &French);
        let new = update(Some(&project.read(MATRIX_FILE)), &block, &French);
        std::fs::write(t.dir.path().join(MATRIX_FILE), new).unwrap();
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn no_matrix_file_is_handled_by_required_files() {
        let t = TestProject::new(&[SHEETS]);
        assert!(t.run(run).is_empty());
    }
}
