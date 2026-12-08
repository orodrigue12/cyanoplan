//! Markdown: tables, headings and list items.
//!
//! Each element type is defined in one file only (its source of truth). Any
//! other mention of an identifier is a link that starts from the element
//! that owns the line: the table row, the list item or the heading section.

use super::{Sink, clean_title};
use crate::core::DocFile;
use crate::core::ids::{leading, scan};
use crate::model::{ElementType, Format, GlossaryEntry, LinkKind, Model, Node, SheetField};

/// How an element is written where it is defined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// First column of a table row.
    Table,
    /// `## ID — title`
    Heading,
    /// `- ID — title`
    List,
}

pub const GLOSSARY_FILE: &str = "docs/00-vision/glossaire.md";
pub const USE_CASE_SHEETS: &str = "docs/03-uml/cas-utilisation.md";
pub const ADR_DIR: &str = "docs/04-architecture/adr/";
pub const MATRIX_DIR: &str = "docs/99-tracabilite/";

/// Sources of truth: which elements a Markdown file defines, and how.
fn definition_rules(rel: &str) -> &'static [(ElementType, Form)] {
    use ElementType::*;
    match rel {
        "docs/00-vision/vision.md" => &[
            (Objective, Form::Table),
            (NonFunctional, Form::Table),
            (Requirement, Form::Table),
            (Requirement, Form::List),
        ],
        "docs/00-vision/personas.md" => &[(Persona, Form::Heading)],
        "docs/01-domaine/evenements.md" => &[(Event, Form::Table)],
        "docs/02-regles-metier/regles.md" => &[(Rule, Form::Table)],
        USE_CASE_SHEETS => &[(UseCase, Form::Heading)],
        "docs/07-ux-ui/parcours.md" => &[(Screen, Form::Table)],
        _ if rel.starts_with(ADR_DIR) => &[(Decision, Form::Heading)],
        _ => &[],
    }
}

fn defines(rel: &str, id: &str, form: Form) -> Option<ElementType> {
    let kind = ElementType::of(id)?;
    definition_rules(rel)
        .iter()
        .any(|(k, f)| *k == kind && *f == form)
        .then_some(kind)
}

struct Table {
    header: Vec<String>,
    /// The separator line `|---|---|` has been seen.
    started: bool,
}

pub(crate) fn cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().to_string()).collect()
}

pub(crate) fn is_separator(cells: &[String]) -> bool {
    cells
        .iter()
        .all(|c| !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
}

/// Column holding the title of a defined element.
pub(crate) fn title_column(header: &[String]) -> usize {
    let wanted = ["énoncé", "objectif", "exigence", "écran", "événement", "titre", "nom"];
    header
        .iter()
        .position(|h| {
            let h = h.to_lowercase();
            wanted.iter().any(|w| h.starts_with(w))
        })
        .unwrap_or(1)
}

pub fn extract(file: &DocFile, model: &mut Model) -> Format {
    let rel = file.rel.as_str();
    let kind = if rel.starts_with(MATRIX_DIR) {
        LinkKind::Traces
    } else {
        LinkKind::References
    };
    let mut sink = Sink::new(model, rel);
    let mut in_fence = false;
    // Headings that carry an identifier: (level, id).
    let mut sections: Vec<(usize, Option<String>)> = Vec::new();
    let mut table: Option<Table> = None;

    for (i, line) in file.text.lines().enumerate() {
        let n = i + 1;
        let trimmed = line.trim_start();
        let section_owner = sections.iter().rev().find_map(|(_, id)| id.clone());
        let section_node = section_owner.clone().map_or_else(|| sink.file_node(), Node::Element);

        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            table = None;
            continue;
        }
        if in_fence {
            sink.link_all(&section_node, line, kind, n, None);
            continue;
        }

        // Heading
        if let Some(level) = heading_level(trimmed) {
            table = None;
            let text = trimmed[level..].trim();
            let id = leading(text);
            sections.retain(|(l, _)| *l < level);
            sections.push((level, id.clone()));
            if let Some(id) = &id {
                if let Some(k) = defines(rel, id, Form::Heading) {
                    let title = text.trim_start_matches(|c: char| c == '*' || c == '`' || c.is_whitespace());
                    sink.define(id, k, &title[id.len()..], n);
                }
            }
            let from = id.clone().map(Node::Element).unwrap_or(section_node);
            sink.link_all(&from, text, kind, n, id.as_deref());
            continue;
        }

        // Table
        if trimmed.starts_with('|') {
            let row = cells(trimmed);
            // A first line that starts with a defined identifier is a row
            // pasted without its header (e.g. appended at the end of the file).
            let headless = table.is_none()
                && row
                    .first()
                    .and_then(|c| leading(c))
                    .is_some_and(|id| defines(rel, &id, Form::Table).is_some());
            if headless {
                table = Some(Table {
                    header: Vec::new(),
                    started: true,
                });
            }
            let Some(t) = table.as_mut() else {
                table = Some(Table {
                    header: row,
                    started: false,
                });
                sink.link_all(&section_node, line, kind, n, None);
                continue;
            };
            if !t.started && is_separator(&row) {
                t.started = true;
                continue;
            }
            let owner = row.first().and_then(|c| leading(c));
            if let Some(id) = &owner {
                if let Some(k) = defines(rel, id, Form::Table) {
                    let col = title_column(&t.header);
                    let title = row.get(col).map(String::as_str).unwrap_or_default();
                    let title = if col == 0 {
                        &title[id.len().min(title.len())..]
                    } else {
                        title
                    };
                    sink.define(id, k, title, n);
                }
            }
            if rel == GLOSSARY_FILE {
                glossary_row(&mut sink, &t.header, &row, n);
            }
            if rel == USE_CASE_SHEETS && owner.is_none() && row.len() >= 2 {
                if let Some(uc) = section_owner.as_ref().filter(|s| s.starts_with("UC-")) {
                    sink.model.sheet_fields.push(SheetField {
                        use_case: uc.clone(),
                        name: clean_title(&row[0]),
                        value: row[1].clone(),
                        location: sink.loc(n),
                    });
                }
            }
            let from = owner.clone().map(Node::Element).unwrap_or(section_node);
            sink.link_all(&from, line, kind, n, owner.as_deref());
            continue;
        }
        table = None;

        // List item
        if let Some(item) = list_item(trimmed) {
            let owner = leading(item);
            if let Some(id) = &owner {
                if let Some(k) = defines(rel, id, Form::List) {
                    let start = item.find(id.as_str()).unwrap_or(0) + id.len();
                    sink.define(id, k, &item[start..], n);
                }
            }
            let from = owner.clone().map(Node::Element).unwrap_or(section_node);
            sink.link_all(&from, item, kind, n, owner.as_deref());
            continue;
        }

        sink.link_all(&section_node, line, kind, n, None);
    }
    Format::Markdown
}

pub(crate) fn heading_level(line: &str) -> Option<usize> {
    let level = line.chars().take_while(|c| *c == '#').count();
    ((1..=6).contains(&level) && line[level..].starts_with([' ', '\t'])).then_some(level)
}

pub(crate) fn list_item(line: &str) -> Option<&str> {
    let rest = line.strip_prefix(['-', '*', '+'])?;
    rest.starts_with(' ').then(|| rest.trim_start())
}

fn glossary_row(sink: &mut Sink<'_>, header: &[String], row: &[String], line: usize) {
    let col = |name: &str| header.iter().position(|h| h.to_lowercase().starts_with(name));
    let (Some(term_col), Some(forbidden_col)) = (col("terme"), col("synonymes interdits")) else {
        return;
    };
    let term = row.get(term_col).map(|t| clean_title(t)).unwrap_or_default();
    if term.is_empty() {
        return;
    }
    let forbidden = row
        .get(forbidden_col)
        .map(|c| {
            c.split(',')
                .map(|s| s.trim().trim_matches('`').to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let location = sink.loc(line);
    sink.model.glossary.push(GlossaryEntry {
        term,
        forbidden,
        location,
    });
}

/// Identifiers mentioned in a Markdown text outside code blocks.
pub fn ids_outside_code(text: &str) -> Vec<String> {
    let mut in_fence = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
        } else if !in_fence {
            out.extend(scan(line));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::extract::test_support::{defs, links, run};
    use crate::model::{Format, Node};

    #[test]
    fn table_rows_define_in_their_source_of_truth_only() {
        let text = "# Règles\n\n| ID | Type | Énoncé | Spéc |\n|---|---|---|---|\n| RG-001 | Contrainte | Quantité entre 1 et 99 | UC-001 |\n| x | y | RG-002 | z |\n";
        let (m, f) = run("docs/02-regles-metier/regles.md", text);
        assert_eq!(f, Format::Markdown);
        assert_eq!(defs(&m), ["RG-001 \"Quantité entre 1 et 99\" @5"]);
        assert_eq!(
            links(&m),
            ["RG-001 -references-> UC-001 @5", "file -references-> RG-002 @6"]
        );

        let (other, _) = run("docs/autre.md", text);
        assert!(other.definitions.is_empty());
        assert_eq!(links(&other)[0], "RG-001 -references-> UC-001 @5");
    }

    #[test]
    fn headings_define_and_own_their_section() {
        let text = "# Fiches\n\n## UC-001 — Passer une commande\n\n| Champ | Contenu |\n|---|---|\n| Règles | RG-001, RG-002 |\n| Écrans | — |\n\n### Détail\nVoir ECR-001.\n\n## UC-002 — Traiter\n";
        let (m, _) = run("docs/03-uml/cas-utilisation.md", text);
        assert_eq!(
            defs(&m),
            ["UC-001 \"Passer une commande\" @3", "UC-002 \"Traiter\" @13"]
        );
        assert_eq!(
            links(&m),
            [
                "UC-001 -references-> RG-001 @7",
                "UC-001 -references-> RG-002 @7",
                "UC-001 -references-> ECR-001 @11"
            ]
        );
        let fields: Vec<_> = m
            .sheet_fields
            .iter()
            .map(|f| format!("{}:{}={}", f.use_case, f.name, f.value))
            .collect();
        assert_eq!(fields, ["UC-001:Règles=RG-001, RG-002", "UC-001:Écrans=—"]);
    }

    #[test]
    fn a_row_without_header_still_defines() {
        let (m, _) = run(
            "docs/02-regles-metier/regles.md",
            "## Questions\n\n- [ ] x\n| RG-008 | Contrainte | Nouvelle |\n",
        );
        assert_eq!(defs(&m), ["RG-008 \"Contrainte\" @4"]);
    }

    #[test]
    fn list_items_define_requirements_and_tables_define_objectives() {
        let text = "## 3\n| ID | Objectif | Indicateur |\n|---|---|---|\n| OBJ-01 | Réduire les erreurs | % |\n\n- EXI-001 — Passer une commande (PER-02)\n- Autre\n\n| ID | Catégorie | Exigence |\n|---|---|---|\n| ENF-001 | Perf | Catalogue < 1 s |\n";
        let (m, _) = run("docs/00-vision/vision.md", text);
        assert_eq!(
            defs(&m),
            [
                "OBJ-01 \"Réduire les erreurs\" @4",
                "EXI-001 \"Passer une commande (PER-02)\" @6",
                "ENF-001 \"Catalogue < 1 s\" @11"
            ]
        );
        assert_eq!(links(&m), ["EXI-001 -references-> PER-02 @6"]);
    }

    #[test]
    fn code_blocks_are_links_but_never_definitions() {
        let text = "## PER-01 — Awa\n```mermaid\nA --> ECR-001\n```\n```\n## PER-02 — faux\n```\n";
        let (m, _) = run("docs/00-vision/personas.md", text);
        assert_eq!(defs(&m), ["PER-01 \"Awa\" @1"]);
        assert_eq!(
            links(&m),
            ["PER-01 -references-> ECR-001 @3", "PER-01 -references-> PER-02 @6"]
        );
    }

    #[test]
    fn matrix_links_are_traces() {
        let text = "| Exigence | UC |\n|---|---|\n| EXI-001 Passer | UC-001 |\n";
        let (m, _) = run("docs/99-tracabilite/matrice.md", text);
        assert_eq!(links(&m), ["EXI-001 -traces-> UC-001 @3"]);
        assert!(m.definitions.is_empty());
    }

    #[test]
    fn adr_headings_and_glossary() {
        let (m, _) = run(
            "docs/04-architecture/adr/0002-x.md",
            "# ADR-0002 — Pile technique\n- **Réf. :** ENF-001\n",
        );
        assert_eq!(defs(&m), ["ADR-0002 \"Pile technique\" @1"]);
        assert_eq!(m.links[0].from, Node::Element("ADR-0002".into()));

        let (m, _) = run("docs/00-vision/modele.md", "# ADR-XXXX — Titre\n");
        assert!(m.definitions.is_empty());

        let g = "| Terme | Définition | Nom dans le code | Synonymes interdits |\n|---|---|---|---|\n| Commande | x | `Order` | panier, achat |\n| Boutique | y | `Shop` | |\n";
        let (m, _) = run("docs/00-vision/glossaire.md", g);
        assert_eq!(m.glossary.len(), 2);
        assert_eq!(m.glossary[0].term, "Commande");
        assert_eq!(m.glossary[0].forbidden, ["panier", "achat"]);
        assert!(m.glossary[1].forbidden.is_empty());
    }
}
