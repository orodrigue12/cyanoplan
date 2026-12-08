//! A status set (enumeration) has the same values wherever it is modelled:
//! CML, PlantUML class or state diagram, DBML, JSON Schema, OpenAPI.
//! Enumerations are matched by name, ignoring case and separators
//! (`OrderStatus` = `order_status`); a state machine takes the name of its
//! entity followed by `Status`. The reference is the set of values shared by
//! most models (the first one on a tie); every model that differs is reported.

use super::Context;
use crate::core::Finding;
use crate::i18n::Message;
use crate::model::EnumDef;

pub const ID: &str = "status-mismatch";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    let enums = &ctx.model.enums;
    let mut keys: Vec<String> = Vec::new();
    for e in enums {
        if !keys.contains(&e.key()) {
            keys.push(e.key());
        }
    }
    let mut findings = Vec::new();
    for key in keys {
        let group: Vec<&EnumDef> = enums.iter().filter(|e| e.key() == key).collect();
        if group.len() < 2 {
            continue;
        }
        let same = |a: &EnumDef, b: &EnumDef| {
            a.values.len() == b.values.len() && a.values.iter().all(|v| b.values.contains(v))
        };
        let reference = group
            .iter()
            .max_by_key(|e| {
                (
                    group.iter().filter(|o| same(e, o)).count(),
                    std::cmp::Reverse(index_of(&group, e)),
                )
            })
            .expect("group is not empty");
        for e in &group {
            if same(e, reference) {
                continue;
            }
            let missing = reference
                .values
                .iter()
                .filter(|v| !e.values.contains(v))
                .cloned()
                .collect();
            let extra = e
                .values
                .iter()
                .filter(|v| !reference.values.contains(v))
                .cloned()
                .collect();
            let message = Message::StatusMismatch {
                name: reference.name.clone(),
                format: e.format.label().to_string(),
                at: e.location.to_string(),
                missing,
                extra,
            };
            findings.push(Finding::new(ID, message).at(e.location.clone()));
        }
    }
    findings
}

fn index_of(group: &[&EnumDef], e: &EnumDef) -> usize {
    group.iter().position(|g| std::ptr::eq(*g, e)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;

    const CML: (&str, &str) = (
        "docs/01-domaine/context-map.cml",
        "enum OrderStatus {\n  aggregateLifecycle\n  SUBMITTED, ACCEPTED, READY\n}\n",
    );

    #[test]
    fn same_values_everywhere_pass() {
        let t = TestProject::new(&[
            CML,
            (
                "docs/05-donnees/schema.dbml",
                "Enum order_status {\n  READY\n  SUBMITTED\n  ACCEPTED\n}\n",
            ),
            ("docs/03-uml/classes.puml", "class Order <<ENT-001>>\n"),
            (
                "docs/03-uml/etats/commande.puml",
                "' ENT-001\n[*] --> SUBMITTED\nSUBMITTED --> ACCEPTED\nACCEPTED --> READY\n",
            ),
            (
                "docs/05-donnees/schemas/o.schema.json",
                "{\"$schema\": \"x\", \"title\": \"Other\", \"properties\": {\"status\": {\"enum\": [\"X\"]}}}",
            ),
        ]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn the_odd_one_out_is_reported() {
        let t = TestProject::new(&[
            CML,
            (
                "docs/05-donnees/schema.dbml",
                "Enum order_status {\n  SUBMITTED\n  ACCEPTED\n  CANCELLED\n}\n",
            ),
            (
                "docs/03-uml/classes.puml",
                "enum OrderStatus {\n  SUBMITTED\n  ACCEPTED\n  READY\n}\n",
            ),
        ]);
        assert_eq!(
            t.texts(run),
            [
                "Statuts de OrderStatus incohérents en DBML (docs/05-donnees/schema.dbml:1) : il manque READY ; en trop : CANCELLED"
            ]
        );
    }

    #[test]
    fn on_a_tie_the_first_model_is_the_reference() {
        let t = TestProject::new(&[
            CML,
            (
                "docs/05-donnees/schema.dbml",
                "Enum order_status {\n  SUBMITTED\n  ACCEPTED\n}\n",
            ),
        ]);
        assert_eq!(
            t.texts(run),
            ["Statuts de OrderStatus incohérents en DBML (docs/05-donnees/schema.dbml:1) : il manque READY"]
        );
    }
}
