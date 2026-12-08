//! DMN and BPMN (XML): identifiers in `id` and `name` attributes, in text
//! and in comments. A DMN decision specifies its rules; a BPMN process
//! illustrates them. Ids may use `_` instead of `-` (`RG_007_frais`),
//! since XML ids are often written that way.

use quick_xml::XmlVersion;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use super::{Sink, line_at, text};
use crate::core::DocFile;
use crate::core::ids::{scan, scan_xml_id};
use crate::model::{Format, LinkKind, Model};

pub fn extract(file: &DocFile, model: &mut Model, format: Format) -> Format {
    let kind = if format == Format::Dmn {
        LinkKind::Specifies
    } else {
        LinkKind::Illustrates
    };
    let mut found: Vec<(String, usize)> = Vec::new();
    let mut reader = Reader::from_str(&file.text);
    loop {
        let offset = usize::try_from(reader.buffer_position()).unwrap_or(0);
        let event = match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(e) => e,
            Err(_) => {
                // Not well-formed: fall back to a plain text scan.
                text::extract(file, model, kind);
                return format;
            }
        };
        let line = line_at(&file.text, offset);
        match event {
            Event::Start(e) | Event::Empty(e) => {
                for attr in e.attributes() {
                    let Ok(attr) = attr else {
                        // Not well-formed: fall back to a plain text scan.
                        text::extract(file, model, kind);
                        return format;
                    };
                    let Ok(value) = attr.normalized_value(XmlVersion::Implicit1_0) else {
                        continue;
                    };
                    let ids = match attr.key.as_ref() {
                        "id" => scan_xml_id(&value),
                        "name" | "label" => scan(&value),
                        _ => Vec::new(),
                    };
                    found.extend(ids.into_iter().map(|id| (id, line)));
                }
            }
            Event::Comment(t) | Event::Text(t) => {
                let content = t.xml10_content();
                for (i, l) in content.lines().enumerate() {
                    found.extend(scan(l).into_iter().map(|id| (id, line + i)));
                }
            }
            _ => {}
        }
    }
    let mut sink = Sink::new(model, &file.rel);
    let node = sink.file_node();
    for (id, line) in found {
        sink.link(&node, &id, kind, line);
    }
    format
}

#[cfg(test)]
mod tests {
    use crate::extract::test_support::{links, run};
    use crate::model::Format;

    #[test]
    fn dmn_decision_specifies_rule() {
        let text = "<?xml version=\"1.0\"?>\n<!-- RG-007 — Frais -->\n<definitions id=\"d\" name=\"x\">\n  <decision id=\"RG_007_frais_service\" name=\"RG-007 Frais\">\n  </decision>\n</definitions>\n";
        let (m, f) = run("docs/02-regles-metier/decisions/frais.dmn", text);
        assert_eq!(f, Format::Dmn);
        assert_eq!(
            links(&m),
            ["file -specifies-> RG-007 @2", "file -specifies-> RG-007 @4"]
        );
    }

    #[test]
    fn bpmn_names_illustrate() {
        let text = "<definitions>\n<process id=\"p\">\n<userTask id=\"accepter\" name=\"Accepter (RG-003)\" />\n<startEvent name=\"Commande soumise (EVT-001)\"/>\n</process>\n</definitions>\n";
        let (m, f) = run("docs/02-regles-metier/processus/p.bpmn", text);
        assert_eq!(f, Format::Bpmn);
        assert_eq!(
            links(&m),
            ["file -illustrates-> RG-003 @3", "file -illustrates-> EVT-001 @4"]
        );
    }

    #[test]
    fn broken_xml_falls_back_to_text() {
        let (m, _) = run("docs/x.dmn", "<a>\n<b RG-001\n</c>");
        assert_eq!(links(&m), ["file -specifies-> RG-001 @2"]);
    }
}
