//! JSON Schema: identifiers in `title` and `description`; a `status`
//! property with an `enum` gives the status set of the schema's `title`.
//! Other JSON files (design tokens…) are scanned as plain text.

use serde_json::Value;

use super::{Sink, line_of, text};
use crate::core::DocFile;
use crate::core::ids::scan;
use crate::model::{Format, LinkKind, Model};

pub fn extract(file: &DocFile, model: &mut Model) -> Format {
    let parsed = serde_json::from_str::<Value>(&file.text).ok();
    let Some(root) = parsed.filter(|v| v.get("$schema").is_some() || file.rel.ends_with(".schema.json")) else {
        return text::extract(file, model, LinkKind::References);
    };
    let mut sink = Sink::new(model, &file.rel);
    let node = sink.file_node();
    walk(&root, &file.text, &mut sink, &node);
    Format::JsonSchema
}

fn walk(v: &Value, text: &str, sink: &mut Sink<'_>, node: &crate::model::Node) {
    match v {
        Value::Object(map) => {
            for key in ["title", "description"] {
                if let Some(s) = map.get(key).and_then(Value::as_str) {
                    for id in scan(s) {
                        sink.link(node, &id, LinkKind::References, line_of(text, &id));
                    }
                }
            }
            let status = map
                .get("properties")
                .and_then(|p| p.get("status"))
                .and_then(|s| s.get("enum"));
            if let (Some(title), Some(Value::Array(values))) = (map.get("title").and_then(Value::as_str), status) {
                let values = values.iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
                let line = line_of(text, "\"status\"");
                sink.push_enum(&format!("{title}Status"), values, line, Format::JsonSchema);
            }
            map.values().for_each(|child| walk(child, text, sink, node));
        }
        Value::Array(items) => items.iter().for_each(|i| walk(i, text, sink, node)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::extract::test_support::{links, run};
    use crate::model::Format;

    #[test]
    fn schema_descriptions_and_status() {
        let text = "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Order\",\n  \"description\": \"ENT-001 Commande\",\n  \"properties\": {\n    \"status\": { \"enum\": [\"SUBMITTED\", \"READY\"] },\n    \"q\": { \"description\": \"RG-001\" }\n  }\n}\n";
        let (m, f) = run("docs/05-donnees/schemas/order.schema.json", text);
        assert_eq!(f, Format::JsonSchema);
        assert_eq!(
            links(&m),
            ["file -references-> ENT-001 @4", "file -references-> RG-001 @7"]
        );
        assert_eq!(m.enums[0].name, "OrderStatus");
        assert_eq!(m.enums[0].values, ["SUBMITTED", "READY"]);
        assert_eq!(m.enums[0].location.line, 6);
    }

    #[test]
    fn other_json_is_text() {
        let (m, f) = run("docs/07-ux-ui/tokens.json", "{ \"a\": \"ECR-001\" }");
        assert_eq!(f, Format::Text);
        assert_eq!(links(&m).len(), 1);
    }
}
