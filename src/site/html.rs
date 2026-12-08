//! HTML helpers: escaping, links to elements, page paths.

use std::collections::HashSet;

use crate::core::ids::positions;
use crate::model::Model;

/// Escapes text for HTML content and attribute values.
pub fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Site path of the page of a design file: `docs/a/b.md` → `docs/a/b.html`,
/// `docs/a/c.puml` → `docs/a/c.puml.html` (no clash between formats).
pub fn page_path(rel: &str) -> String {
    match rel.strip_suffix(".md") {
        Some(base) => format!("{base}.html"),
        None => format!("{rel}.html"),
    }
}

/// Site path of the page of an element.
pub fn element_path(id: &str) -> String {
    format!("elements/{id}.html")
}

/// Relative prefix from a page to the site root (`docs/a/b.html` → `../../`).
pub fn root_of(page: &str) -> String {
    "../".repeat(page.matches('/').count())
}

/// Turns the identifiers of a text into links, for one page.
pub struct Linker<'a> {
    pub model: &'a Model,
    /// Prefix to the site root.
    pub root: String,
    /// Design file shown on the page, if any.
    pub file: Option<String>,
    /// `false` for the printable document: identifiers are not links.
    pub links: bool,
    anchored: HashSet<String>,
}

impl<'a> Linker<'a> {
    pub fn new(model: &'a Model, page: &str, file: Option<&str>) -> Self {
        Self {
            model,
            root: root_of(page),
            file: file.map(str::to_string),
            links: true,
            anchored: HashSet::new(),
        }
    }

    pub fn url(&self, site_path: &str) -> String {
        format!("{}{site_path}", self.root)
    }

    /// Escaped text with every identifier linked to its element page. The
    /// mention on the line where the element is defined in this file also
    /// gets an anchor (`#RG-001`), the target of « Défini dans ».
    pub fn text(&mut self, text: &str, line: usize) -> String {
        let mut out = String::with_capacity(text.len() + 32);
        let mut last = 0;
        for (start, end, id) in positions(text) {
            out.push_str(&esc(&text[last..start]));
            last = end;
            if !self.links {
                out.push_str(&format!("<span class=\"id\">{id}</span>"));
                continue;
            }
            if !self.model.is_defined(id) {
                out.push_str(&format!("<span class=\"id unknown\" title=\"non défini\">{id}</span>"));
                continue;
            }
            let defined_here = self
                .model
                .definitions
                .iter()
                .any(|e| e.id == id && Some(&e.location.file) == self.file.as_ref() && e.location.line == line);
            let anchor = if defined_here && self.anchored.insert(id.to_string()) {
                format!(" id=\"{id}\"")
            } else {
                String::new()
            };
            let href = self.url(&element_path(id));
            out.push_str(&format!("<a class=\"id\"{anchor} href=\"{href}\">{id}</a>"));
        }
        out.push_str(&esc(&text[last..]));
        out
    }
}

/// Line number (from 1) of a byte offset.
pub fn line_at(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())].matches('\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::DocFile;
    use crate::extract::extract_docs;

    #[test]
    fn paths() {
        assert_eq!(
            page_path("docs/02-regles-metier/regles.md"),
            "docs/02-regles-metier/regles.html"
        );
        assert_eq!(page_path("docs/03-uml/classes.puml"), "docs/03-uml/classes.puml.html");
        assert_eq!(root_of("docs/03-uml/classes.puml.html"), "../../");
        assert_eq!(root_of("index.html"), "");
        assert_eq!(esc("<a href=\"x\">&'"), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;");
    }

    #[test]
    fn identifiers_become_links_with_one_anchor() {
        let m = extract_docs(&[DocFile {
            rel: "docs/02-regles-metier/regles.md".into(),
            text: "| ID | Énoncé |\n|---|---|\n| RG-001 | <b> |\n".into(),
        }]);
        let mut l = Linker::new(
            &m,
            "docs/02-regles-metier/regles.html",
            Some("docs/02-regles-metier/regles.md"),
        );
        assert_eq!(
            l.text("RG-001 <b> RG-009", 3),
            "<a class=\"id\" id=\"RG-001\" href=\"../../elements/RG-001.html\">RG-001</a> &lt;b&gt; \
             <span class=\"id unknown\" title=\"non défini\">RG-009</span>"
        );
        assert!(
            !l.text("RG-001", 3).contains("id=\"RG-001\""),
            "a single anchor per page"
        );
        assert!(!Linker::new(&m, "index.html", None).text("RG-001", 3).contains(" id="));
    }
}
