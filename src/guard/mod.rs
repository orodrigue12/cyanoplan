//! `cyanoplan guard`: the gate before code. It fails when the design has
//! errors, when the traceability matrix is out of date, or when a file of a
//! validated layer changed since a git reference without the layer going
//! back to review.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::checks::required_files::layer_of;
use crate::checks::run_with;
use crate::core::{Config, Project, Severity};
use crate::extract::extract;
use crate::i18n::Catalog;
use crate::trace::{MATRIX_FILE, current_block, render_block};

/// Hash of git's empty tree: the base when `HEAD` has no commit yet.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
/// First line written in the hooks this command installs.
pub const HOOK_MARK: &str = "# cyanoplan guard";

/// A changed file of a validated layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drift {
    pub file: String,
    pub layer: String,
}

#[derive(Debug, Clone, Default)]
pub struct GuardReport {
    pub errors: usize,
    pub warnings: usize,
    pub matrix_outdated: bool,
    pub drift: Vec<Drift>,
}

impl GuardReport {
    pub fn passed(&self) -> bool {
        self.errors == 0 && !self.matrix_outdated && self.drift.is_empty()
    }
}

/// Checks the project; with `changed` (files changed since a reference),
/// also looks for changes in validated layers.
pub fn guard(project: &Project, cat: &dyn Catalog, changed: Option<&[String]>) -> GuardReport {
    let model = extract(project);
    let config = Config::load(project);
    let report = run_with(project, &model, &config);
    let (block, _) = render_block(&model, cat);
    let matrix = project.read(MATRIX_FILE);
    let mut drift = Vec::new();
    for file in changed.unwrap_or_default() {
        if let Some(layer) = layer_of(file) {
            if config.layer_status(layer).as_deref() == Some("validated") {
                drift.push(Drift {
                    file: file.clone(),
                    layer: layer.to_string(),
                });
            }
        }
    }
    GuardReport {
        errors: report.count(Severity::Error),
        warnings: report.count(Severity::Warning),
        matrix_outdated: current_block(&matrix).as_deref() != Some(block.as_str()),
        drift,
    }
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("git : {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("git")
            .trim()
            .to_string())
    }
}

/// Files under `docs/` changed since `since` (commits, staged and unstaged
/// changes, new untracked files), relative to the project root.
pub fn changed_since(root: &Path, since: &str) -> Result<Vec<String>, String> {
    let base = if git(
        root,
        &["rev-parse", "--verify", "--quiet", &format!("{since}^{{commit}}")],
    )
    .is_ok()
    {
        since.to_string()
    } else if since == "HEAD" {
        EMPTY_TREE.to_string() // first commit of the repository
    } else {
        // Reports git's own message for an unknown reference.
        git(root, &["rev-parse", "--verify", &format!("{since}^{{commit}}")])?;
        since.to_string()
    };
    let diff = git(root, &["diff", "--name-only", "--relative", &base, "--", "docs"])?;
    let new = git(root, &["ls-files", "--others", "--exclude-standard", "--", "docs"])?;
    let mut files: Vec<String> = diff.lines().chain(new.lines()).map(str::to_string).collect();
    files.sort();
    files.dedup();
    Ok(files)
}

/// The pre-commit hook: runs the guard of the project in `prefix` (its path
/// inside the repository, empty at the top).
pub fn hook_script(prefix: &str) -> String {
    format!(
        "#!/bin/sh\n{HOOK_MARK} — installé par « cyanoplan guard --install-hook »\n\
         cd \"$(git rev-parse --show-toplevel)/{prefix}\" || exit 1\n\
         if ! command -v cyanoplan >/dev/null 2>&1; then\n  \
         echo \"cyanoplan introuvable : garde de conception ignorée\" >&2\n  exit 0\nfi\n\
         exec cyanoplan guard --since HEAD\n"
    )
}

/// Where the hook of the repository holding `root` goes, and the project's
/// path inside the repository.
pub fn hook_target(root: &Path) -> Result<(PathBuf, String), String> {
    let path = git(root, &["rev-parse", "--git-path", "hooks/pre-commit"])?;
    let prefix = git(root, &["rev-parse", "--show-prefix"])?;
    Ok((root.join(path.trim()), prefix.trim().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::i18n::{Lang, catalog};

    #[test]
    fn a_fresh_project_passes() {
        let p = TestProject::from_profile("web", &[]);
        let r = guard(&p.load(), catalog(Lang::default()), None);
        assert!(r.passed(), "{r:?}");
    }

    #[test]
    fn changes_in_validated_layers_are_drift() {
        let p = TestProject::from_profile("web", &[]);
        let config = std::fs::read_to_string(p.dir.path().join("cyanoplan.json")).unwrap();
        let config = crate::status::set_layer_status(&config, "02-regles-metier", "validated").unwrap();
        std::fs::write(p.dir.path().join("cyanoplan.json"), config).unwrap();
        let changed = vec![
            "docs/02-regles-metier/regles.md".to_string(),
            "docs/03-uml/classes.puml".to_string(),
            "docs/99-tracabilite/matrice.md".to_string(),
        ];
        let r = guard(&p.load(), catalog(Lang::default()), Some(&changed));
        assert_eq!(
            r.drift,
            [Drift {
                file: "docs/02-regles-metier/regles.md".into(),
                layer: "02-regles-metier".into()
            }]
        );
        assert!(!r.passed());
    }

    #[test]
    fn an_outdated_matrix_fails() {
        let p = TestProject::from_profile("web", &[("docs/99-tracabilite/matrice.md", Some("# vide\n"))]);
        let r = guard(&p.load(), catalog(Lang::default()), None);
        assert!(r.matrix_outdated && !r.passed());
    }

    #[test]
    fn the_hook_runs_the_guard_of_the_project() {
        let h = hook_script("conception/");
        assert!(h.starts_with("#!/bin/sh\n# cyanoplan guard"));
        assert!(h.contains("/conception/\" || exit 1"));
        assert!(h.ends_with("exec cyanoplan guard --since HEAD\n"));
    }
}
