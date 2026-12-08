//! The traceability graph as JSON or as a Mermaid flowchart.

use serde_json::{Value, json};

use crate::i18n::Catalog;
use crate::model::{ElementType, LinkKind, Model, Node};

/// The whole graph: every defined element and every link.
pub fn to_json(model: &Model) -> Value {
    let elements: Vec<Value> = model
        .elements()
        .iter()
        .map(|e| {
            json!({
                "id": e.id,
                "type": e.kind.code(),
                "title": e.title,
                "layer": e.kind.layer(),
                "file": e.location.file,
                "line": e.location.line,
            })
        })
        .collect();
    let links: Vec<Value> = model
        .links
        .iter()
        .map(|l| {
            let (from, from_type) = match &l.from {
                Node::Element(id) => (id.clone(), "element"),
                Node::File(f) => (f.clone(), "file"),
            };
            json!({
                "from": from,
                "fromType": from_type,
                "to": l.to,
                "kind": l.kind.code(),
                "defined": model.is_defined(&l.to),
                "file": l.location.file,
                "line": l.location.line,
            })
        })
        .collect();
    json!({
        "tool": "cyanoplan",
        "version": crate::VERSION,
        "elements": elements,
        "links": links,
    })
}

fn node_id(id: &str) -> String {
    id.replace('-', "_")
}

fn label(text: &str) -> String {
    let short: String = text.chars().take(40).collect();
    let short = if text.chars().count() > 40 {
        format!("{short}…")
    } else {
        short
    };
    short.replace('"', "#quot;")
}

/// A Mermaid `flowchart` with one subgraph per design layer and one for
/// the files that hold links. The matrix itself (`trace` links) is left
/// out: it is derived from the rest of the graph.
pub fn to_mermaid(model: &Model, cat: &dyn Catalog) -> String {
    let mut out = String::from("flowchart LR\n");
    let elements = model.elements();
    let mut layers: Vec<&str> = ElementType::ALL.iter().map(|t| t.layer()).collect();
    layers.dedup();
    for layer in layers {
        let in_layer: Vec<_> = elements.iter().filter(|e| e.kind.layer() == layer).collect();
        if in_layer.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "  subgraph L{}[\"{}\"]\n",
            &layer[..2],
            cat.layer_label(layer)
        ));
        for e in in_layer {
            let text = if e.title.is_empty() {
                e.id.clone()
            } else {
                format!("{} · {}", e.id, e.title)
            };
            out.push_str(&format!("    {}[\"{}\"]\n", node_id(&e.id), label(&text)));
        }
        out.push_str("  end\n");
    }

    let links: Vec<_> = model.links.iter().filter(|l| l.kind != LinkKind::Traces).collect();
    let mut files: Vec<&str> = Vec::new();
    for l in &links {
        if let Node::File(f) = &l.from {
            if !files.contains(&f.as_str()) {
                files.push(f);
            }
        }
    }
    if !files.is_empty() {
        out.push_str(&format!("  subgraph F[\"{}\"]\n", cat.files_label()));
        for (i, f) in files.iter().enumerate() {
            let name = f.strip_prefix("docs/").unwrap_or(f);
            out.push_str(&format!("    F{}[/\"{}\"/]\n", i + 1, label(name)));
        }
        out.push_str("  end\n");
    }

    let mut edges: Vec<String> = Vec::new();
    for l in links {
        let from = match &l.from {
            Node::Element(id) => node_id(id),
            Node::File(f) => format!("F{}", files.iter().position(|x| x == f).map_or(0, |i| i + 1)),
        };
        let edge = format!("  {from} -->|{}| {}\n", cat.link_label(l.kind.code()), node_id(&l.to));
        if !edges.contains(&edge) {
            edges.push(edge);
        }
    }
    for e in edges {
        out.push_str(&e);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::DocFile;
    use crate::extract::extract_file;
    use crate::i18n::French;

    fn model() -> Model {
        let mut m = Model::default();
        for (rel, text) in [
            (
                "docs/02-regles-metier/regles.md",
                "| ID | Type | Énoncé |\n|---|---|---|\n| RG-001 | C | Quantité \"bornée\" | UC-001 |\n",
            ),
            ("docs/03-uml/cas-utilisation.md", "## UC-001 — Passer\n"),
            ("docs/02-regles-metier/features/a.feature", "@RG-001\n"),
            (
                "docs/99-tracabilite/matrice.md",
                "| E | U |\n|---|---|\n| UC-001 | RG-001 |\n",
            ),
        ] {
            extract_file(
                &DocFile {
                    rel: rel.into(),
                    text: text.into(),
                },
                &mut m,
            );
        }
        m
    }

    #[test]
    fn json_lists_elements_and_links() {
        let v = to_json(&model());
        assert_eq!(v["elements"].as_array().unwrap().len(), 2);
        assert_eq!(v["elements"][0]["id"], "RG-001");
        assert_eq!(v["elements"][0]["type"], "business-rule");
        assert_eq!(v["links"][0]["from"], "RG-001");
        assert_eq!(v["links"][0]["kind"], "references");
        assert_eq!(v["links"][1]["fromType"], "file");
    }

    #[test]
    fn mermaid_groups_by_layer_and_skips_matrix() {
        let m = to_mermaid(&model(), &French);
        assert!(m.starts_with("flowchart LR\n"));
        assert!(m.contains("subgraph L02[\"02 · Règles métier\"]"));
        assert!(m.contains("RG_001[\"RG-001 · Quantité #quot;bornée#quot;\"]"));
        assert!(m.contains("RG_001 -->|référence| UC_001"));
        assert!(m.contains("F1[/\"02-regles-metier/features/a.feature\"/]"));
        assert!(m.contains("F1 -->|teste| RG_001"));
        assert!(!m.contains("trace"));
    }
}
