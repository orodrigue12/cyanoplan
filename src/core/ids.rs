//! Extraction of traceability identifiers (`RG-001`, `UC-002`…) from text.

use regex::Regex;

/// Identifiers defined in the first column of a Markdown table:
/// lines starting with `| PREFIX-123`. Order of first appearance, no duplicates.
pub fn table_ids(text: &str, prefix: &str) -> Vec<String> {
    let re = Regex::new(&format!(r"(?m)^\|\s*({}-[0-9]+)(?-u:\b)", regex::escape(prefix))).expect("valid regex");
    unique(re.captures_iter(text).map(|c| c[1].to_string()))
}

/// Every identifier `PREFIX-123` found anywhere in the text, as whole words.
pub fn all_ids(text: &str, prefix: &str) -> Vec<String> {
    let re = Regex::new(&format!(r"(?-u:\b)({}-[0-9]+)(?-u:\b)", regex::escape(prefix))).expect("valid regex");
    unique(re.captures_iter(text).map(|c| c[1].to_string()))
}

/// Keeps the first occurrence of each value, in order.
pub fn unique(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in values {
        if !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_ids_reads_first_column_only() {
        let text = "| ID | x |\n|---|---|\n| RG-001 | a RG-009 |\n|RG-002| b |\n| RG-001 | dup |\nRG-003 not a row\n| RG-0045x | no |";
        assert_eq!(table_ids(text, "RG"), ["RG-001", "RG-002"]);
        assert!(table_ids("", "RG").is_empty());
    }

    #[test]
    fn all_ids_needs_word_boundaries() {
        let text = "UC-001 and xUC-002 and UC-003é and UC-001 (UC-004)";
        assert_eq!(all_ids(text, "UC"), ["UC-001", "UC-003", "UC-004"]);
    }
}
