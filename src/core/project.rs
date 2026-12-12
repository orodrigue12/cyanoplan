//! Loading of a Cyanoplan design project from disk.

use std::path::{Path, PathBuf};

use super::fs::{read_text, walk};

/// A text file under `docs/`, with its path relative to the project root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocFile {
    /// Path relative to the project root, always with `/` (for example
    /// `docs/02-regles-metier/regles.md`).
    pub rel: String,
    pub text: String,
}

/// A design project: its root folder and the content of `docs/`.
#[derive(Debug, Clone)]
pub struct Project {
    root: PathBuf,
    docs: Option<Vec<DocFile>>,
    /// Unsaved texts of files outside `docs/` (an editor's buffers).
    overlay: std::collections::HashMap<String, String>,
}

impl Project {
    /// Reads the project at `root`. Only `docs/` is loaded in memory; other
    /// files are read on demand.
    pub fn load(root: &Path) -> Self {
        let docs_dir = root.join("docs");
        let docs = docs_dir.is_dir().then(|| {
            walk(&docs_dir)
                .into_iter()
                .map(|rel| DocFile {
                    text: read_text(&docs_dir.join(&rel)),
                    rel: format!("docs/{rel}"),
                })
                .collect()
        });
        Self {
            root: root.to_path_buf(),
            docs,
            overlay: std::collections::HashMap::new(),
        }
    }

    /// Replaces the text of a file with the one an editor holds, saved or
    /// not (`rel` relative to the root, with `/`).
    pub fn set_text(&mut self, rel: &str, text: String) {
        if !rel.starts_with("docs/") {
            self.overlay.insert(rel.to_string(), text);
            return;
        }
        let docs = self.docs.get_or_insert_with(Vec::new);
        match docs.iter_mut().find(|f| f.rel == rel) {
            Some(f) => f.text = text,
            None => docs.push(DocFile {
                rel: rel.to_string(),
                text,
            }),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Whether the project has a `docs/` folder.
    pub fn has_docs(&self) -> bool {
        self.docs.is_some()
    }

    /// All files under `docs/`, in a stable order.
    pub fn docs(&self) -> &[DocFile] {
        self.docs.as_deref().unwrap_or(&[])
    }

    /// Files under `docs/` whose name ends with `suffix` (for example `.feature`).
    pub fn docs_ending_with<'a>(&'a self, suffix: &'a str) -> impl Iterator<Item = &'a DocFile> + 'a {
        self.docs().iter().filter(move |f| f.rel.ends_with(suffix))
    }

    /// Whether a file or folder exists, `rel` being relative to the root.
    pub fn exists(&self, rel: &str) -> bool {
        self.path(rel).exists()
    }

    /// Text of a file relative to the root; empty if it does not exist.
    pub fn read(&self, rel: &str) -> String {
        if let Some(text) = self.overlay.get(rel) {
            return text.clone();
        }
        read_text(&self.path(rel))
    }

    /// Parses a YAML file relative to the root. `None` if the file is
    /// missing; an error message if it is not valid YAML.
    pub fn read_yaml(&self, rel: &str) -> Option<Result<serde_yaml_ng::Value, String>> {
        let path = self.path(rel);
        if !path.is_file() {
            return None;
        }
        Some(serde_yaml_ng::from_str(&read_text(&path)).map_err(|e| e.to_string()))
    }

    /// Files under a folder relative to the root, relative to that folder.
    pub fn list(&self, rel_dir: &str) -> Vec<String> {
        walk(&self.path(rel_dir))
    }

    fn path(&self, rel: &str) -> PathBuf {
        rel.split('/').fold(self.root.clone(), |p, part| p.join(part))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn project(files: &[(&str, &str)]) -> (tempfile::TempDir, Project) {
        let dir = tempfile::tempdir().unwrap();
        for (rel, text) in files {
            let p = dir.path().join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        let p = Project::load(dir.path());
        (dir, p)
    }

    #[test]
    fn loads_docs_in_order() {
        let (_d, p) = project(&[("docs/b.md", "B"), ("docs/a/x.feature", "X"), ("AGENTS.md", "A")]);
        assert!(p.has_docs());
        let rels: Vec<_> = p.docs().iter().map(|f| f.rel.as_str()).collect();
        assert_eq!(rels, ["docs/a/x.feature", "docs/b.md"]);
        assert_eq!(p.docs_ending_with(".feature").count(), 1);
        assert!(p.exists("AGENTS.md"));
        assert_eq!(p.read("AGENTS.md"), "A");
        assert_eq!(p.read("missing.md"), "");
    }

    #[test]
    fn no_docs_folder() {
        let (_d, p) = project(&[("AGENTS.md", "")]);
        assert!(!p.has_docs());
        assert!(p.docs().is_empty());
    }

    #[test]
    fn reads_yaml() {
        let (_d, p) = project(&[
            ("docs/a.yaml", "openapi: 3.1.0\ninfo:\n  title: T\n"),
            ("docs/bad.yaml", "a: ["),
        ]);
        let v = p.read_yaml("docs/a.yaml").unwrap().unwrap();
        assert_eq!(v["info"]["title"].as_str(), Some("T"));
        assert!(p.read_yaml("docs/bad.yaml").unwrap().is_err());
        assert!(p.read_yaml("docs/none.yaml").is_none());
    }
}
