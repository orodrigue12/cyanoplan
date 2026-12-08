//! `cyanoplan.json` is valid JSON and its `checks` section names existing
//! checks with a valid severity.

use super::Context;
use crate::core::stats::CONFIG_FILE;
use crate::core::{Finding, Severity};
use crate::extract::line_of;
use crate::i18n::Message;
use crate::model::Location;

pub const ID: &str = "config";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    if let Some(reason) = &ctx.config.error {
        return vec![
            Finding::new(ID, Message::InvalidConfig { reason: reason.clone() }).at(Location::new(CONFIG_FILE, 1)),
        ];
    }
    let text = ctx.project.read(CONFIG_FILE);
    let mut findings = Vec::new();
    for (check, value) in ctx.config.check_levels() {
        let at = Location::new(CONFIG_FILE, line_of(&text, &format!("\"{check}\"")));
        if !super::ids().any(|id| id == check) {
            findings.push(Finding::new(ID, Message::UnknownCheck { check }).at(at));
        } else if value.as_str().and_then(Severity::parse_level).is_none() {
            let value = value.as_str().map_or_else(|| value.to_string(), str::to_string);
            findings.push(Finding::new(ID, Message::InvalidSeverity { check, value }).at(at));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::checks::{rule_without_spec, run_all};

    #[test]
    fn valid_configuration_passes() {
        let t = TestProject::new(&[(
            CONFIG_FILE,
            r#"{"checks": {"forbidden-term": "off", "duplicate-id": "warning"}}"#,
        )]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn reports_unknown_checks_and_bad_levels() {
        let t = TestProject::new(&[(
            CONFIG_FILE,
            "{\n  \"checks\": {\n    \"nope\": \"off\",\n    \"duplicate-id\": \"loud\"\n  }\n}\n",
        )]);
        let f = t.run(run);
        assert_eq!(
            crate::checks::test_support::texts(&f),
            [
                "Vérification inconnue dans cyanoplan.json : nope",
                "Sévérité invalide pour duplicate-id dans cyanoplan.json : « loud » (attendu : error, warning, info ou off)",
            ]
        );
        assert_eq!(f[1].location.as_ref().unwrap().line, 4);
    }

    #[test]
    fn invalid_json_is_reported() {
        let t = TestProject::new(&[(CONFIG_FILE, "{bad")]);
        assert!(t.texts(run)[0].starts_with("cyanoplan.json invalide : "));
    }

    #[test]
    fn severities_are_applied_by_run_all() {
        let rules = (
            "docs/02-regles-metier/regles.md",
            "| ID | É |\n|---|---|\n| RG-001 | a |\n",
        );
        let count = |config: &str| {
            let t = TestProject::new(&[rules, (CONFIG_FILE, config)]);
            let r = run_all(&t.load());
            r.findings
                .iter()
                .filter(|f| f.check == rule_without_spec::ID)
                .map(|f| f.severity)
                .collect::<Vec<_>>()
        };
        assert_eq!(count("{}"), [Severity::Warning]);
        assert_eq!(
            count(r#"{"checks": {"rule-without-spec": "error"}}"#),
            [Severity::Error]
        );
        assert!(count(r#"{"checks": {"rule-without-spec": "off"}}"#).is_empty());
    }
}
