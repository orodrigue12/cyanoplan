//! Extractors: one per file format. They read the files of `docs/` and fill
//! the traceability [`Model`].

mod cml;
mod dbml;
mod gherkin;
mod json;
pub mod markdown;
mod plantuml;
mod text;
mod xml;
mod yaml;

use crate::core::ids::scan;
use crate::core::{DocFile, Project};
use crate::model::{Element, ElementType, EnumDef, Format, Link, LinkKind, Location, Model, Node};

/// Builds the model of a project from every file under `docs/`.
pub fn extract(project: &Project) -> Model {
    extract_docs(project.docs())
}

/// Builds the model from files of `docs/` already in memory.
pub fn extract_docs(files: &[DocFile]) -> Model {
    let mut model = Model::default();
    for file in files {
        let format = extract_file(file, &mut model);
        model.files.push((file.rel.clone(), format));
    }
    name_state_machines(&mut model);
    model
}

/// Runs the extractor matching the file and returns the format it recognised.
pub fn extract_file(file: &DocFile, model: &mut Model) -> Format {
    let rel = file.rel.as_str();
    let ext = rel
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "md" | "markdown" => markdown::extract(file, model),
        "feature" => gherkin::extract(file, model),
        "puml" | "plantuml" | "pu" => plantuml::extract(file, model),
        "cml" => cml::extract(file, model),
        "dbml" => dbml::extract(file, model),
        "dmn" => xml::extract(file, model, Format::Dmn),
        "bpmn" => xml::extract(file, model, Format::Bpmn),
        "yaml" | "yml" => yaml::extract(file, model),
        "json" => json::extract(file, model),
        _ => text::extract(file, model, LinkKind::References),
    }
}

/// A state machine is attached to an entity (`ENT-001`); its statuses are
/// compared with the enumeration `<Entity class>Status`.
fn name_state_machines(model: &mut Model) {
    let names: Vec<Option<String>> = model
        .enums
        .iter()
        .map(|e| {
            e.entity
                .as_ref()
                .and_then(|id| model.element(id))
                .map(|ent| format!("{}Status", ent.title))
        })
        .collect();
    for (e, name) in model.enums.iter_mut().zip(names) {
        if let Some(name) = name {
            e.name = name;
        }
    }
}

/// Helpers shared by the extractors.
pub(crate) struct Sink<'a> {
    pub model: &'a mut Model,
    pub file: &'a str,
}

impl<'a> Sink<'a> {
    pub fn new(model: &'a mut Model, file: &'a str) -> Self {
        Self { model, file }
    }

    pub fn loc(&self, line: usize) -> Location {
        Location::new(self.file, line)
    }

    /// Records the definition of an element, if `id` is of the expected type.
    pub fn define(&mut self, id: &str, kind: ElementType, title: &str, line: usize) -> bool {
        if ElementType::of(id) != Some(kind) {
            return false;
        }
        self.model.definitions.push(Element {
            id: id.to_string(),
            kind,
            title: clean_title(title),
            location: self.loc(line),
        });
        true
    }

    /// Records a link from `from` to `to` (self links are ignored).
    pub fn link(&mut self, from: &Node, to: &str, kind: LinkKind, line: usize) {
        if matches!(from, Node::Element(f) if f == to) {
            return;
        }
        let link = Link {
            from: from.clone(),
            to: to.to_string(),
            kind,
            location: self.loc(line),
        };
        if !self.model.links.contains(&link) {
            self.model.links.push(link);
        }
    }

    /// Links every identifier mentioned in `text`, except `skip`.
    pub fn link_all(&mut self, from: &Node, text: &str, kind: LinkKind, line: usize, skip: Option<&str>) {
        for id in scan(text) {
            if Some(id.as_str()) != skip {
                self.link(from, &id, kind, line);
            }
        }
    }

    pub fn file_node(&self) -> Node {
        Node::File(self.file.to_string())
    }

    pub fn push_enum(&mut self, name: &str, values: Vec<String>, line: usize, format: Format) {
        if !values.is_empty() {
            self.model.enums.push(EnumDef {
                name: name.to_string(),
                values,
                location: self.loc(line),
                format,
                entity: None,
            });
        }
    }
}

/// Removes the separators that usually follow an identifier (` — `, `:`…)
/// and surrounding Markdown emphasis.
pub(crate) fn clean_title(title: &str) -> String {
    title
        .trim()
        .trim_start_matches(|c: char| c.is_whitespace() || "—–-:·|*`".contains(c))
        .trim_end_matches(|c: char| c.is_whitespace() || "*`".contains(c))
        .to_string()
}

/// Line (from 1) of the first occurrence of `needle` in `text`, or 1.
pub fn line_of(text: &str, needle: &str) -> usize {
    text.lines().position(|l| l.contains(needle)).map_or(1, |i| i + 1)
}

/// Line (from 1) of a byte offset.
pub fn line_at(text: &str, offset: usize) -> usize {
    text.as_bytes()[..offset.min(text.len())]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
        + 1
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;

    /// Runs the matching extractor on one in-memory file.
    pub fn run(rel: &str, text: &str) -> (Model, Format) {
        let mut model = Model::default();
        let file = DocFile {
            rel: rel.to_string(),
            text: text.to_string(),
        };
        let format = extract_file(&file, &mut model);
        name_state_machines(&mut model);
        (model, format)
    }

    /// Links as `from -kind-> to @line`, to compare easily.
    pub fn links(model: &Model) -> Vec<String> {
        model
            .links
            .iter()
            .map(|l| {
                let from = match &l.from {
                    Node::Element(e) => e.clone(),
                    Node::File(_) => "file".to_string(),
                };
                format!("{from} -{}-> {} @{}", l.kind.code(), l.to, l.location.line)
            })
            .collect()
    }

    /// Definitions as `ID "title" @line`.
    pub fn defs(model: &Model) -> Vec<String> {
        model
            .definitions
            .iter()
            .map(|e| format!("{} \"{}\" @{}", e.id, e.title, e.location.line))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_are_cleaned() {
        assert_eq!(clean_title(" — Passer une commande "), "Passer une commande");
        assert_eq!(clean_title("**Awa**"), "Awa");
    }

    #[test]
    fn lines() {
        assert_eq!(line_of("a\nb RG-001\nc", "RG-001"), 2);
        assert_eq!(line_of("a", "zzz"), 1);
        assert_eq!(line_at("a\nb\nc", 4), 3);
    }
}
