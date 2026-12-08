//! Traceability matrix generated from the model (`cyanoplan trace`).
//!
//! The table lives between two markers in `matrice.md`; everything outside
//! the markers (introduction, manual notes) is kept as it is.

use crate::core::ids::{scan, sort_key};
use crate::i18n::Catalog;
use crate::model::{ElementType, LinkKind, Model};

pub const MATRIX_FILE: &str = "docs/99-tracabilite/matrice.md";
pub const START: &str = "<!-- cyanoplan:matrice:début -->";
pub const END: &str = "<!-- cyanoplan:matrice:fin -->";

/// One line of the matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub requirement: String,
    pub use_cases: Vec<String>,
    pub rules: Vec<String>,
    pub entities: Vec<String>,
    pub screens: Vec<String>,
    pub operations: Vec<String>,
    /// `(feature file name, rules it tests)`.
    pub tests: Vec<(String, Vec<String>)>,
}

/// Rows of the matrix: one per requirement (EXI), then one per use case
/// that no requirement covers.
pub fn rows(model: &Model) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut covered: Vec<String> = Vec::new();
    for exi in model.elements_of(ElementType::Requirement) {
        let ucs = model.related(&exi.id, ElementType::UseCase);
        covered.extend(ucs.iter().cloned());
        let label = if exi.title.is_empty() {
            exi.id.clone()
        } else {
            format!("{} {}", exi.id, exi.title)
        };
        rows.push(row(model, label, ucs));
    }
    for uc in model.elements_of(ElementType::UseCase) {
        if covered.contains(&uc.id) {
            continue;
        }
        let label = model
            .sheet(&uc.id)
            .find(|f| f.name.to_lowercase().starts_with("exigence"))
            .map(|f| f.value.trim().to_string())
            .filter(|v| !v.is_empty() && scan(v).is_empty())
            .unwrap_or_else(|| "—".to_string());
        rows.push(row(model, label, vec![uc.id.clone()]));
    }
    rows
}

fn row(model: &Model, requirement: String, use_cases: Vec<String>) -> Row {
    let collect = |kind: ElementType| {
        let mut out: Vec<String> = use_cases.iter().flat_map(|uc| model.related(uc, kind)).collect();
        out.sort_by_key(|i| sort_key(i));
        out.dedup();
        out
    };
    let rules = collect(ElementType::Rule);
    let operations = model
        .operations
        .iter()
        .filter(|op| op.mentions.iter().any(|m| use_cases.contains(m)))
        .map(|op| op.id.clone())
        .fold(Vec::new(), |mut acc, id| {
            if !acc.contains(&id) {
                acc.push(id);
            }
            acc
        });
    let mut tests: Vec<(String, Vec<String>)> = Vec::new();
    for link in model
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Tests && rules.contains(&l.to))
    {
        let name = link
            .location
            .file
            .rsplit('/')
            .next()
            .unwrap_or(&link.location.file)
            .to_string();
        match tests.iter_mut().find(|(f, _)| *f == name) {
            Some((_, ids)) if !ids.contains(&link.to) => ids.push(link.to.clone()),
            Some(_) => {}
            None => tests.push((name, vec![link.to.clone()])),
        }
    }
    tests.sort();
    for (_, ids) in &mut tests {
        ids.sort_by_key(|i| sort_key(i));
    }
    Row {
        requirement,
        rules,
        entities: collect(ElementType::Entity),
        screens: collect(ElementType::Screen),
        operations,
        tests,
        use_cases,
    }
}

fn cell(values: &[String]) -> String {
    if values.is_empty() {
        "—".to_string()
    } else {
        values.join(", ")
    }
}

/// The generated block, markers included.
pub fn render_block(model: &Model, cat: &dyn Catalog) -> (String, usize) {
    let rows = rows(model);
    let headers = cat.matrix_headers();
    let mut out = format!(
        "{START}\n| {} |\n|{}\n",
        headers.join(" | "),
        "---|".repeat(headers.len())
    );
    for r in &rows {
        let ops: Vec<String> = r.operations.iter().map(|o| format!("`{o}`")).collect();
        let tests: Vec<String> = r
            .tests
            .iter()
            .map(|(f, ids)| {
                let tags: Vec<String> = ids.iter().map(|i| format!("@{i}")).collect();
                format!("`{f}` {}", tags.join(", "))
            })
            .collect();
        let cells = [
            r.requirement.clone(),
            cell(&r.use_cases),
            cell(&r.rules),
            cell(&r.entities),
            cell(&r.screens),
            cell(&ops),
            if tests.is_empty() {
                "—".to_string()
            } else {
                tests.join(" ; ")
            },
        ];
        out.push_str(&format!("| {} |\n", cells.join(" | ")));
    }
    out.push_str(END);
    (out, rows.len())
}

/// The block currently in the file, markers included, if both markers exist.
pub fn current_block(text: &str) -> Option<String> {
    let start = text.find(START)?;
    let end = text[start..].find(END)? + start + END.len();
    Some(text[start..end].replace("\r\n", "\n"))
}

/// New content of the matrix file with `block` in place of the old one.
/// Without markers, the first Markdown table is replaced; without a table,
/// the block is appended. A missing file gets a complete new document.
pub fn update(text: Option<&str>, block: &str, cat: &dyn Catalog) -> String {
    let Some(text) = text.filter(|t| !t.trim().is_empty()) else {
        return cat.matrix_document(block);
    };
    if let (Some(start), Some(_)) = (text.find(START), current_block(text)) {
        let end = text[start..].find(END).expect("checked") + start + END.len();
        return format!("{}{}{}", &text[..start], block, &text[end..]);
    }
    let lines: Vec<&str> = text.lines().collect();
    if let Some(first) = lines.iter().position(|l| l.trim_start().starts_with('|')) {
        let last = first
            + lines[first..]
                .iter()
                .take_while(|l| l.trim_start().starts_with('|'))
                .count();
        let mut out: Vec<&str> = lines[..first].to_vec();
        out.push(block);
        out.extend_from_slice(&lines[last..]);
        let mut s = out.join("\n");
        if text.ends_with('\n') {
            s.push('\n');
        }
        return s;
    }
    let sep = if text.ends_with('\n') { "\n" } else { "\n\n" };
    format!("{text}{sep}{block}\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::DocFile;
    use crate::extract::extract_file;
    use crate::i18n::French;

    fn model(files: &[(&str, &str)]) -> Model {
        let mut m = Model::default();
        for (rel, text) in files {
            extract_file(
                &DocFile {
                    rel: rel.to_string(),
                    text: text.to_string(),
                },
                &mut m,
            );
        }
        m
    }

    fn sample() -> Model {
        model(&[
            (
                "docs/00-vision/vision.md",
                "- EXI-001 — Passer une commande\n- EXI-002 — Rien\n",
            ),
            (
                "docs/03-uml/cas-utilisation.md",
                "## UC-001 — Passer\n| Champ | Contenu |\n|---|---|\n| Exigences | EXI-001 |\n| Règles | RG-002, RG-001 |\n| Entités | ENT-001 |\n| Écrans | ECR-001 |\n\n## UC-004 — Expirer\n| Champ | Contenu |\n|---|---|\n| Exigences | — (traitement automatique) |\n| Règles | RG-006 |\n",
            ),
            (
                "docs/02-regles-metier/features/commande.feature",
                "@RG-001\nScénario: a\n@RG-006 @RG-002\nScénario: b\n",
            ),
            (
                "docs/06-api/openapi.yaml",
                "openapi: 3.1.0\npaths:\n  /orders:\n    post:\n      operationId: submitOrder\n      summary: Soumettre (UC-001)\n",
            ),
            (
                "docs/99-tracabilite/matrice.md",
                "| EXI-002 | UC-009 |\n|---|---|\n| EXI-002 | UC-009 |\n",
            ),
        ])
    }

    #[test]
    fn rows_follow_use_case_sheets() {
        let rows = rows(&sample());
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].requirement, "EXI-001 Passer une commande");
        assert_eq!(rows[0].use_cases, ["UC-001"]);
        assert_eq!(rows[0].rules, ["RG-001", "RG-002"]);
        assert_eq!(rows[0].entities, ["ENT-001"]);
        assert_eq!(rows[0].screens, ["ECR-001"]);
        assert_eq!(rows[0].operations, ["submitOrder"]);
        assert_eq!(
            rows[0].tests,
            [(
                "commande.feature".to_string(),
                vec!["RG-001".to_string(), "RG-002".to_string()]
            )]
        );
        assert!(rows[1].use_cases.is_empty(), "the matrix itself is not a source");
        assert_eq!(rows[2].requirement, "— (traitement automatique)");
        assert_eq!(rows[2].use_cases, ["UC-004"]);
    }

    #[test]
    fn block_rendering() {
        let (block, n) = render_block(&sample(), &French);
        assert_eq!(n, 3);
        assert!(block.starts_with(START));
        assert!(block.ends_with(END));
        assert!(block.contains(
            "| EXI-001 Passer une commande | UC-001 | RG-001, RG-002 | ENT-001 | ECR-001 | `submitOrder` | `commande.feature` @RG-001, @RG-002 |"
        ));
        assert!(block.contains("| EXI-002 Rien | — | — | — | — | — | — |"));
    }

    #[test]
    fn update_keeps_text_outside_markers() {
        let old = format!("# M\n\nIntro\n\n{START}\n| old |\n{END}\n\n## Notes manuelles\n\nÀ garder.\n");
        let new = update(Some(&old), &format!("{START}\nNEW\n{END}"), &French);
        assert_eq!(
            new,
            format!("# M\n\nIntro\n\n{START}\nNEW\n{END}\n\n## Notes manuelles\n\nÀ garder.\n")
        );
        assert_eq!(current_block(&new).unwrap(), format!("{START}\nNEW\n{END}"));
    }

    #[test]
    fn update_without_markers_replaces_first_table_or_appends() {
        let block = format!("{START}\nB\n{END}");
        let new = update(Some("# M\n\n| a |\n|---|\n| x |\n\nFin\n"), &block, &French);
        assert_eq!(new, format!("# M\n\n{block}\n\nFin\n"));
        let new = update(Some("# M\n"), &block, &French);
        assert_eq!(new, format!("# M\n\n{block}\n"));
        let new = update(None, &block, &French);
        assert!(new.contains("## Notes manuelles") && new.contains(&block));
        assert_eq!(current_block("pas de marqueur"), None);
    }
}
