//! Context Mapper (CML): `// RG-003` and `// EVT-001` comments link the
//! domain model to rules and events; `enum` blocks give status sets.

use std::sync::LazyLock;

use regex::Regex;

use super::Sink;
use crate::core::DocFile;
use crate::model::{Format, LinkKind, Model};

static ENUM_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*enum\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{(.*)$").expect("valid regex"));

/// CML keywords that can appear inside an enum and are not values.
const ENUM_KEYWORDS: &[&str] = &["aggregateLifecycle", "definesAggregateLifecycle"];

pub fn extract(file: &DocFile, model: &mut Model) -> Format {
    let mut sink = Sink::new(model, &file.rel);
    let node = sink.file_node();
    let mut current: Option<(String, usize, Vec<String>)> = None;
    for (i, line) in file.text.lines().enumerate() {
        let n = i + 1;
        sink.link_all(&node, line, LinkKind::Models, n, None);
        let code = line.split("//").next().unwrap_or(line);
        if let Some((name, at, mut values)) = current.take() {
            let (body, closed) = code.split_once('}').map_or((code, false), |(b, _)| (b, true));
            values.extend(values_of(body));
            if closed {
                sink.push_enum(&name, values, at, Format::Cml);
            } else {
                current = Some((name, at, values));
            }
        } else if let Some(c) = ENUM_START.captures(code) {
            match c[2].split_once('}') {
                Some((body, _)) => sink.push_enum(&c[1], values_of(body), n, Format::Cml),
                None => current = Some((c[1].to_string(), n, values_of(&c[2]))),
            }
        }
    }
    Format::Cml
}

fn values_of(body: &str) -> Vec<String> {
    body.split([',', ' ', '\t'])
        .map(str::trim)
        .filter(|v| !v.is_empty() && !ENUM_KEYWORDS.contains(v))
        .filter(|v| v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::extract::test_support::{links, run};

    #[test]
    fn comments_model_rules_and_events() {
        let text = "/* Réf. : EVT-xxx */\nEntity Order {\n  def void accept(); // RG-003\n}\nDomainEvent OrderSubmitted { - OrderId orderId } // EVT-001\n";
        let (m, _) = run("docs/01-domaine/context-map.cml", text);
        assert_eq!(links(&m), ["file -models-> RG-003 @3", "file -models-> EVT-001 @5"]);
    }

    #[test]
    fn enums_skip_keywords_and_comments() {
        let text = "enum OrderStatus {\n  aggregateLifecycle\n  SUBMITTED, ACCEPTED, // RG-003\n  READY\n}\nenum Color { RED, BLUE }\n";
        let (m, _) = run("docs/01-domaine/context-map.cml", text);
        assert_eq!(m.enums.len(), 2);
        assert_eq!(m.enums[0].name, "OrderStatus");
        assert_eq!(m.enums[0].values, ["SUBMITTED", "ACCEPTED", "READY"]);
        assert_eq!(m.enums[1].values, ["RED", "BLUE"]);
    }
}
