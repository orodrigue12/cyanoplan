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
