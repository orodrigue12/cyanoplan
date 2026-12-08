//! Progress of the design: `cyanoplan status` and `cyanoplan validate`.
//!
//! A layer is a folder of `docs/` declared in `cyanoplan.json` (`layers`).
//! Validating a layer follows the design order of `AGENTS.md`: no error may
//! remain in it, warnings must be fixed (or explicitly accepted with
//! `--force`), and the layers before it must already be validated.

use std::sync::LazyLock;

use regex::Regex;

use crate::checks::{Context, run_with};
use crate::checks::{
    enf_without_adr, required_files, rule_without_spec, screen_without_wireframe, usecase_without_behavior,
    usecase_without_screen,
};
use crate::core::{Config, Finding, Project, Severity};
use crate::i18n::Message;
use crate::model::{ElementType, Model};

/// Status values, from the least to the most advanced.
pub const STATUSES: [&str; 3] = ["draft", "review", "validated"];

/// Layers of a project without `layers` in its configuration.
pub const DEFAULT_LAYERS: [&str; 8] = [
    "00-vision",
    "01-domaine",
    "02-regles-metier",
    "03-uml",
    "04-architecture",
    "05-donnees",
    "06-api",
    "07-ux-ui",
];

/// One line of `cyanoplan status`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerReport {
    pub layer: String,
    pub status: Option<String>,
    pub elements: usize,
    pub errors: usize,
    pub warnings: usize,
}

/// `(covered, total)` pairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Coverage {
    pub rules_specified: (usize, usize),
    pub use_cases_with_behavior: (usize, usize),
    pub use_cases_with_screen: (usize, usize),
    pub screens_with_wireframe: (usize, usize),
    pub nfr_with_adr: (usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusReport {
    pub profile: String,
    pub layers: Vec<LayerReport>,
    /// Errors and warnings that belong to no layer (configuration…).
    pub global_errors: usize,
    pub global_warnings: usize,
    pub coverage: Coverage,
}

impl StatusReport {
    /// First layer that is not validated yet.
    pub fn next_to_validate(&self) -> Option<&LayerReport> {
        self.layers.iter().find(|l| l.status.as_deref() != Some("validated"))
    }
}

/// Layer a finding belongs to, from its location (or, for a missing file,
/// from the file's path).
pub fn finding_layer(f: &Finding) -> Option<String> {
    let path = match (&f.location, &f.message) {
        (Some(loc), _) => loc.file.clone(),
        (None, Message::MissingFile { path }) => path.clone(),
        _ => return None,
    };
    required_files::layer_of(&path).map(str::to_string)
}

/// Layers of the project, in order.
pub fn layers(config: &Config) -> Vec<String> {
    config
        .layers()
        .unwrap_or_else(|| DEFAULT_LAYERS.iter().map(|s| (*s).to_string()).collect())
}

fn count(findings: &[Finding], check: &str) -> usize {
    findings.iter().filter(|f| f.check == check).count()
}

fn coverage(project: &Project, model: &Model, config: &Config) -> Coverage {
    // Coverage does not depend on the configured severities: run the
    // underlying checks directly.
    let ctx = Context { project, model, config };
    let total = |t: ElementType| model.elements_of(t).len();
    let pair = |t: ElementType, missing: usize| {
        let n = total(t);
        (n.saturating_sub(missing), n)
    };
    let rules = rule_without_spec::run(&ctx);
    let behavior = usecase_without_behavior::run(&ctx);
    let screen = usecase_without_screen::run(&ctx);
    let enf = enf_without_adr::run(&ctx);
    let wireframes: usize = screen_without_wireframe::run(&ctx)
        .iter()
        .map(|f| match &f.message {
            Message::ScreensWithoutWireframe { screens } => screens.len(),
            _ => 0,
        })
        .sum();
    Coverage {
        rules_specified: pair(ElementType::Rule, count(&rules, rule_without_spec::ID)),
        use_cases_with_behavior: pair(ElementType::UseCase, count(&behavior, usecase_without_behavior::ID)),
        use_cases_with_screen: if config.has_layer("07-ux-ui") {
            pair(ElementType::UseCase, count(&screen, usecase_without_screen::ID))
        } else {
            (0, 0)
        },
        screens_with_wireframe: pair(ElementType::Screen, wireframes),
        nfr_with_adr: pair(ElementType::NonFunctional, count(&enf, enf_without_adr::ID)),
    }
}

/// Builds the status of every layer.
pub fn status(project: &Project, model: &Model, config: &Config) -> StatusReport {
    let report = run_with(project, model, config);
    let mut layers: Vec<LayerReport> = layers(config)
        .into_iter()
        .map(|layer| LayerReport {
            status: config.layer_status(&layer),
            elements: model.elements().iter().filter(|e| e.kind.layer() == layer).count(),
            errors: 0,
            warnings: 0,
            layer,
        })
        .collect();
    let (mut global_errors, mut global_warnings) = (0, 0);
    for f in &report.findings {
        let slot = finding_layer(f).and_then(|l| layers.iter_mut().find(|x| x.layer == l));
        match (slot, f.severity) {
            (Some(l), Severity::Error) => l.errors += 1,
            (Some(l), Severity::Warning) => l.warnings += 1,
            (None, Severity::Error) => global_errors += 1,
            (None, Severity::Warning) => global_warnings += 1,
            _ => {}
        }
    }
    StatusReport {
        profile: config.profile(),
        layers,
        global_errors,
        global_warnings,
        coverage: coverage(project, model, config),
    }
}

/// Finds a layer from what the user typed: `02`, `regles`, `02-regles-metier`, `ux`.
pub fn resolve_layer(layers: &[String], input: &str) -> Option<String> {
    let wanted = crate::core::fs::slugify(input).replace('_', "-");
    if wanted.is_empty() {
        return None;
    }
    let matches: Vec<&String> = layers
        .iter()
        .filter(|l| {
            let (num, name) = l.split_once('-').unwrap_or((l.as_str(), ""));
            **l == wanted || num == wanted || name.starts_with(&wanted) || l.starts_with(&format!("{wanted}-"))
        })
        .collect();
    match matches.as_slice() {
        [one] => Some((*one).clone()),
        _ => layers.iter().find(|l| **l == wanted).cloned(),
    }
}

/// Why a layer cannot change status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidateError {
    NoConfig,
    InvalidConfig(String),
    UnknownLayer {
        input: String,
        layers: Vec<String>,
    },
    UnknownStatus(String),
    /// The layer still has errors (never overridable).
    Errors {
        layer: String,
        errors: usize,
    },
    /// The layer still has warnings (`--force` accepts them).
    Warnings {
        layer: String,
        warnings: usize,
    },
    /// Earlier layers are not validated (`--force` accepts it).
    PreviousLayers {
        layer: String,
        pending: Vec<String>,
    },
}

/// Outcome of `validate`: the new configuration text and what changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validation {
    pub layer: String,
    pub from: Option<String>,
    pub to: String,
    pub config_text: String,
    /// Warnings accepted with `--force`.
    pub accepted_warnings: usize,
}

static LAYER_VALUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"("(?P<key>[^"\\]+)"\s*:\s*)"(?P<value>[^"\\]*)""#).expect("valid regex"));

/// Replaces the status of `layer` in the text of `cyanoplan.json`, keeping
/// the rest of the file (formatting, order, other keys) unchanged.
pub fn set_layer_status(text: &str, layer: &str, status: &str) -> Option<String> {
    let layers_at = text.find("\"layers\"")?;
    let m = LAYER_VALUE
        .captures_iter(&text[layers_at..])
        .find(|c| &c["key"] == layer)?;
    let value = m.name("value")?;
    let (start, end) = (layers_at + value.start(), layers_at + value.end());
    Some(format!("{}{status}{}", &text[..start], &text[end..]))
}

/// Plans the change of status of a layer; nothing is written.
pub fn validate(
    project: &Project,
    model: &Model,
    input: &str,
    to: &str,
    force: bool,
) -> Result<Validation, ValidateError> {
    let text = project.read(crate::core::stats::CONFIG_FILE);
    if text.trim().is_empty() {
        return Err(ValidateError::NoConfig);
    }
    let config = Config::parse(&text);
    if let Some(e) = config.error.clone() {
        return Err(ValidateError::InvalidConfig(e));
    }
    if !STATUSES.contains(&to) {
        return Err(ValidateError::UnknownStatus(to.to_string()));
    }
    let all = config.layers().unwrap_or_default();
    let layer = resolve_layer(&all, input).ok_or_else(|| ValidateError::UnknownLayer {
        input: input.to_string(),
        layers: all.clone(),
    })?;
    let mut accepted_warnings = 0;
    if to == "validated" {
        let report = status(project, model, &config);
        let line = report
            .layers
            .iter()
            .find(|l| l.layer == layer)
            .expect("layer comes from the configuration");
        if line.errors > 0 {
            return Err(ValidateError::Errors {
                layer,
                errors: line.errors,
            });
        }
        let pending: Vec<String> = report
            .layers
            .iter()
            .take_while(|l| l.layer != layer)
            .filter(|l| l.status.as_deref() != Some("validated"))
            .map(|l| l.layer.clone())
            .collect();
        if !force && !pending.is_empty() {
            return Err(ValidateError::PreviousLayers { layer, pending });
        }
        if line.warnings > 0 && !force {
            return Err(ValidateError::Warnings {
                layer,
                warnings: line.warnings,
            });
        }
        accepted_warnings = line.warnings;
    }
    let config_text =
        set_layer_status(&text, &layer, to).ok_or_else(|| ValidateError::InvalidConfig("layers".to_string()))?;
    Ok(Validation {
        from: config.layer_status(&layer),
        layer,
        to: to.to_string(),
        config_text,
        accepted_warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::core::stats::CONFIG_FILE;
    use crate::extract::extract;

    const CONFIG: &str = "{\n  \"project\": \"X\",\n  \"layers\": {\n    \"00-vision\": \"draft\",\n    \"01-domaine\": \"validated\",\n    \"02-regles-metier\": \"draft\",\n    \"07-ux-ui\": \"draft\"\n  },\n  \"statusValues\": [\"draft\", \"review\", \"validated\"]\n}\n";

    fn run(t: &TestProject, layer: &str, to: &str, force: bool) -> Result<Validation, ValidateError> {
        let p = t.load();
        validate(&p, &extract(&p), layer, to, force)
    }

    /// The `web` example with the given layers already validated.
    fn example(validated: &[&str], changes: &[(&str, Option<&str>)]) -> TestProject {
        let t = TestProject::from_profile("web", changes);
        let path = t.dir.path().join(CONFIG_FILE);
        let mut text = std::fs::read_to_string(&path).unwrap();
        for l in validated {
            text = set_layer_status(&text, l, "validated").unwrap();
        }
        std::fs::write(path, text).unwrap();
        t
    }

    #[test]
    fn layer_names_are_forgiving() {
        let layers: Vec<String> = DEFAULT_LAYERS.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(resolve_layer(&layers, "02").as_deref(), Some("02-regles-metier"));
        assert_eq!(resolve_layer(&layers, "règles").as_deref(), Some("02-regles-metier"));
        assert_eq!(resolve_layer(&layers, "ux").as_deref(), Some("07-ux-ui"));
        assert_eq!(resolve_layer(&layers, "05-donnees").as_deref(), Some("05-donnees"));
        assert_eq!(resolve_layer(&layers, "0"), None, "ambiguous");
        assert_eq!(resolve_layer(&layers, "nope"), None);
    }

    #[test]
    fn status_is_replaced_in_place() {
        let new = set_layer_status(CONFIG, "02-regles-metier", "review").unwrap();
        assert_eq!(
            new,
            CONFIG.replace("\"02-regles-metier\": \"draft\"", "\"02-regles-metier\": \"review\"")
        );
        assert_eq!(set_layer_status(CONFIG, "99", "review"), None);
        assert_eq!(set_layer_status("{\"project\": \"00-vision\"}", "00-vision", "x"), None);
    }

    #[test]
    fn validation_follows_the_design_order() {
        let t = example(&[], &[]);
        let v = run(&t, "vision", "validated", false).unwrap();
        assert_eq!(
            (v.layer.as_str(), v.from.as_deref(), v.to.as_str()),
            ("00-vision", Some("draft"), "validated")
        );
        assert!(v.config_text.contains("\"00-vision\": \"validated\""));

        assert_eq!(
            run(&t, "02", "validated", false),
            Err(ValidateError::PreviousLayers {
                layer: "02-regles-metier".into(),
                pending: vec!["00-vision".into(), "01-domaine".into()]
            })
        );
        assert!(run(&t, "02", "validated", true).is_ok(), "--force accepts the order");
        assert!(run(&t, "02", "review", false).is_ok(), "review is not gated");
        assert_eq!(
            run(&t, "02", "fini", false),
            Err(ValidateError::UnknownStatus("fini".into()))
        );
        assert!(matches!(
            run(&t, "zz", "validated", false),
            Err(ValidateError::UnknownLayer { .. })
        ));
        assert_eq!(
            run(&TestProject::new(&[]), "00", "validated", false),
            Err(ValidateError::NoConfig)
        );
    }

    #[test]
    fn errors_block_and_warnings_need_force() {
        let features = "docs/02-regles-metier/features/commande.feature";
        let original = TestProject::from_profile("web", &[]);
        let text = std::fs::read_to_string(original.dir.path().join(features)).unwrap();
        // RG-001 loses its scenario: one warning in 02-regles-metier.
        let without = text.replace("@RG-001\n", "");
        let t = example(&["00-vision", "01-domaine"], &[(features, Some(&without))]);
        assert_eq!(
            run(&t, "02", "validated", false),
            Err(ValidateError::Warnings {
                layer: "02-regles-metier".into(),
                warnings: 1
            })
        );
        assert_eq!(run(&t, "02", "validated", true).unwrap().accepted_warnings, 1);

        let broken = format!("{text}\n  @RG-099\n  Scénario: x\n");
        let t = example(&["00-vision", "01-domaine"], &[(features, Some(&broken))]);
        assert!(matches!(
            run(&t, "02", "validated", true),
            Err(ValidateError::Errors { errors: 1, .. })
        ));
    }

    #[test]
    fn status_counts_per_layer() {
        let t = example(&["00-vision"], &[]);
        let p = t.load();
        let config = Config::load(&p);
        let s = status(&p, &extract(&p), &config);
        assert_eq!(s.profile, "web");
        assert_eq!((s.global_errors, s.global_warnings), (0, 0));
        assert!(s.layers.iter().all(|l| l.errors == 0 && l.warnings == 0));
        let rules = s.layers.iter().find(|l| l.layer == "02-regles-metier").unwrap();
        assert_eq!(rules.elements, 7);
        assert_eq!(s.coverage.rules_specified, (7, 7));
        assert_eq!(s.coverage.screens_with_wireframe, (2, 5));
        assert_eq!(s.next_to_validate().unwrap().layer, "01-domaine");
    }

    #[test]
    fn api_profile_has_no_screen_coverage() {
        let t = TestProject::from_profile("api", &[]);
        let p = t.load();
        let s = status(&p, &extract(&p), &Config::load(&p));
        assert_eq!(s.layers.len(), 7);
        assert_eq!(s.coverage.use_cases_with_screen, (0, 0));
        assert_eq!(s.profile, "api");
    }
}
