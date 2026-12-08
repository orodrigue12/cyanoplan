//! Fallback extractor: any identifier in any line is a link from the file.

use super::Sink;
use crate::core::DocFile;
use crate::model::{Format, LinkKind, Model};

pub fn extract(file: &DocFile, model: &mut Model, kind: LinkKind) -> Format {
    let mut sink = Sink::new(model, &file.rel);
    let node = sink.file_node();
    for (i, line) in file.text.lines().enumerate() {
        sink.link_all(&node, line, kind, i + 1, None);
    }
    Format::Text
}

#[cfg(test)]
mod tests {
    use crate::extract::test_support::{links, run};
    use crate::model::Format;

    #[test]
    fn every_identifier_is_a_reference() {
        let (m, f) = run("docs/04-architecture/model.c4", "x 'RG-001 à RG-002'\ny = 'ADR-0002'");
        assert_eq!(f, Format::Text);
        assert_eq!(
            links(&m),
            [
                "file -references-> RG-001 @1",
                "file -references-> RG-002 @1",
                "file -references-> ADR-0002 @2"
            ]
        );
    }

    #[test]
    fn no_identifier_no_link() {
        let (m, _) = run("docs/notes.txt", "rien ici RG-xxx");
        assert!(m.links.is_empty());
    }
}
