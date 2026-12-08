//! Helpers to build small projects on disk for check tests.

use std::fs;

use crate::core::{Finding, Project};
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
}

/// Findings rendered as French text, to compare with expected messages.
pub fn texts(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| French.message(&f.message)).collect()
}
