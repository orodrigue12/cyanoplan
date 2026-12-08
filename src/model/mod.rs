//! The traceability model: a graph of design elements (`RG-001`, `UC-002`…)
//! and of the links between them, plus the facts some checks need
//! (enumerations, glossary, use case sheets, API operations).

use crate::core::ids::{PREFIXES, sort_key};

/// Kind of a traceability element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ElementType {
    Objective,
    Persona,
    Requirement,
    NonFunctional,
    Rule,
    UseCase,
    Entity,
    Event,
    Screen,
    Decision,
}

impl ElementType {
    pub const ALL: [ElementType; 10] = [
        Self::Objective,
        Self::Persona,
        Self::Requirement,
        Self::NonFunctional,
        Self::Rule,
        Self::UseCase,
        Self::Entity,
        Self::Event,
        Self::Screen,
        Self::Decision,
    ];

    /// Identifier prefix (`RG`, `UC`…).
    pub fn prefix(self) -> &'static str {
        PREFIXES[self as usize]
    }

    /// Type of an identifier, from its prefix.
    pub fn of(id: &str) -> Option<Self> {
        let prefix = id.split_once('-')?.0;
        Self::ALL.into_iter().find(|t| t.prefix() == prefix)
    }

    /// Stable English code used in JSON output.
    pub fn code(self) -> &'static str {
        match self {
            Self::Objective => "objective",
            Self::Persona => "persona",
            Self::Requirement => "requirement",
            Self::NonFunctional => "non-functional-requirement",
            Self::Rule => "business-rule",
            Self::UseCase => "use-case",
            Self::Entity => "entity",
            Self::Event => "event",
            Self::Screen => "screen",
            Self::Decision => "decision",
        }
    }

    /// Design layer (folder of `docs/`) the element belongs to.
    pub fn layer(self) -> &'static str {
        match self {
            Self::Objective | Self::Persona | Self::Requirement | Self::NonFunctional => "00-vision",
            Self::Entity | Self::Event => "01-domaine",
            Self::Rule => "02-regles-metier",
            Self::UseCase => "03-uml",
            Self::Decision => "04-architecture",
            Self::Screen => "07-ux-ui",
        }
    }
}

/// A place in a design file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Location {
    /// Path relative to the project root, with `/`.
    pub file: String,
    /// Line number, from 1.
    pub line: usize,
}

impl Location {
    pub fn new(file: &str, line: usize) -> Self {
        Self {
            file: file.to_string(),
            line,
        }
    }
}

impl std::fmt::Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

/// The definition of an element in its source of truth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub id: String,
    pub kind: ElementType,
    pub title: String,
    pub location: Location,
}

/// Where a link starts: an element, or a whole file when the mention is not
/// inside an element (a Gherkin tag, a sequence diagram…).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Node {
    Element(String),
    File(String),
}

/// Nature of a link, deduced from the format of the file that holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LinkKind {
    References,
    Specifies,
    Tests,
    Illustrates,
    Displays,
    Exposes,
    Publishes,
    Models,
    Traces,
}

impl LinkKind {
    pub const ALL: [LinkKind; 9] = [
        Self::References,
        Self::Specifies,
        Self::Tests,
        Self::Illustrates,
        Self::Displays,
        Self::Exposes,
        Self::Publishes,
        Self::Models,
        Self::Traces,
    ];

    /// Stable English code used in JSON output.
    pub fn code(self) -> &'static str {
        match self {
            Self::References => "references",
            Self::Specifies => "specifies",
            Self::Tests => "tests",
            Self::Illustrates => "illustrates",
            Self::Displays => "displays",
            Self::Exposes => "exposes",
            Self::Publishes => "publishes",
            Self::Models => "models",
            Self::Traces => "traces",
        }
    }
}

/// A mention of an identifier somewhere in the design.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Link {
    pub from: Node,
    pub to: String,
    pub kind: LinkKind,
    pub location: Location,
}

/// Format of a design file, as recognised by the extractors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    Markdown,
    Gherkin,
    PlantUml,
    Cml,
    Dbml,
    Dmn,
    Bpmn,
    OpenApi,
    AsyncApi,
    JsonSchema,
    Text,
}

impl Format {
    /// Name shown to users.
    pub fn label(self) -> &'static str {
        match self {
            Self::Markdown => "Markdown",
            Self::Gherkin => "Gherkin",
            Self::PlantUml => "PlantUML",
            Self::Cml => "CML",
            Self::Dbml => "DBML",
            Self::Dmn => "DMN",
            Self::Bpmn => "BPMN",
            Self::OpenApi => "OpenAPI",
            Self::AsyncApi => "AsyncAPI",
            Self::JsonSchema => "JSON Schema",
            Self::Text => "texte",
        }
    }
}

/// A set of statuses (or any enumeration) found in one model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumDef {
    /// Name as written (`OrderStatus`, `order_status`).
    pub name: String,
    pub values: Vec<String>,
    pub location: Location,
    pub format: Format,
    /// For a state machine: the entity it describes, to name it later.
    pub entity: Option<String>,
}

impl EnumDef {
    /// Name used to compare enumerations across formats:
    /// lowercase, letters and digits only (`OrderStatus` = `order_status`).
    pub fn key(&self) -> String {
        normalize_name(&self.name)
    }
}

/// Lowercase, letters and digits only.
pub fn normalize_name(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// A line of the glossary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlossaryEntry {
    pub term: String,
    pub forbidden: Vec<String>,
    pub location: Location,
}

/// A `| Champ | Valeur |` line of a use case sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetField {
    pub use_case: String,
    pub name: String,
    pub value: String,
    pub location: Location,
}

/// An API operation (OpenAPI `operationId`) and the identifiers it mentions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    pub id: String,
    pub mentions: Vec<String>,
    pub location: Location,
}

/// Everything the extractors found in a project.
#[derive(Debug, Clone, Default)]
pub struct Model {
    /// Every definition, duplicates included, in file order.
    pub definitions: Vec<Element>,
    pub links: Vec<Link>,
    pub enums: Vec<EnumDef>,
    pub glossary: Vec<GlossaryEntry>,
    pub sheet_fields: Vec<SheetField>,
    pub operations: Vec<Operation>,
    /// Format of each file under `docs/`.
    pub files: Vec<(String, Format)>,
}

impl Model {
    /// First definition of an identifier.
    pub fn element(&self, id: &str) -> Option<&Element> {
        self.definitions.iter().find(|e| e.id == id)
    }

    pub fn is_defined(&self, id: &str) -> bool {
        self.element(id).is_some()
    }

    /// Defined elements, without duplicates, sorted by identifier.
    pub fn elements(&self) -> Vec<&Element> {
        let mut out: Vec<&Element> = Vec::new();
        for e in &self.definitions {
            if !out.iter().any(|o| o.id == e.id) {
                out.push(e);
            }
        }
        out.sort_by_key(|e| sort_key(&e.id));
        out
    }

    /// Defined elements of one type, sorted by identifier.
    pub fn elements_of(&self, kind: ElementType) -> Vec<&Element> {
        self.elements().into_iter().filter(|e| e.kind == kind).collect()
    }

    /// Links pointing to an identifier.
    pub fn links_to<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a Link> + 'a {
        self.links.iter().filter(move |l| l.to == id)
    }

    /// Links starting from an element.
    pub fn links_from<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a Link> + 'a {
        self.links
            .iter()
            .filter(move |l| matches!(&l.from, Node::Element(e) if e == id))
    }

    /// Identifiers related to `id` in either direction, of a given type,
    /// ignoring the traceability matrix. Sorted, without duplicates.
    pub fn related(&self, id: &str, kind: ElementType) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for l in self.links.iter().filter(|l| l.kind != LinkKind::Traces) {
            let other = match &l.from {
                Node::Element(from) if from == id => Some(l.to.as_str()),
                Node::Element(from) if l.to == id => Some(from.as_str()),
                _ => None,
            };
            if let Some(o) = other.filter(|o| *o != id && ElementType::of(o) == Some(kind)) {
                if !out.iter().any(|x| x == o) {
                    out.push(o.to_string());
                }
            }
        }
        out.sort_by_key(|i| sort_key(i));
        out
    }

    /// Files of a given format.
    pub fn files_of(&self, format: Format) -> impl Iterator<Item = &str> + '_ {
        self.files
            .iter()
            .filter(move |(_, f)| *f == format)
            .map(|(p, _)| p.as_str())
    }

    /// Fields of a use case sheet.
    pub fn sheet(&self, use_case: &str) -> impl Iterator<Item = &SheetField> + '_ {
        let use_case = use_case.to_string();
        self.sheet_fields.iter().filter(move |f| f.use_case == use_case)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn element_types() {
        assert_eq!(ElementType::of("RG-001"), Some(ElementType::Rule));
        assert_eq!(ElementType::of("ADR-0001"), Some(ElementType::Decision));
        assert_eq!(ElementType::of("XX-1"), None);
        assert_eq!(ElementType::Screen.prefix(), "ECR");
        assert_eq!(ElementType::Event.layer(), "01-domaine");
    }

    #[test]
    fn enum_keys_ignore_case_and_separators() {
        assert_eq!(normalize_name("OrderStatus"), normalize_name("order_status"));
    }

    #[test]
    fn related_ignores_matrix_and_works_both_ways() {
        let loc = Location::new("docs/a.md", 1);
        let link = |from: Node, to: &str, kind| Link {
            from,
            to: to.into(),
            kind,
            location: loc.clone(),
        };
        let model = Model {
            links: vec![
                link(Node::Element("UC-001".into()), "RG-002", LinkKind::References),
                link(Node::Element("RG-001".into()), "UC-001", LinkKind::References),
                link(Node::Element("EXI-001".into()), "RG-009", LinkKind::Traces),
                link(Node::Element("UC-001".into()), "RG-009", LinkKind::Traces),
                link(Node::File("x".into()), "UC-001", LinkKind::Illustrates),
            ],
            ..Model::default()
        };
        assert_eq!(model.related("UC-001", ElementType::Rule), ["RG-001", "RG-002"]);
    }
}
