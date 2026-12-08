//! DBML: identifiers in `Note`/`note:` texts and comments; `Enum` blocks
//! give status sets.

use std::sync::LazyLock;

use regex::Regex;

use super::Sink;
use crate::core::DocFile;
use crate::model::{Format, LinkKind, Model};

static ENUM_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\s*[Ee]num\s+([A-Za-z0-9_."]+)\s*\{(.*)$"#).expect("valid regex"));

pub fn extract(file: &DocFile, model: &mut Model) -> Format {
    let mut sink = Sink::new(model, &file.rel);
    let node = sink.file_node();
    let mut current: Option<(String, usize, Vec<String>)> = None;
    for (i, line) in file.text.lines().enumerate() {
        let n = i + 1;
        sink.link_all(&node, line, LinkKind::References, n, None);
        if let Some((name, at, mut values)) = current.take() {
            let code = line.split("//").next().unwrap_or(line);
            if code.contains('}') {
                sink.push_enum(&name, values, at, Format::Dbml);
            } else {
                if let Some(v) = value_of(code) {
                    values.push(v);
                }
                current = Some((name, at, values));
            }
        } else if let Some(c) = ENUM_START.captures(line) {
            let name = c[1]
                .trim_matches('"')
                .rsplit('.')
                .next()
                .unwrap_or_default()
                .trim_matches('"')
                .to_string();
            current = Some((name, n, Vec::new()));
        }
    }
    Format::Dbml
}

/// First word of an enum line: `SUBMITTED [note: '…']` gives `SUBMITTED`.
fn value_of(line: &str) -> Option<String> {
    let t = line.trim();
    let word = t.split(['[', ' ', '\t']).next()?.trim_matches('"');
    (!word.is_empty()).then(|| word.to_string())
}

#[cfg(test)]
mod tests {
    use crate::extract::test_support::{links, run};

    #[test]
    fn notes_reference_and_enums_are_read() {
        let text = "Enum order_status {\n  SUBMITTED\n  ACCEPTED [note: 'RG-003']\n  // commentaire\n}\nTable orders {\n  total bigint [note: 'RG-002']\n  Note: 'ENT-001 Commande'\n}\n";
        let (m, _) = run("docs/05-donnees/schema.dbml", text);
        assert_eq!(
            links(&m),
            [
                "file -references-> RG-003 @3",
                "file -references-> RG-002 @7",
                "file -references-> ENT-001 @8"
            ]
        );
        assert_eq!(m.enums[0].name, "order_status");
        assert_eq!(m.enums[0].values, ["SUBMITTED", "ACCEPTED"]);
    }

    #[test]
    fn schema_qualified_enum() {
        let (m, _) = run("docs/05-donnees/schema.dbml", "enum core.\"order_status\" {\n  A\n}\n");
        assert_eq!(m.enums[0].name, "order_status");
    }
}
