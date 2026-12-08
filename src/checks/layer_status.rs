//! Lists the layers of `cyanoplan.json` that are not validated yet.

use serde_json::Value;

use super::Context;
use crate::core::Finding;
use crate::i18n::Message;

pub const ID: &str = "layer-status";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    let Some(layers) = ctx.config.raw.get("layers").and_then(Value::as_object) else {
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
    vec![Finding::new(ID, Message::LayersNotValidated { layers: pending })]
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
    use crate::checks::test_support::TestProject;
    use crate::core::stats::CONFIG_FILE;

    #[test]
    fn all_validated_or_no_config_pass() {
        let t = TestProject::new(&[(CONFIG_FILE, r#"{"layers": {"00-vision": "validated"}}"#)]);
        assert!(t.run(run).is_empty());
        let t = TestProject::new(&[("docs/a.md", "")]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn lists_pending_layers_in_file_order() {
        let t = TestProject::new(&[(
            CONFIG_FILE,
            r#"{"layers": {"07-ux-ui": "draft", "00-vision": "validated", "01-domaine": 3, "02-x": "review"}}"#,
        )]);
        assert_eq!(
            t.texts(run),
            ["Couches non validées : 07-ux-ui (draft), 01-domaine (3), 02-x (review)"]
        );
    }
}
