//! PlantUML: class stereotypes `<<ENT-001>>` define entities in
//! `classes.puml`; enumerations and state machines give status sets;
//! notes, labels and `'` comments give links. The link kind depends on the
//! diagram: sequence, activity and state diagrams illustrate, Salt
//! wireframes display.

use std::sync::LazyLock;

use regex::Regex;

use super::Sink;
use crate::core::DocFile;
use crate::core::ids::scan;
use crate::model::{ElementType, Format, LinkKind, Model, Node};

pub const CLASSES_FILE: &str = "docs/03-uml/classes.puml";

static CLASS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:abstract\s+)?(?:class|entity|interface|enum)\s+([A-Za-z_][A-Za-z0-9_]*)").expect("valid regex")
});
static STEREOTYPE_ENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<<\s*(ENT-[0-9]+)\s*>>").expect("valid regex"));
static ENUM_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*enum\s+([A-Za-z_][A-Za-z0-9_]*)[^{]*\{(.*)$").expect("valid regex"));
static TRANSITION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(\[\*\]|[A-Za-z_][A-Za-z0-9_]*)\s*-[-a-z]*->\s*(\[\*\]|[A-Za-z_][A-Za-z0-9_]*)")
        .expect("valid regex")
});
static STATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\s*state\s+(?:"[^"]*"\s+as\s+)?([A-Za-z_][A-Za-z0-9_]*)"#).expect("valid regex"));

fn link_kind(rel: &str, text: &str) -> LinkKind {
    if rel.contains("/wireframes/") || text.contains("@startsalt") {
        LinkKind::Displays
    } else if rel.contains("/sequences/") || rel.contains("/activites/") || rel.contains("/etats/") {
        LinkKind::Illustrates
    } else {
        LinkKind::References
    }
}

pub fn extract(file: &DocFile, model: &mut Model) -> Format {
    let rel = file.rel.as_str();
    let kind = link_kind(rel, &file.text);
    let mut sink = Sink::new(model, rel);

    // A wireframe is the drawing of a screen: links start from that screen.
    let file_name = rel.rsplit('/').next().unwrap_or(rel);
    let screen = scan(file_name).into_iter().find(|id| id.starts_with("ECR-"));
    let from = match (&screen, kind) {
        (Some(ecr), LinkKind::Displays) => {
            sink.link(&sink.file_node(), ecr, LinkKind::Displays, 1);
            Node::Element(ecr.clone())
        }
        _ => sink.file_node(),
    };

    let mut current_enum: Option<(String, usize, Vec<String>)> = None;
    let mut states: Vec<String> = Vec::new();
    let mut states_line = 0;

    for (i, line) in file.text.lines().enumerate() {
        let n = i + 1;
        sink.link_all(&from, line, kind, n, None);

        if rel == CLASSES_FILE {
            if let (Some(class), Some(ent)) = (CLASS.captures(line), STEREOTYPE_ENT.captures(line)) {
                sink.define(&ent[1], ElementType::Entity, &class[1], n);
            }
        }

        // enum Name { A, B } or one value per line
        if let Some((name, line_no, mut values)) = current_enum.take() {
            let (body, closed) = match line.split_once('}') {
                Some((b, _)) => (b, true),
                None => (line, false),
            };
            values.extend(enum_values(body));
            if closed {
                sink.push_enum(&name, values, line_no, Format::PlantUml);
            } else {
                current_enum = Some((name, line_no, values));
            }
        } else if let Some(c) = ENUM_START.captures(line) {
            let rest = &c[2];
            match rest.split_once('}') {
                Some((body, _)) => sink.push_enum(&c[1], enum_values(body), n, Format::PlantUml),
                None => current_enum = Some((c[1].to_string(), n, enum_values(rest))),
            }
        }

        // State machine
        if rel.contains("/etats/") {
            let mut found: Vec<String> = Vec::new();
            if let Some(c) = TRANSITION.captures(line) {
                found.extend([c[1].to_string(), c[2].to_string()]);
            } else if let Some(c) = STATE.captures(line) {
                found.push(c[1].to_string());
            }
            for s in found.into_iter().filter(|s| s != "[*]") {
                if states_line == 0 {
                    states_line = n;
                }
                if !states.contains(&s) {
                    states.push(s);
                }
            }
        }
    }

    if !states.is_empty() {
        let entity = scan(&file.text).into_iter().find(|id| id.starts_with("ENT-"));
        let stem = file_name.split('.').next().unwrap_or(file_name);
        sink.push_enum(stem, states, states_line, Format::PlantUml);
        if let Some(e) = sink.model.enums.last_mut() {
            e.entity = entity;
        }
    }
    Format::PlantUml
}

fn enum_values(body: &str) -> Vec<String> {
    let body = body.split("'").next().unwrap_or(body);
    body.split([',', ' ', '\t', ';'])
        .map(str::trim)
        .filter(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::extract::test_support::{defs, links, run};
    use crate::model::Format;

    #[test]
    fn class_stereotypes_define_entities_only_in_classes_puml() {
        let text = "@startuml\nclass Order <<aggregate root>> <<ENT-001>> {\n}\nclass Shop <<ENT-002>>\nnote right: RG-001\nenum OrderStatus {\n  SUBMITTED\n  ACCEPTED\n}\n@enduml\n";
        let (m, f) = run("docs/03-uml/classes.puml", text);
        assert_eq!(f, Format::PlantUml);
        assert_eq!(defs(&m), ["ENT-001 \"Order\" @2", "ENT-002 \"Shop\" @4"]);
        assert!(links(&m).contains(&"file -references-> RG-001 @5".to_string()));
        assert_eq!(m.enums[0].name, "OrderStatus");
        assert_eq!(m.enums[0].values, ["SUBMITTED", "ACCEPTED"]);

        let (m, _) = run("docs/03-uml/autre.puml", text);
        assert!(m.definitions.is_empty());
    }

    #[test]
    fn sequence_illustrates_and_wireframe_displays() {
        let (m, _) = run(
            "docs/03-uml/sequences/passer.puml",
            "' Réf. : UC-001\nA -> B : x (RG-001)\n",
        );
        assert_eq!(
            links(&m),
            ["file -illustrates-> UC-001 @1", "file -illustrates-> RG-001 @2"]
        );

        let (m, _) = run(
            "docs/07-ux-ui/wireframes/ECR-001-catalogue.puml",
            "@startsalt\n' ECR-001 · UC-001\n{ RG-001 }\n",
        );
        assert_eq!(
            links(&m),
            [
                "file -displays-> ECR-001 @1",
                "ECR-001 -displays-> UC-001 @2",
                "ECR-001 -displays-> RG-001 @3"
            ]
        );
    }

    #[test]
    fn state_machine_is_named_after_its_entity() {
        let classes = "class Order <<ENT-001>>\n";
        let states = "' Cycle de vie de ENT-001\n[*] --> SUBMITTED : soumettre\nSUBMITTED --> ACCEPTED : [RG-003]\nstate PICKED_UP\nACCEPTED --> [*]\n";
        let mut model = crate::model::Model::default();
        for (rel, text) in [
            ("docs/03-uml/classes.puml", classes),
            ("docs/03-uml/etats/commande.puml", states),
        ] {
            let f = crate::core::DocFile {
                rel: rel.into(),
                text: text.into(),
            };
            crate::extract::extract_file(&f, &mut model);
        }
        super::super::name_state_machines(&mut model);
        assert_eq!(model.enums[0].name, "OrderStatus");
        assert_eq!(model.enums[0].values, ["SUBMITTED", "ACCEPTED", "PICKED_UP"]);
        assert_eq!(model.enums[0].location.line, 2);
    }
}
