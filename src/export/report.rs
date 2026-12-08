//! The `check` report as JSON or as SARIF 2.1.0 (GitHub code scanning).

use serde_json::{Value, json};

use crate::checks::{ALL, Report};
use crate::core::Severity;
use crate::core::stats::CONFIG_FILE;
use crate::i18n::Catalog;

const INFORMATION_URI: &str = "https://github.com/orodrigue12/cyanoplan";

/// Report as plain JSON.
pub fn to_json(report: &Report, cat: &dyn Catalog) -> Value {
    let findings: Vec<Value> = report
        .findings
        .iter()
        .map(|f| {
            json!({
                "check": f.check,
                "severity": f.severity.code(),
                "message": cat.message(&f.message),
                "file": f.location.as_ref().map(|l| l.file.clone()),
                "line": f.location.as_ref().map(|l| l.line),
            })
        })
        .collect();
    json!({
        "tool": "cyanoplan",
        "version": crate::VERSION,
        "stats": report.stats.map(|s| json!({
            "rules": s.rules,
            "useCases": s.use_cases,
            "events": s.events,
            "screens": s.screens,
        })),
        "summary": {
            "errors": report.count(Severity::Error),
            "warnings": report.count(Severity::Warning),
            "infos": report.count(Severity::Info),
        },
        "findings": findings,
    })
}

fn sarif_level(s: Severity) -> &'static str {
    match s {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Info => "note",
    }
}

/// Report as SARIF 2.1.0. Paths are relative to the project root; findings
/// without a precise place point to `cyanoplan.json`.
pub fn to_sarif(report: &Report, cat: &dyn Catalog) -> Value {
    let rules: Vec<Value> = ALL
        .iter()
        .map(|c| {
            json!({
                "id": c.id,
                "shortDescription": { "text": cat.check_description(c.id) },
                "defaultConfiguration": { "level": sarif_level(c.default) },
            })
        })
        .collect();
    let results: Vec<Value> = report
        .findings
        .iter()
        .map(|f| {
            let (file, line) = f
                .location
                .as_ref()
                .map_or((CONFIG_FILE, 1), |l| (l.file.as_str(), l.line));
            json!({
                "ruleId": f.check,
                "ruleIndex": ALL.iter().position(|c| c.id == f.check),
                "level": sarif_level(f.severity),
                "message": { "text": cat.message(&f.message) },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": file, "uriBaseId": "%SRCROOT%" },
                        "region": { "startLine": line },
                    }
                }],
            })
        })
        .collect();
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "cyanoplan",
                    "version": crate::VERSION,
                    "informationUri": INFORMATION_URI,
                    "rules": rules,
                }
            },
            "results": results,
        }],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Finding, Stats};
    use crate::i18n::{French, Message};
    use crate::model::Location;

    fn report() -> Report {
        let mut a = Finding::new("duplicate-id", Message::MatrixOutdated).at(Location::new("docs/a.md", 3));
        a.severity = Severity::Error;
        let b = Finding::new("open-questions", Message::OpenQuestions { count: 2 });
        Report {
            stats: Some(Stats {
                rules: 1,
                use_cases: 2,
                events: 3,
                screens: 4,
            }),
            findings: vec![a, b],
        }
    }

    #[test]
    fn json_report() {
        let v = to_json(&report(), &French);
        assert_eq!(v["summary"]["errors"], 1);
        assert_eq!(v["summary"]["infos"], 1);
        assert_eq!(v["stats"]["useCases"], 2);
        assert_eq!(v["findings"][0]["file"], "docs/a.md");
        assert_eq!(v["findings"][1]["line"], Value::Null);
        assert_eq!(v["findings"][1]["message"], "2 question(s) ouverte(s) à résoudre");
    }

    #[test]
    fn sarif_report() {
        let v = to_sarif(&report(), &French);
        assert_eq!(v["version"], "2.1.0");
        let run = &v["runs"][0];
        assert_eq!(run["tool"]["driver"]["rules"].as_array().unwrap().len(), ALL.len());
        assert_eq!(run["results"][0]["level"], "error");
        assert_eq!(run["results"][0]["ruleId"], "duplicate-id");
        let loc = &run["results"][0]["locations"][0]["physicalLocation"];
        assert_eq!(loc["artifactLocation"]["uri"], "docs/a.md");
        assert_eq!(loc["region"]["startLine"], 3);
        assert_eq!(run["results"][1]["level"], "note");
        assert_eq!(
            run["results"][1]["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
            "cyanoplan.json"
        );
    }
}
