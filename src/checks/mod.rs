//! Design checks run by `cyanoplan check`, one rule per file.

use crate::core::{Finding, Project, Stats};

pub mod events_asyncapi;
pub mod layer_status;
pub mod open_questions;
pub mod required_files;
pub mod rules_spec;
pub mod screens_wireframes;
pub mod template_vars;
pub mod use_cases;

#[cfg(test)]
pub(crate) mod test_support;

/// A check: an identifier and the function that runs it.
pub struct CheckDef {
    pub id: &'static str,
    /// The check only makes sense when the project has a `docs/` folder.
    pub needs_docs: bool,
    pub run: fn(&Project) -> Vec<Finding>,
}

/// Every check, in the order their findings are reported.
pub const ALL: &[CheckDef] = &[
    CheckDef {
        id: required_files::ID,
        needs_docs: false,
        run: required_files::run,
    },
    CheckDef {
        id: template_vars::ID,
        needs_docs: true,
        run: template_vars::run,
    },
    CheckDef {
        id: rules_spec::ID,
        needs_docs: true,
        run: rules_spec::run,
    },
    CheckDef {
        id: use_cases::ID,
        needs_docs: true,
        run: use_cases::run,
    },
    CheckDef {
        id: events_asyncapi::ID,
        needs_docs: true,
        run: events_asyncapi::run,
    },
    CheckDef {
        id: screens_wireframes::ID,
        needs_docs: true,
        run: screens_wireframes::run,
    },
    CheckDef {
        id: open_questions::ID,
        needs_docs: true,
        run: open_questions::run,
    },
    CheckDef {
        id: layer_status::ID,
        needs_docs: true,
        run: layer_status::run,
    },
];

/// Result of all checks on a project.
#[derive(Debug, Clone)]
pub struct Report {
    /// Element counters; `None` when the project has no `docs/` folder.
    pub stats: Option<Stats>,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn count(&self, severity: crate::core::Severity) -> usize {
        self.findings.iter().filter(|f| f.severity == severity).count()
    }
}

/// Runs every check on the project.
pub fn run_all(project: &Project) -> Report {
    let has_docs = project.has_docs();
    let findings = ALL
        .iter()
        .filter(|c| has_docs || !c.needs_docs)
        .flat_map(|c| (c.run)(project))
        .collect();
    Report {
        stats: has_docs.then(|| Stats::compute(project)),
        findings,
    }
}
