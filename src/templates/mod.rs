//! The design template embedded in the binary, and project initialisation.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use include_dir::{Dir, DirEntry, include_dir};
use regex::{Captures, Regex};

use crate::core::date::today_utc;
use crate::core::fs::slugify;

static TEMPLATE: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/template");

/// Extensions of the files in which `{{VARIABLES}}` are replaced.
const TEXT_EXTENSIONS: &[&str] = &[
    "md", "mdc", "json", "yaml", "yml", "puml", "cml", "c4", "dbml", "feature", "dmn", "bpmn", "txt",
];

static VARIABLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{([A-Za-z0-9_]+)\}\}").expect("valid regex"));

/// A file of the embedded template.
#[derive(Debug, Clone, Copy)]
pub struct TemplateFile {
    /// Path relative to the template root, with `/`.
    pub rel: &'static str,
    pub contents: &'static [u8],
}

/// Every template file, sorted by name at each folder level.
pub fn files() -> Vec<TemplateFile> {
    let mut out = Vec::new();
    collect(&TEMPLATE, &mut out);
    out
}

fn collect(dir: &'static Dir<'static>, out: &mut Vec<TemplateFile>) {
    let mut entries: Vec<&'static DirEntry<'static>> = dir.entries().iter().collect();
    entries.sort_by_key(|e| e.path().file_name().map(|n| n.to_os_string()));
    for entry in entries {
        match entry {
            DirEntry::Dir(d) => collect(d, out),
            DirEntry::File(f) => {
                let rel = f.path().to_str().expect("template paths are UTF-8");
                out.push(TemplateFile {
                    rel,
                    contents: f.contents(),
                });
            }
        }
    }
}

/// Values substituted for `{{NAME}}` placeholders.
#[derive(Debug, Clone, Default)]
pub struct Variables(BTreeMap<&'static str, String>);

impl Variables {
    /// Standard variables for a project name.
    pub fn for_project(name: &str) -> Self {
        let mut vars = BTreeMap::new();
        vars.insert("PROJECT_NAME", name.to_string());
        vars.insert("PROJECT_SLUG", slugify(name));
        vars.insert("DATE", today_utc());
        vars.insert("CYANOPLAN_VERSION", crate::VERSION.to_string());
        Self(vars)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }
}

/// Replaces known `{{NAME}}` placeholders; unknown ones are left as they are.
pub fn render(text: &str, vars: &Variables) -> String {
    VARIABLE
        .replace_all(text, |c: &Captures| {
            vars.get(&c[1]).map_or_else(|| c[0].to_string(), str::to_string)
        })
        .into_owned()
}

fn is_text(rel: &str) -> bool {
    Path::new(rel)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| TEXT_EXTENSIONS.contains(&e))
}

/// Options of `cyanoplan init`.
#[derive(Debug, Clone)]
pub struct InitOptions {
    pub target: PathBuf,
    pub name: String,
    pub force: bool,
}

/// What `init` did.
#[derive(Debug, Clone, Default)]
pub struct InitOutcome {
    pub created: usize,
    /// Template files not written because they already existed.
    pub skipped: Vec<String>,
}

/// Copies the template into `target`, replacing the variables in text files.
/// Existing files are kept unless `force` is set.
pub fn init(opts: &InitOptions) -> io::Result<InitOutcome> {
    let vars = Variables::for_project(&opts.name);
    fs::create_dir_all(&opts.target)?;
    let mut outcome = InitOutcome::default();
    for file in files() {
        let dest = file.rel.split('/').fold(opts.target.clone(), |p, part| p.join(part));
        if dest.exists() && !opts.force {
            outcome.skipped.push(file.rel.to_string());
            continue;
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        if is_text(file.rel) {
            fs::write(&dest, render(&String::from_utf8_lossy(file.contents), &vars))?;
        } else {
            fs::write(&dest, file.contents)?;
        }
        outcome.created += 1;
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_is_embedded_with_hidden_files() {
        let rels: Vec<_> = files().iter().map(|f| f.rel).collect();
        assert_eq!(rels.len(), 48);
        assert_eq!(rels[0], ".claude/commands/cyano-architecture.md");
        assert!(rels.contains(&".mcp.json"));
        assert!(rels.contains(&"docs/99-tracabilite/matrice.md"));
    }

    #[test]
    fn render_replaces_known_variables_only() {
        let vars = Variables::for_project("Épicerie Démo");
        assert_eq!(
            render("{{PROJECT_NAME}}/{{PROJECT_SLUG}}/{{OTHER}}", &vars),
            "Épicerie Démo/epicerie_demo/{{OTHER}}"
        );
        assert_eq!(render("{{DATE}}", &vars).len(), 10);
    }

    #[test]
    fn init_keeps_existing_files_unless_forced() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("p");
        let opts = InitOptions {
            target: target.clone(),
            name: "Demo".into(),
            force: false,
        };
        let first = init(&opts).unwrap();
        assert_eq!((first.created, first.skipped.len()), (48, 0));
        let vision = fs::read_to_string(target.join("docs/00-vision/vision.md")).unwrap();
        assert!(vision.starts_with("# Vision produit — Demo"));
        assert!(!vision.contains("{{"));

        fs::write(target.join("AGENTS.md"), "mine").unwrap();
        let again = init(&opts).unwrap();
        assert_eq!((again.created, again.skipped.len()), (0, 48));
        assert_eq!(fs::read_to_string(target.join("AGENTS.md")).unwrap(), "mine");

        let forced = init(&InitOptions { force: true, ..opts }).unwrap();
        assert_eq!(forced.created, 48);
        assert_ne!(fs::read_to_string(target.join("AGENTS.md")).unwrap(), "mine");
    }
}
