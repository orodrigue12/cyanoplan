//! `cyanoplan add <type> "Titre"`: adds an element to its source of truth
//! with the next free identifier.
//!
//! Identifiers are never reused: the next one follows the highest number
//! found anywhere in the design (definitions and references alike).
//! Nothing is invented beyond the identifier and the title: other cells are
//! `—` or `à compléter`, so the checks keep pointing at what is missing.

use crate::core::Project;
use crate::core::date::today_utc;
use crate::core::fs::slugify;
use crate::core::ids::leading;
use crate::extract::markdown::{cells, heading_level, list_item, title_column};
use crate::model::{ElementType, Model};

/// What `add` does to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEdit {
    pub rel: String,
    /// Current content; `None` for a new file.
    pub before: Option<String>,
    pub after: String,
}

/// The result of `add`, before anything is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub id: String,
    pub edits: Vec<FileEdit>,
}

/// Why an element cannot be added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddError {
    UnknownType(String),
    EmptyTitle,
    /// The source-of-truth file does not exist.
    MissingFile(String),
    /// The file has no element of this type to copy the shape from.
    NoModel {
        prefix: String,
        file: String,
    },
}

pub const RULES_FILE: &str = "docs/02-regles-metier/regles.md";
pub const VISION_FILE: &str = "docs/00-vision/vision.md";
pub const PERSONAS_FILE: &str = "docs/00-vision/personas.md";
pub const EVENTS_FILE: &str = "docs/01-domaine/evenements.md";
pub const SHEETS_FILE: &str = "docs/03-uml/cas-utilisation.md";
pub const DIAGRAM_FILE: &str = "docs/03-uml/cas-utilisation.puml";
pub const CLASSES_FILE: &str = "docs/03-uml/classes.puml";
pub const SCREENS_FILE: &str = "docs/07-ux-ui/parcours.md";
pub const ADR_DIR: &str = "docs/04-architecture/adr";
const ADR_MODEL: &str = "docs/04-architecture/adr/0000-modele.md";

const TODO: &str = "à compléter";

/// Element type from the name given on the command line (`rg`, `RG`, `uc`…).
pub fn parse_type(name: &str) -> Option<ElementType> {
    let upper = name.to_ascii_uppercase();
    ElementType::ALL.into_iter().find(|t| t.prefix() == upper)
}

/// Number of digits of identifiers of a type (`OBJ-01`, `RG-001`, `ADR-0001`).
fn width(kind: ElementType) -> usize {
    match kind {
        ElementType::Objective | ElementType::Persona => 2,
        ElementType::Decision => 4,
        _ => 3,
    }
}

/// The next free identifier of a type.
pub fn next_id(model: &Model, kind: ElementType) -> String {
    let prefix = kind.prefix();
    let numbers = model
        .definitions
        .iter()
        .map(|e| e.id.as_str())
        .chain(model.links.iter().map(|l| l.to.as_str()))
        .filter_map(|id| id.strip_prefix(prefix)?.strip_prefix('-')?.parse::<u64>().ok());
    let next = numbers.max().map_or(1, |n| n + 1);
    format!("{prefix}-{next:0w$}", w = width(kind))
}

/// Plans the addition of an element; nothing is written.
pub fn plan(project: &Project, model: &Model, kind_name: &str, title: &str) -> Result<Plan, AddError> {
    let kind = parse_type(kind_name).ok_or_else(|| AddError::UnknownType(kind_name.to_string()))?;
    let title = title.trim();
    if title.is_empty() {
        return Err(AddError::EmptyTitle);
    }
    let id = next_id(model, kind);
    let read = |rel: &str| {
        if project.exists(rel) {
            Ok(project.read(rel).replace("\r\n", "\n"))
        } else {
            Err(AddError::MissingFile(rel.to_string()))
        }
    };
    let edit = |rel: &str, after: String| -> Result<FileEdit, AddError> {
        Ok(FileEdit {
            rel: rel.to_string(),
            before: Some(read(rel)?),
            after,
        })
    };
    let edits = match kind {
        ElementType::Objective | ElementType::Requirement | ElementType::NonFunctional => {
            vec![edit(
                VISION_FILE,
                add_row(&read(VISION_FILE)?, kind, &id, title, VISION_FILE)?,
            )?]
        }
        ElementType::Rule => vec![edit(
            RULES_FILE,
            add_row(&read(RULES_FILE)?, kind, &id, title, RULES_FILE)?,
        )?],
        ElementType::Event => vec![edit(
            EVENTS_FILE,
            add_row(&read(EVENTS_FILE)?, kind, &id, title, EVENTS_FILE)?,
        )?],
        ElementType::Screen => vec![edit(
            SCREENS_FILE,
            add_row(&read(SCREENS_FILE)?, kind, &id, title, SCREENS_FILE)?,
        )?],
        ElementType::Persona => {
            vec![edit(
                PERSONAS_FILE,
                add_section(&read(PERSONAS_FILE)?, kind, &id, title, PERSONAS_FILE)?,
            )?]
        }
        ElementType::UseCase => {
            let mut edits = vec![edit(
                SHEETS_FILE,
                add_section(&read(SHEETS_FILE)?, kind, &id, title, SHEETS_FILE)?,
            )?];
            if project.exists(DIAGRAM_FILE) {
                edits.push(edit(
                    DIAGRAM_FILE,
                    add_use_case_to_diagram(&read(DIAGRAM_FILE)?, &id, title),
                )?);
            }
            edits
        }
        ElementType::Entity => vec![edit(CLASSES_FILE, add_class(&read(CLASSES_FILE)?, &id, title))?],
        ElementType::Decision => {
            let model_text = if project.exists(ADR_MODEL) {
                project.read(ADR_MODEL)
            } else {
                default_adr_model()
            };
            let number = &id["ADR-".len()..];
            let rel = format!("{ADR_DIR}/{number}-{}.md", slugify(title).replace('_', "-"));
            vec![FileEdit {
                rel,
                before: None,
                after: new_adr(&model_text, &id, title),
            }]
        }
    };
    Ok(Plan { id, edits })
}

/// Index of the last line defining an element of this type (table row or
/// list item whose first identifier has the prefix).
fn last_definition(lines: &[&str], prefix: &str) -> Option<usize> {
    lines.iter().rposition(|l| {
        let t = l.trim_start();
        let first = if t.starts_with('|') {
            cells(t).first().and_then(|c| leading(c))
        } else {
            list_item(t).and_then(leading)
        };
        first.is_some_and(|id| id.split_once('-').is_some_and(|(p, _)| p == prefix))
    })
}

fn join(lines: &[String], trailing_newline: bool) -> String {
    let mut s = lines.join("\n");
    if trailing_newline {
        s.push('\n');
    }
    s
}

/// Adds a table row (or a list item) after the last element of the type.
fn add_row(text: &str, kind: ElementType, id: &str, title: &str, file: &str) -> Result<String, AddError> {
    let lines: Vec<&str> = text.lines().collect();
    let at = last_definition(&lines, kind.prefix()).ok_or_else(|| AddError::NoModel {
        prefix: kind.prefix().to_string(),
        file: file.to_string(),
    })?;
    let model = lines[at].trim_start();
    let indent = &lines[at][..lines[at].len() - model.len()];
    let new_line = if model.starts_with('|') {
        let header_at = (0..=at)
            .rev()
            .take_while(|i| lines[*i].trim_start().starts_with('|'))
            .last()
            .unwrap_or(at);
        let header = cells(lines[header_at]);
        let title_col = title_column(&header);
        let row: Vec<String> = (0..cells(model).len())
            .map(|i| {
                let h = header.get(i).map(|h| h.to_lowercase()).unwrap_or_default();
                if i == 0 {
                    id.to_string()
                } else if i == title_col {
                    title.to_string()
                } else if h.starts_with("statut") {
                    "draft".to_string()
                } else {
                    "—".to_string()
                }
            })
            .collect();
        format!("{indent}| {} |", row.join(" | "))
    } else {
        let marker = &model[..model.len() - list_item(model).map_or(0, str::len)];
        format!("{indent}{marker}{id} — {title}")
    };
    let mut out: Vec<String> = lines.iter().map(|l| (*l).to_string()).collect();
    out.insert(at + 1, new_line);
    Ok(join(&out, text.ends_with('\n')))
}

/// Adds a heading section (`## PER-03 — Titre`) after the last one of the
/// type, with the field names of that last section and empty values.
fn add_section(text: &str, kind: ElementType, id: &str, title: &str, file: &str) -> Result<String, AddError> {
    let lines: Vec<&str> = text.lines().collect();
    let is_own_heading = |l: &str| {
        heading_level(l.trim_start()).is_some_and(|lvl| {
            leading(l.trim_start()[lvl..].trim()).is_some_and(|i| i.starts_with(&format!("{}-", kind.prefix())))
        })
    };
    let start = lines
        .iter()
        .rposition(|l| is_own_heading(l))
        .ok_or_else(|| AddError::NoModel {
            prefix: kind.prefix().to_string(),
            file: file.to_string(),
        })?;
    let level = heading_level(lines[start].trim_start()).unwrap_or(2);
    let end = lines[start + 1..]
        .iter()
        .position(|l| heading_level(l.trim_start()).is_some_and(|lv| lv <= level))
        .map_or(lines.len(), |i| start + 1 + i);
    // Field names: first column of the first table of the section.
    let fields: Vec<String> = lines[start..end]
        .iter()
        .filter(|l| l.trim_start().starts_with('|'))
        .map(|l| cells(l))
        .filter(|c| !crate::extract::markdown::is_separator(c))
        .skip(1) // header
        .filter(|c| c.len() >= 2 && !c[0].is_empty())
        .map(|c| c[0].clone())
        .collect();
    let header = lines[start..end]
        .iter()
        .find(|l| l.trim_start().starts_with('|'))
        .map(|l| cells(l));
    let mut section = vec![format!("{} {id} — {title}", "#".repeat(level)), String::new()];
    if let Some(header) = header.filter(|_| !fields.is_empty()) {
        let head: String = header
            .iter()
            .map(|c| {
                if c.is_empty() {
                    " |".to_string()
                } else {
                    format!(" {c} |")
                }
            })
            .collect();
        section.push(format!("|{head}"));
        section.push(format!("|{}", "---|".repeat(header.len())));
        for f in &fields {
            section.push(format!("| {f} | {TODO} |"));
        }
    } else {
        section.push(TODO.to_string());
    }
    section.push(String::new());
    let mut out: Vec<String> = lines[..end].iter().map(|l| (*l).to_string()).collect();
    if out.last().is_some_and(|l| !l.trim().is_empty()) {
        out.push(String::new());
    }
    out.extend(section);
    out.extend(lines[end..].iter().map(|l| (*l).to_string()));
    while out.last().is_some_and(|l| l.is_empty()) && end == lines.len() {
        out.pop();
    }
    Ok(join(&out, true))
}

/// Adds `usecase "UC-005\nTitre" as UC5` after the last use case of the diagram,
/// or before `@enduml`.
fn add_use_case_to_diagram(text: &str, id: &str, title: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let number: u64 = id["UC-".len()..].parse().unwrap_or(0);
    let last = lines
        .iter()
        .rposition(|l| l.trim_start().starts_with("usecase ") && l.contains("UC-"));
    let (at, indent) = match last {
        Some(i) => (i + 1, &lines[i][..lines[i].len() - lines[i].trim_start().len()]),
        None => (
            lines
                .iter()
                .rposition(|l| l.trim_start().starts_with("@enduml"))
                .unwrap_or(lines.len()),
            "",
        ),
    };
    let mut out: Vec<String> = lines.iter().map(|l| (*l).to_string()).collect();
    out.insert(at, format!("{indent}usecase \"{id}\\n{title}\" as UC{number}"));
    join(&out, text.ends_with('\n'))
}

/// Class name from a title: `Ligne de commande` → `LigneDeCommande`.
fn class_name(title: &str) -> String {
    slugify(title)
        .split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

/// Adds `class Nom <<ENT-004>> {}` before `@enduml`.
fn add_class(text: &str, id: &str, title: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .rposition(|l| l.trim_start().starts_with("@enduml"))
        .unwrap_or(lines.len());
    let mut out: Vec<String> = lines.iter().map(|l| (*l).to_string()).collect();
    let block = [
        format!("class {} <<{id}>> {{", class_name(title)),
        format!("  ' {title} : attributs {TODO}"),
        "}".to_string(),
    ];
    let mut insert: Vec<String> = Vec::new();
    if at > 0 && !lines[at - 1].trim().is_empty() {
        insert.push(String::new());
    }
    insert.extend(block);
    out.splice(at..at, insert);
    join(&out, text.ends_with('\n'))
}

fn default_adr_model() -> String {
    "# ADR-XXXX — Titre court de la décision\n\n- **Statut :** proposé\n- **Date :** AAAA-MM-JJ\n- **Décideurs :**\n- **Réf. :**\n\n## Contexte et problème\n\n## Options envisagées\n\n## Décision\n\n## Conséquences\n".to_string()
}

/// A new ADR from the project's model (`0000-modele.md`).
fn new_adr(model: &str, id: &str, title: &str) -> String {
    model
        .replace("\r\n", "\n")
        .lines()
        .map(|l| {
            if l.starts_with("# ") {
                format!("# {id} — {title}")
            } else if l.starts_with("- **Statut :**") {
                "- **Statut :** proposé".to_string()
            } else if l.starts_with("- **Date :**") {
                format!("- **Date :** {}", today_utc())
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// Lines added by an edit, for `--dry-run` (edits only insert or change a
/// block of lines).
pub fn added_lines(edit: &FileEdit) -> Vec<String> {
    let after: Vec<&str> = edit.after.lines().collect();
    let Some(before) = &edit.before else {
        return after.iter().map(|l| (*l).to_string()).collect();
    };
    let before: Vec<&str> = before.lines().collect();
    let prefix = before.iter().zip(&after).take_while(|(a, b)| a == b).count();
    let suffix = before[prefix..]
        .iter()
        .rev()
        .zip(after[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    after[prefix..after.len() - suffix]
        .iter()
        .map(|l| (*l).to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::extract::extract;

    fn plan_for(files: &[(&str, &str)], kind: &str, title: &str) -> Result<Plan, AddError> {
        let t = TestProject::new(files);
        let project = t.load();
        plan(&project, &extract(&project), kind, title)
    }

    const RULES: &str = "# Règles\n\n| ID | Type | Énoncé | Source | Statut |\n|---|---|---|---|---|\n| RG-001 | Contrainte | A | x | draft |\n| RG-002 | Calcul | B | y | validated |\n\n## Questions ouvertes\n\n- [ ] RG-009 citée ici\n";

    #[test]
    fn next_id_never_reuses_a_cited_number() {
        let p = plan_for(&[(RULES_FILE, RULES)], "rg", "Nouvelle règle").unwrap();
        assert_eq!(p.id, "RG-010");
        assert_eq!(
            added_lines(&p.edits[0]),
            ["| RG-010 | — | Nouvelle règle | — | draft |"]
        );
        assert!(
            p.edits[0]
                .after
                .contains("| RG-002 | Calcul | B | y | validated |\n| RG-010 |")
        );
    }

    #[test]
    fn list_items_and_widths() {
        let vision = "## Périmètre\n- EXI-001 — A\n- EXI-002 — B\n\n| ID | Objectif |\n|---|---|\n| OBJ-01 | X |\n";
        let p = plan_for(&[(VISION_FILE, vision)], "exi", "C").unwrap();
        assert_eq!(added_lines(&p.edits[0]), ["- EXI-003 — C"]);
        let p = plan_for(&[(VISION_FILE, vision)], "OBJ", "Y").unwrap();
        assert_eq!(added_lines(&p.edits[0]), ["| OBJ-02 | Y |"]);
    }

    #[test]
    fn use_case_gets_a_sheet_and_a_place_in_the_diagram() {
        let sheets = "# Fiches\n\n## UC-001 — A\n\n| Champ | Contenu |\n|---|---|\n| Acteur principal | Client |\n| Règles | RG-001 |\n\nTexte.\n";
        let diagram = "@startuml\nrectangle x {\n  usecase \"UC-001\\nA\" as UC1\n}\n@enduml\n";
        let p = plan_for(
            &[(SHEETS_FILE, sheets), (DIAGRAM_FILE, diagram)],
            "uc",
            "Annuler une commande",
        )
        .unwrap();
        assert_eq!(p.id, "UC-002");
        assert_eq!(
            added_lines(&p.edits[0]),
            [
                "",
                "## UC-002 — Annuler une commande",
                "",
                "| Champ | Contenu |",
                "|---|---|",
                "| Acteur principal | à compléter |",
                "| Règles | à compléter |"
            ]
        );
        assert_eq!(
            added_lines(&p.edits[1]),
            ["  usecase \"UC-002\\nAnnuler une commande\" as UC2"]
        );
        // The new sheet is read back as a definition.
        let t = TestProject::new(&[(SHEETS_FILE, &p.edits[0].after)]);
        let m = extract(&t.load());
        assert!(m.is_defined("UC-002"));
    }

    #[test]
    fn persona_section_goes_before_the_next_heading() {
        let personas =
            "# P\n\n## PER-01 — Awa\n\n| | |\n|---|---|\n| Rôle | Gérante |\n\n## Questions ouvertes\n\n- [ ] \n";
        let p = plan_for(&[(PERSONAS_FILE, personas)], "per", "Kader, livreur").unwrap();
        assert!(p.edits[0].after.contains("| Rôle | Gérante |\n\n## PER-02 — Kader, livreur\n\n| | |\n|---|---|\n| Rôle | à compléter |\n\n## Questions ouvertes"), "{}", p.edits[0].after);
    }

    #[test]
    fn entity_and_adr() {
        let classes = "@startuml\nclass Order <<ENT-001>> {\n}\n@enduml\n";
        let p = plan_for(&[(CLASSES_FILE, classes)], "ent", "Ligne de livraison").unwrap();
        assert_eq!(p.id, "ENT-002");
        assert!(p.edits[0].after.contains("class LigneDeLivraison <<ENT-002>> {"));
        assert!(p.edits[0].after.ends_with("}\n@enduml\n"));

        let p = plan_for(
            &[("docs/04-architecture/adr/0001-x.md", "# ADR-0001 — X\n")],
            "adr",
            "Choix du cache",
        )
        .unwrap();
        assert_eq!(p.edits[0].rel, "docs/04-architecture/adr/0002-choix-du-cache.md");
        assert!(p.edits[0].before.is_none());
        assert!(
            p.edits[0]
                .after
                .starts_with("# ADR-0002 — Choix du cache\n\n- **Statut :** proposé\n")
        );
    }

    #[test]
    fn errors() {
        assert_eq!(plan_for(&[], "xyz", "a"), Err(AddError::UnknownType("xyz".into())));
        assert_eq!(plan_for(&[], "rg", "  "), Err(AddError::EmptyTitle));
        assert_eq!(plan_for(&[], "rg", "a"), Err(AddError::MissingFile(RULES_FILE.into())));
        assert_eq!(
            plan_for(&[(RULES_FILE, "# vide\n")], "rg", "a"),
            Err(AddError::NoModel {
                prefix: "RG".into(),
                file: RULES_FILE.into()
            })
        );
    }
}
