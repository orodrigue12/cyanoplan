//! The forbidden synonyms listed in the glossary are not used in the prose
//! of the design: Markdown outside code blocks, and Gherkin. A synonym that
//! is itself a term of the glossary is ignored (it has its own meaning).

use regex::Regex;

use super::Context;
use crate::core::Finding;
use crate::extract::markdown::GLOSSARY_FILE;
use crate::i18n::Message;
use crate::model::{Format, Location};

pub const ID: &str = "forbidden-term";

pub fn run(ctx: &Context<'_>) -> Vec<Finding> {
    let glossary = &ctx.model.glossary;
    let terms: Vec<String> = glossary.iter().map(|g| g.term.to_lowercase()).collect();
    let mut patterns: Vec<(Regex, &str, &str)> = Vec::new();
    for entry in glossary {
        for synonym in &entry.forbidden {
            if terms.contains(&synonym.to_lowercase()) {
                continue;
            }
            if let Ok(re) = Regex::new(&format!(r"(?i)\b{}\b", regex::escape(synonym))) {
                patterns.push((re, synonym, &entry.term));
            }
        }
    }
    if patterns.is_empty() {
        return Vec::new();
    }

    let mut findings = Vec::new();
    for (rel, format) in &ctx.model.files {
        if rel == GLOSSARY_FILE || !matches!(format, Format::Markdown | Format::Gherkin) {
            continue;
        }
        let Some(doc) = ctx.project.docs().iter().find(|d| &d.rel == rel) else {
            continue;
        };
        let mut in_fence = false;
        for (i, line) in doc.text.lines().enumerate() {
            let t = line.trim_start();
            if *format == Format::Markdown && (t.starts_with("```") || t.starts_with("~~~")) {
                in_fence = !in_fence;
                continue;
            }
            if in_fence {
                continue;
            }
            for (re, synonym, term) in &patterns {
                if re.is_match(line) {
                    let at = Location::new(rel, i + 1);
                    let message = Message::ForbiddenTerm {
                        synonym: (*synonym).to_string(),
                        term: (*term).to_string(),
                        at: at.to_string(),
                    };
                    findings.push(Finding::new(ID, message).at(at));
                }
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;

    const GLOSSARY: (&str, &str) = (
        GLOSSARY_FILE,
        "| Terme | Définition | Nom dans le code | Synonymes interdits |\n|---|---|---|---|\n| Commande | x | `Order` | panier, achat |\n| Panier | y | `Cart` | |\n| Statut | z | `Status` | état de commande |\n",
    );

    #[test]
    fn clean_prose_passes() {
        let t = TestProject::new(&[
            GLOSSARY,
            (
                "docs/a.md",
                "Le panier devient une commande.\nUne machine à états.\n```\nachat\n```\n",
            ),
            ("docs/b.feature", "Scénario: la commande est soumise\n"),
            ("docs/c.yaml", "description: achat\n"),
            ("docs/d.puml", "' achat\n"),
        ]);
        assert!(t.run(run).is_empty());
    }

    #[test]
    fn reports_each_use() {
        let t = TestProject::new(&[
            GLOSSARY,
            (
                "docs/a.md",
                "Un Achat validé.\nachats (pluriel ignoré)\nL'État de commande change.\n",
            ),
            ("docs/b.feature", "Alors l'achat est créé\n"),
        ]);
        assert_eq!(
            t.texts(run),
            [
                "« achat » est un synonyme interdit de « Commande » (glossaire) : docs/a.md:1",
                "« état de commande » est un synonyme interdit de « Statut » (glossaire) : docs/a.md:3",
                "« achat » est un synonyme interdit de « Commande » (glossaire) : docs/b.feature:1",
            ]
        );
    }
}
