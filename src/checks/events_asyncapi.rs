//! Every domain event (EVT) has a message in the AsyncAPI contract.

use crate::core::stats::{ASYNCAPI_FILE, event_ids};
use crate::core::{Finding, Project};
use crate::i18n::Message;

pub const ID: &str = "events-asyncapi";

pub fn run(p: &Project) -> Vec<Finding> {
    let asyncapi = p.read(ASYNCAPI_FILE);
    if asyncapi.is_empty() {
        return Vec::new();
    }
    event_ids(p)
        .into_iter()
        .filter(|evt| !asyncapi.contains(evt.as_str()))
        .map(|event| Finding::warning(ID, Message::EventWithoutAsyncApiMessage { event }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::{TestProject, texts};
    use crate::core::stats::EVENTS_FILE;

    #[test]
    fn events_with_messages_pass() {
        let t = TestProject::new(&[
            (EVENTS_FILE, "| EVT-001 | a |"),
            (ASYNCAPI_FILE, "title: EVT-001 Commande soumise"),
        ]);
        assert!(run(&t.load()).is_empty());
    }

    #[test]
    fn no_asyncapi_file_is_not_checked() {
        let t = TestProject::new(&[(EVENTS_FILE, "| EVT-001 | a |")]);
        assert!(run(&t.load()).is_empty());
    }

    #[test]
    fn reports_missing_message() {
        let t = TestProject::new(&[
            (EVENTS_FILE, "| EVT-001 | a |\n| EVT-002 | b |"),
            (ASYNCAPI_FILE, "EVT-001"),
        ]);
        assert_eq!(
            texts(&run(&t.load())),
            ["EVT-002 n'a pas de message dans asyncapi.yaml"]
        );
    }
}
