//! Every domain event (EVT) appears in the domain model (CML) and has a
//! message in the AsyncAPI contract, when those files exist.

use super::Context;
use crate::core::Finding;
use crate::i18n::Message;
use crate::model::{ElementType, Format, LinkKind};

pub const ID: &str = "event-not-modeled";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    let model = ctx.model;
    let cml: Vec<&str> = model.files_of(Format::Cml).collect();
    let has_asyncapi = model.files_of(Format::AsyncApi).next().is_some();
    let mut findings = Vec::new();
    for evt in model.elements_of(ElementType::Event) {
        if !cml.is_empty() && !model.links_to(&evt.id).any(|l| cml.contains(&l.location.file.as_str())) {
            findings.push(
                Finding::new(ID, Message::EventNotInDomainModel { event: evt.id.clone() }).at(evt.location.clone()),
            );
        }
        if has_asyncapi && !model.links_to(&evt.id).any(|l| l.kind == LinkKind::Publishes) {
            findings.push(
                Finding::new(ID, Message::EventWithoutAsyncApiMessage { event: evt.id.clone() })
                    .at(evt.location.clone()),
            );
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::core::stats::{ASYNCAPI_FILE, EVENTS_FILE};

    const EVENTS: (&str, &str) = (
        EVENTS_FILE,
        "| ID | Événement |\n|---|---|\n| EVT-001 | Commande soumise |\n| EVT-002 | Commande acceptée |\n",
    );
    const CML: &str = "docs/01-domaine/context-map.cml";

    #[test]
    fn modeled_and_published_events_pass() {
        let t = TestProject::new(&[
            EVENTS,
            (CML, "DomainEvent A {} // EVT-001\nDomainEvent B {} // EVT-002\n"),
            (
                ASYNCAPI_FILE,
                "asyncapi: 3.0.0\ncomponents:\n  messages:\n    A:\n      title: EVT-001 et EVT-002\n",
            ),
        ]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn missing_files_are_not_checked() {
        let t = TestProject::new(&[EVENTS]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn reports_missing_model_and_message() {
        let t = TestProject::new(&[
            EVENTS,
            (CML, "DomainEvent A {} // EVT-001\n"),
            (ASYNCAPI_FILE, "asyncapi: 3.0.0\ninfo:\n  description: EVT-001\n"),
        ]);
        assert_eq!(
            t.texts(run),
            [
                "EVT-002 n'apparaît pas dans le modèle de domaine (context-map.cml)",
                "EVT-002 n'a pas de message dans asyncapi.yaml",
            ]
        );
    }
}
