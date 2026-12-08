//! Reads `cyanoplan.json` and lists the layers that are not validated yet.

use serde_json::Value;

use crate::core::stats::CONFIG_FILE;
use crate::core::{Finding, Project};
use crate::i18n::Message;

pub const ID: &str = "layer-status";

pub fn run(p: &Project) -> Vec<Finding> {
    let text = p.read(CONFIG_FILE);
    let text = if text.is_empty() { "{}" } else { text.as_str() };
    let config: Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => return vec![Finding::error(ID, Message::InvalidConfig { reason: e.to_string() })],
    };
    if config.is_null() {
        return vec![Finding::error(
            ID,
            Message::InvalidConfig {
                reason: "null".to_string(),
            },
        )];
    }
    let Some(layers) = config.get("layers").and_then(Value::as_object) else {
        return Vec::new();
    };
    let pending: Vec<(String, String)> = layers
        .iter()
        .filter(|(_, status)| status.as_str() != Some("validated"))
        .map(|(name, status)| (name.clone(), display(status)))
        .collect();
    if pending.is_empty() {
        return Vec::new();
    }
    vec![Finding::info(ID, Message::LayersNotValidated { layers: pending })]
}

/// Shows a JSON value the way JavaScript template strings did in v0.1.0.
fn display(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(display).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::{TestProject, texts};
    use crate::core::Severity;

    #[test]
    fn all_validated_or_no_config_pass() {
        let t = TestProject::new(&[(CONFIG_FILE, r#"{"layers": {"00-vision": "validated"}}"#)]);
        assert!(run(&t.load()).is_empty());
        let t = TestProject::new(&[("docs/a.md", "")]);
        assert!(run(&t.load()).is_empty());
    }

    #[test]
    fn lists_pending_layers_in_file_order() {
        let t = TestProject::new(&[(
            CONFIG_FILE,
            r#"{"layers": {"07-ux-ui": "draft", "00-vision": "validated", "01-domaine": 3, "02-x": "review"}}"#,
        )]);
        assert_eq!(
            texts(&run(&t.load())),
            ["Couches non validées : 07-ux-ui (draft), 01-domaine (3), 02-x (review)"]
        );
    }

    #[test]
    fn invalid_json_is_an_error() {
        let t = TestProject::new(&[(CONFIG_FILE, "{bad")]);
        let findings = run(&t.load());
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Error);
        assert!(texts(&findings)[0].starts_with("cyanoplan.json invalide : "));
    }
}
