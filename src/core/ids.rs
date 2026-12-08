//! Extraction of traceability identifiers (`RG-001`, `UC-002`…) from text.

use std::sync::LazyLock;

use regex::Regex;

/// Prefixes of the traceability identifiers, in layer order.
pub const PREFIXES: [&str; 10] = ["OBJ", "PER", "EXI", "ENF", "RG", "UC", "ENT", "EVT", "ECR", "ADR"];

const ALTERNATION: &str = "OBJ|PER|EXI|ENF|RG|UC|ENT|EVT|ECR|ADR";

static ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?-u:\b)({ALTERNATION})-([0-9]+)(?-u:\b)")).expect("valid regex"));

/// `RG-001 à RG-006` or `EXI-001..003`.
static RANGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?-u:\b)({ALTERNATION})-([0-9]+)\s*(?:à|\.\.)\s*(?:({ALTERNATION})-)?([0-9]+)(?-u:\b)"
    ))
    .expect("valid regex")
});

/// Same as [`ID`] but also accepts `_` as separator and identifiers glued to
/// other text, as in XML ids (`RG_007_frais_service`).
static XML_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?:^|[^A-Za-z0-9])({ALTERNATION})[-_]([0-9]+)")).expect("valid regex"));

/// Largest range that is expanded (`RG-001 à RG-999` is surely a typo).
const MAX_RANGE: u64 = 200;

/// Every identifier mentioned in a piece of text, in order of appearance,
/// with ranges (`RG-001 à RG-003`, `EXI-001..003`) expanded. Duplicates are kept.
pub fn scan(text: &str) -> Vec<String> {
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut covered: Vec<(usize, usize)> = Vec::new();
    for c in RANGE.captures_iter(text) {
        let prefix = &c[1];
        if c.get(3).is_some_and(|p| p.as_str() != prefix) {
            continue;
        }
        let (Ok(start), Ok(end)) = (c[2].parse::<u64>(), c[4].parse::<u64>()) else {
            continue;
        };
        if end <= start || end - start > MAX_RANGE {
            continue;
        }
        let width = c[2].len();
        let m = c.get(0).expect("whole match");
        covered.push((m.start(), m.end()));
        for (i, n) in (start..=end).enumerate() {
            found.push((m.start() + i, format!("{prefix}-{n:0width$}")));
        }
    }
    for m in ID.find_iter(text) {
        if !covered.iter().any(|(s, e)| m.start() >= *s && m.start() < *e) {
            found.push((m.start(), m.as_str().to_string()));
        }
    }
    found.sort_by_key(|(pos, _)| *pos);
    found.into_iter().map(|(_, id)| id).collect()
}

/// Positions of the identifiers written in the text (ranges are not
/// expanded): `(start, end, id)`, in order.
pub fn positions(text: &str) -> Vec<(usize, usize, &str)> {
    ID.find_iter(text).map(|m| (m.start(), m.end(), m.as_str())).collect()
}

/// Identifiers in an XML `id` attribute, where `_` may replace `-`.
pub fn scan_xml_id(value: &str) -> Vec<String> {
    XML_ID
        .captures_iter(value)
        .map(|c| format!("{}-{}", &c[1], &c[2]))
        .collect()
}

/// The identifier at the very start of a text (after spaces and `*`), if any.
pub fn leading(text: &str) -> Option<String> {
    let t = text.trim_start_matches(|c: char| c.is_whitespace() || c == '*' || c == '`');
    ID.find(t).filter(|m| m.start() == 0).map(|m| m.as_str().to_string())
}

/// Sort key of an identifier: prefix order, then number.
pub fn sort_key(id: &str) -> (usize, u64, String) {
    let (prefix, num) = id.split_once('-').unwrap_or((id, ""));
    let rank = PREFIXES.iter().position(|p| *p == prefix).unwrap_or(PREFIXES.len());
    (rank, num.parse().unwrap_or(u64::MAX), id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_expands_ranges() {
        assert_eq!(
            scan("RG-001 à RG-003, UC-002"),
            ["RG-001", "RG-002", "RG-003", "UC-002"]
        );
        assert_eq!(scan("EXI-001..003"), ["EXI-001", "EXI-002", "EXI-003"]);
        assert_eq!(scan("RG-003 à UC-005"), ["RG-003", "UC-005"]);
        assert_eq!(scan("RG-005 à RG-002"), ["RG-005", "RG-002"]);
        assert_eq!(scan("@RG-001 xRG-002 ADR-0001 OBJ-xx"), ["RG-001", "ADR-0001"]);
    }

    #[test]
    fn xml_ids_accept_underscores() {
        assert_eq!(scan_xml_id("RG_007_frais_service"), ["RG-007"]);
        assert_eq!(scan_xml_id("decision_RG-002"), ["RG-002"]);
        assert!(scan_xml_id("XRG_007").is_empty());
    }

    #[test]
    fn leading_and_sort_key() {
        assert_eq!(leading("  **UC-001** — x").as_deref(), Some("UC-001"));
        assert_eq!(leading("Voir UC-001"), None);
        let mut ids = vec!["UC-010", "RG-002", "UC-002", "OBJ-01"];
        ids.sort_by_key(|i| sort_key(i));
        assert_eq!(ids, ["OBJ-01", "RG-002", "UC-002", "UC-010"]);
    }
}
