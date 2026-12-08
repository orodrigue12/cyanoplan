//! Design checks run by `cyanoplan check`, one rule per file. Each check
//! has a default severity that `cyanoplan.json` can change or turn `off`.

use crate::core::{Config, Finding, Project, Severity, Stats};
use crate::extract::extract;
use crate::model::Model;

pub mod config;
pub mod duplicate_id;
pub mod enf_without_adr;
pub mod event_not_modeled;
pub mod forbidden_term;
pub mod layer_status;
pub mod matrix_outdated;
pub mod not_in_matrix;
pub mod open_questions;
pub mod required_files;
pub mod rule_without_spec;
pub mod screen_without_wireframe;
pub mod status_mismatch;
pub mod template_vars;
pub mod unknown_reference;
pub mod usecase_without_behavior;
pub mod usecase_without_screen;
pub mod usecase_without_sheet;

#[cfg(test)]
pub(crate) mod test_support;

/// What a check can look at.
pub struct Context<'a> {
    pub project: &'a Project,
    pub model: &'a Model,
    pub config: &'a Config,
}

/// A check: identifier, default severity and the function that runs it.
pub struct CheckDef {
    pub id: &'static str,
    pub default: Severity,
    /// The check only makes sense when the project has a `docs/` folder.
    pub needs_docs: bool,
    pub run: fn(&Context<'_>) -> Vec<Finding>,
}

const fn def(id: &'static str, default: Severity, run: fn(&Context<'_>) -> Vec<Finding>) -> CheckDef {
    CheckDef {
        id,
        default,
        needs_docs: true,
        run,
    }
}

use Severity::{Error, Info, Warning};

/// Every check, in the order their findings are reported.
pub const ALL: &[CheckDef] = &[
    CheckDef {
        id: required_files::ID,
        default: Error,
        needs_docs: false,
        run: required_files::run,
    },
    def(template_vars::ID, Error, template_vars::run),
    def(duplicate_id::ID, Error, duplicate_id::run),
    def(unknown_reference::ID, Error, unknown_reference::run),
    def(rule_without_spec::ID, Warning, rule_without_spec::run),
    def(usecase_without_sheet::ID, Warning, usecase_without_sheet::run),
    def(usecase_without_behavior::ID, Warning, usecase_without_behavior::run),
    def(usecase_without_screen::ID, Warning, usecase_without_screen::run),
    def(event_not_modeled::ID, Warning, event_not_modeled::run),
    def(status_mismatch::ID, Warning, status_mismatch::run),
    def(forbidden_term::ID, Warning, forbidden_term::run),
    def(enf_without_adr::ID, Warning, enf_without_adr::run),
    def(not_in_matrix::ID, Warning, not_in_matrix::run),
    def(matrix_outdated::ID, Warning, matrix_outdated::run),
    def(screen_without_wireframe::ID, Info, screen_without_wireframe::run),
    def(open_questions::ID, Info, open_questions::run),
    def(layer_status::ID, Info, layer_status::run),
    def(config::ID, Error, config::run),
];

/// Result of all checks on a project.
#[derive(Debug, Clone)]
pub struct Report {
    /// Element counters; `None` when the project has no `docs/` folder.
    pub stats: Option<Stats>,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn count(&self, severity: Severity) -> usize {
        self.findings.iter().filter(|f| f.severity == severity).count()
    }
}

/// Runs every check on the project.
pub fn run_all(project: &Project) -> Report {
    let model = extract(project);
    let config = Config::load(project);
    run_with(project, &model, &config)
}

/// Runs every check with an already built model.
pub fn run_with(project: &Project, model: &Model, config: &Config) -> Report {
    let ctx = Context { project, model, config };
    let has_docs = project.has_docs();
    let mut findings = Vec::new();
    for check in ALL.iter().filter(|c| has_docs || !c.needs_docs) {
        // The configuration check itself cannot be turned off.
        let level = if check.id == config::ID {
            None
        } else {
            config.level(check.id)
        };
        let Some(severity) = level.unwrap_or(Some(check.default)) else {
            continue;
        };
        findings.extend((check.run)(&ctx).into_iter().map(|mut f| {
            f.severity = severity;
            f
        }));
    }
    Report {
        stats: has_docs.then(|| Stats::compute(model)),
        findings,
    }
}

/// Identifiers of every check.
pub fn ids() -> impl Iterator<Item = &'static str> {
    ALL.iter().map(|c| c.id)
}
