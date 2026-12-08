//! OpenAPI and AsyncAPI (YAML): identifiers in `title`, `summary`,
//! `description`, `name` and `operationId`. An OpenAPI operation exposes the
//! use cases and rules it mentions; an AsyncAPI message publishes its event.
//! Schemas with a `status` enumeration give status sets.

use serde_yaml_ng::Value;

use super::{Sink, line_of, text};
use crate::core::DocFile;
use crate::core::ids::scan;
use crate::model::{Format, LinkKind, Model, Operation};

const TEXT_KEYS: &[&str] = &["title", "summary", "description", "name", "operationId"];
const METHODS: &[&str] = &["get", "put", "post", "delete", "options", "head", "patch", "trace"];

pub fn extract(file: &DocFile, model: &mut Model) -> Format {
    let Ok(root) = serde_yaml_ng::from_str::<Value>(&file.text) else {
        return text::extract(file, model, LinkKind::References);
    };
    let (format, kind) = if root.get("openapi").is_some() {
        (Format::OpenApi, LinkKind::Exposes)
    } else if root.get("asyncapi").is_some() {
        (Format::AsyncApi, LinkKind::Publishes)
    } else {
        return text::extract(file, model, LinkKind::References);
    };

    let mut sink = Sink::new(model, &file.rel);
    let node = sink.file_node();
    let mut texts = Vec::new();
    collect_texts(&root, &mut texts);
    for t in texts {
        for id in scan(&t) {
            let line = line_of(&file.text, &id);
            sink.link(&node, &id, kind, line);
        }
    }

    if format == Format::OpenApi {
        operations(&root, &file.text, &mut sink);
    }
    if let Some(schemas) = root
        .get("components")
        .and_then(|c| c.get("schemas"))
        .and_then(Value::as_mapping)
    {
        for (name, schema) in schemas {
            let Some(name) = name.as_str() else { continue };
            if let Some(values) = enum_of(schema) {
                sink.push_enum(name, values, line_of(&file.text, &format!("{name}:")), format);
            }
            if let Some(values) = schema.get("properties").and_then(|p| p.get("status")).and_then(enum_of) {
                sink.push_enum(
                    &format!("{name}Status"),
                    values,
                    line_of(&file.text, &format!("{name}:")),
                    format,
                );
            }
        }
    }
    format
}

fn collect_texts(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Mapping(m) => {
            for (k, val) in m {
                if let (Some(k), Some(s)) = (k.as_str(), val.as_str()) {
                    if TEXT_KEYS.contains(&k) {
                        out.push(s.to_string());
                    }
                }
                collect_texts(val, out);
            }
        }
        Value::Sequence(items) => items.iter().for_each(|i| collect_texts(i, out)),
        Value::Tagged(t) => collect_texts(&t.value, out),
        _ => {}
    }
}

fn operations(root: &Value, text: &str, sink: &mut Sink<'_>) {
    let Some(paths) = root.get("paths").and_then(Value::as_mapping) else {
        return;
    };
    for item in paths.values() {
        let Some(item) = item.as_mapping() else { continue };
        for (method, op) in item {
            if !method.as_str().is_some_and(|m| METHODS.contains(&m)) {
                continue;
            }
            let Some(id) = op.get("operationId").and_then(Value::as_str) else {
                continue;
            };
            let mut mentions = Vec::new();
            for key in ["summary", "description"] {
                if let Some(s) = op.get(key).and_then(Value::as_str) {
                    mentions.extend(scan(s));
                }
            }
            let location = sink.loc(line_of(text, &format!("operationId: {id}")));
            sink.model.operations.push(Operation {
                id: id.to_string(),
                mentions,
                location,
            });
        }
    }
}

fn enum_of(schema: &Value) -> Option<Vec<String>> {
    let values: Vec<String> = schema
        .get("enum")?
        .as_sequence()?
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    (!values.is_empty()).then_some(values)
}

#[cfg(test)]
mod tests {
    use crate::extract::test_support::{links, run};
    use crate::model::Format;

    const OPENAPI: &str = "openapi: 3.1.0\ninfo:\n  title: API\n  description: Réf. UC-001\npaths:\n  /orders:\n    post:\n      operationId: submitOrder\n      summary: Soumettre (UC-001, RG-002)\n      responses:\n        '422':\n          description: x\n    parameters: []\ncomponents:\n  schemas:\n    Order:\n      properties:\n        status:\n          type: string\n          enum: [SUBMITTED, ACCEPTED]\n        rule:\n          examples: [RG-009]\n";

    #[test]
    fn openapi_operations_expose_use_cases() {
        let (m, f) = run("docs/06-api/openapi.yaml", OPENAPI);
        assert_eq!(f, Format::OpenApi);
        assert_eq!(links(&m), ["file -exposes-> UC-001 @4", "file -exposes-> RG-002 @9"]);
        assert_eq!(m.operations.len(), 1);
        assert_eq!(m.operations[0].id, "submitOrder");
        assert_eq!(m.operations[0].mentions, ["UC-001", "RG-002"]);
        assert_eq!(m.operations[0].location.line, 8);
        assert_eq!(m.enums[0].name, "OrderStatus");
        assert_eq!(m.enums[0].values, ["SUBMITTED", "ACCEPTED"]);
    }

    #[test]
    fn asyncapi_messages_publish_events() {
        let text = "asyncapi: 3.0.0\ninfo:\n  title: Bus\ncomponents:\n  messages:\n    OrderSubmitted:\n      title: EVT-001 Commande soumise\n";
        let (m, f) = run("docs/06-api/asyncapi.yaml", text);
        assert_eq!(f, Format::AsyncApi);
        assert_eq!(links(&m), ["file -publishes-> EVT-001 @7"]);
    }

    #[test]
    fn other_yaml_is_plain_text() {
        let (m, f) = run("docs/x.yaml", "a: RG-001\n");
        assert_eq!(f, Format::Text);
        assert_eq!(links(&m), ["file -references-> RG-001 @1"]);
    }
}
