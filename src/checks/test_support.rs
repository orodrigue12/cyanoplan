//! Helpers to build small projects on disk for check tests.

use std::fs;

use super::Context;
use crate::core::{Config, Finding, Project};
use crate::extract::extract;
use crate::i18n::{Catalog, French};

pub struct TestProject {
    pub dir: tempfile::TempDir,
}

impl TestProject {
    pub fn new(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        for (rel, text) in files {
            let p = dir.path().join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        Self { dir }
    }

    /// A fresh project of the given profile, as `init` creates it, with
    /// some files replaced (`Some`) or removed (`None`).
    pub fn from_profile(profile: &str, changes: &[(&str, Option<&str>)]) -> Self {
        let p = crate::templates::profile(profile).unwrap();
        let vars = crate::templates::Variables::new("Test", profile);
        let mut files: Vec<(String, String)> = crate::templates::render_project(&p, &vars)
            .into_iter()
            .map(|(rel, b)| (rel.to_string(), String::from_utf8_lossy(&b).into_owned()))
            .collect();
        for (rel, text) in changes {
            files.retain(|(r, _)| r != rel);
            if let Some(t) = text {
                files.push(((*rel).to_string(), (*t).to_string()));
            }
        }
        let refs: Vec<(&str, &str)> = files.iter().map(|(r, t)| (r.as_str(), t.as_str())).collect();
        Self::new(&refs)
    }

    pub fn load(&self) -> Project {
        Project::load(self.dir.path())
    }

    /// Runs one check on the project and returns its findings.
    pub fn run(&self, check: fn(&Context<'_>) -> Vec<Finding>) -> Vec<Finding> {
        let project = self.load();
        let model = extract(&project);
        let config = Config::load(&project);
        check(&Context {
            project: &project,
            model: &model,
            config: &config,
        })
    }

    /// Same as [`run`](Self::run), with the messages in French.
    pub fn texts(&self, check: fn(&Context<'_>) -> Vec<Finding>) -> Vec<String> {
        texts(&self.run(check))
    }
}

/// Findings rendered as French text, to compare with expected messages.
pub fn texts(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| French.message(&f.message)).collect()
}
