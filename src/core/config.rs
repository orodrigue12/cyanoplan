//! `cyanoplan.json`: layer statuses and per-check severities.
//!
//! ```json
//! { "checks": { "forbidden-term": "warning", "enf-without-adr": "off" } }
//! ```

use serde_json::Value;

use super::finding::Severity;
use super::project::Project;
use super::stats::CONFIG_FILE;

/// Content of `cyanoplan.json`. A missing file behaves like `{}`.
#[derive(Debug, Clone, Default)]
pub struct Config {
    /// Parsed document (`Null` if missing or invalid).
    pub raw: Value,
    /// Parser message when the file is not valid JSON.
    pub error: Option<String>,
}

impl Config {
    pub fn load(project: &Project) -> Self {
        let text = project.read(CONFIG_FILE);
        Self::parse(if text.is_empty() { "{}" } else { &text })
    }

    pub fn parse(text: &str) -> Self {
        match serde_json::from_str::<Value>(text) {
            Ok(Value::Null) => Self {
                raw: Value::Null,
                error: Some("null".to_string()),
            },
            Ok(raw) => Self { raw, error: None },
            Err(e) => Self {
                raw: Value::Null,
                error: Some(e.to_string()),
            },
        }
    }

    /// Entries of the `checks` object, as written.
    pub fn check_levels(&self) -> Vec<(String, Value)> {
        self.raw
            .get("checks")
            .and_then(Value::as_object)
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default()
    }

    /// Layers declared in `layers`, in their order; `None` when the project
    /// does not declare any (then every layer is active).
    pub fn layers(&self) -> Option<Vec<String>> {
        self.raw
            .get("layers")
            .and_then(Value::as_object)
            .map(|m| m.keys().cloned().collect())
    }

    /// Whether the layer folder (`07-ux-ui`) is part of the project. Only
    /// projects created with a profile (v0.4.0 and later, `"profile"` key)
    /// leave layers out; for older ones every layer stays required.
    pub fn has_layer(&self, layer: &str) -> bool {
        if self.raw.get("profile").is_none() {
            return true;
        }
        self.layers().is_none_or(|l| l.iter().any(|x| x == layer))
    }

    /// Status of a layer (`draft`, `review`, `validated`…), if declared.
    pub fn layer_status(&self, layer: &str) -> Option<String> {
        self.raw.get("layers")?.get(layer)?.as_str().map(str::to_string)
    }

    /// Project profile (`web`, `api`…); `web` when not declared.
    pub fn profile(&self) -> String {
        self.raw
            .get("profile")
            .and_then(Value::as_str)
            .unwrap_or("web")
            .to_string()
    }

    /// Severity configured for a check: `None` if not configured or invalid,
    /// `Some(None)` if turned `off`.
    pub fn level(&self, check: &str) -> Option<Option<Severity>> {
        self.raw
            .get("checks")?
            .get(check)?
            .as_str()
            .and_then(Severity::parse_level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        let c = Config::parse(r#"{"checks": {"a": "off", "b": "error", "c": "loud", "d": 3}}"#);
        assert_eq!(c.level("a"), Some(None));
        assert_eq!(c.level("b"), Some(Some(Severity::Error)));
        assert_eq!(c.level("c"), None);
        assert_eq!(c.level("d"), None);
        assert_eq!(c.level("z"), None);
        assert_eq!(c.check_levels().len(), 4);
    }

    #[test]
    fn invalid_or_null() {
        assert!(Config::parse("{bad").error.is_some());
        assert_eq!(Config::parse("null").error.as_deref(), Some("null"));
        assert!(Config::parse("{}").error.is_none());
    }

    #[test]
    fn layers_and_profile() {
        let c = Config::parse(r#"{"profile": "api", "layers": {"00-vision": "validated", "06-api": "draft"}}"#);
        assert_eq!(c.layers().unwrap(), ["00-vision", "06-api"]);
        assert!(c.has_layer("06-api") && !c.has_layer("07-ux-ui"));
        assert_eq!(c.layer_status("00-vision").as_deref(), Some("validated"));
        assert_eq!(c.profile(), "api");
        let empty = Config::parse("{}");
        assert!(empty.has_layer("07-ux-ui"));
        let legacy = Config::parse(r#"{"layers": {"00-vision": "validated"}}"#);
        assert!(legacy.has_layer("07-ux-ui"), "without a profile, nothing is left out");
        assert_eq!(empty.profile(), "web");
    }
}
