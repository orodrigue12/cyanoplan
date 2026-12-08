//! Rendering of each design format as HTML. Nothing is invented: what a
//! format cannot show without a dedicated tool is shown as its source.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html};
use quick_xml::Reader;
use quick_xml::events::Event as XmlEvent;
use serde_json::Value as Json;
use serde_yaml_ng::Value as Yaml;

use super::html::{Linker, esc, line_at};

/// Markdown, with identifiers linked and ```mermaid blocks drawn.
/// A link target that cannot run code: `javascript:`, `vbscript:` and
/// `data:` URLs become `#`.
fn safe_url(url: pulldown_cmark::CowStr<'_>) -> pulldown_cmark::CowStr<'_> {
    let scheme: String = url
        .trim_start()
        .chars()
        .filter(|c| !c.is_control() && !c.is_whitespace())
        .take(11)
        .collect::<String>()
        .to_ascii_lowercase();
    if ["javascript:", "vbscript:", "data:"]
        .iter()
        .any(|s| scheme.starts_with(s))
    {
        "#".into()
    } else {
        url
    }
}

/// A relative link to a design file leads to its page on the site:
/// `regles.md#rg` → `regles.html#rg`, `classes.puml` → `classes.puml.html`.
fn page_link(url: pulldown_cmark::CowStr<'_>) -> pulldown_cmark::CowStr<'_> {
    let (path, anchor) = match url.split_once('#') {
        Some((p, a)) => (p, Some(a)),
        None => (&*url, None),
    };
    let file = path.rsplit('/').next().unwrap_or_default();
    if path.is_empty() || path.starts_with('/') || path.contains(':') || !file.contains('.') {
        return url;
    }
    let mut out = super::html::page_path(path);
    if let Some(a) = anchor {
        out.push('#');
        out.push_str(a);
    }
    out.into()
}

pub fn markdown(text: &str, l: &mut Linker<'_>) -> String {
    let opts = Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    let mut events: Vec<Event<'_>> = Vec::new();
    let mut code: Option<(String, String)> = None; // (language, content)
    let mut in_link = 0usize;
    for (event, range) in Parser::new_ext(text, opts).into_offset_iter() {
        let line = line_at(text, range.start);
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(l) => l.split_whitespace().next().unwrap_or_default().to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                code = Some((lang, String::new()));
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((lang, content)) = code.take() {
                    let html = if lang == "mermaid" {
                        format!("<pre class=\"mermaid\">{}</pre>\n", esc(&content))
                    } else {
                        let start = line + 1 - content.lines().count().max(1);
                        let body: Vec<String> =
                            content.lines().enumerate().map(|(i, s)| l.text(s, start + i)).collect();
                        format!("<pre class=\"code\"><code>{}</code></pre>\n", body.join("\n"))
                    };
                    events.push(Event::Html(html.into()));
                }
            }
            Event::Text(t) if code.is_some() => {
                if let Some((_, c)) = code.as_mut() {
                    c.push_str(&t);
                }
            }
            Event::Text(t) if in_link == 0 => events.push(Event::Html(l.text(&t, line).into())),
            Event::Code(t) if in_link == 0 => {
                events.push(Event::Html(format!("<code>{}</code>", l.text(&t, line)).into()))
            }
            // Raw HTML of a design file is shown as text, never run;
            // comments (such as the matrix markers) are left out.
            Event::Html(h) | Event::InlineHtml(h) => {
                if !h.trim_start().starts_with("<!--") {
                    events.push(Event::Text(h));
                }
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                in_link += 1;
                events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url: page_link(safe_url(dest_url)),
                    title,
                    id,
                }));
            }
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id,
            }) => events.push(Event::Start(Tag::Image {
                link_type,
                dest_url: safe_url(dest_url),
                title,
                id,
            })),
            Event::End(TagEnd::Link) => {
                in_link = in_link.saturating_sub(1);
                events.push(event);
            }
            other => events.push(other),
        }
    }
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    out
}

/// Source with line numbers (`#L12` anchors) and linked identifiers.
/// `class_of` gives an optional CSS class per line (Gherkin keywords…).
pub fn source(text: &str, l: &mut Linker<'_>, class_of: Option<fn(&str) -> Option<&'static str>>) -> String {
    let mut out = String::from("<pre class=\"source\"><code>");
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        let class = class_of
            .and_then(|f| f(line))
            .map(|c| format!(" {c}"))
            .unwrap_or_default();
        out.push_str(&format!(
            "<span class=\"line{class}\" id=\"L{n}\"><a class=\"ln\" href=\"#L{n}\">{n}</a>{}</span>\n",
            l.text(line, n)
        ));
    }
    out.push_str("</code></pre>\n");
    out
}

/// The source of a file folded under the rendered view.
pub fn folded_source(text: &str, l: &mut Linker<'_>, label: &str) -> String {
    format!(
        "<details class=\"src\"><summary>{}</summary>\n{}</details>\n",
        esc(label),
        source(text, l, None)
    )
}

/// CSS class of a Gherkin line (French and English keywords).
pub fn gherkin_class(line: &str) -> Option<&'static str> {
    let t = line.trim_start();
    const HEADINGS: [&str; 12] = [
        "Fonctionnalité:",
        "Scénario:",
        "Plan du scénario:",
        "Contexte:",
        "Règle:",
        "Exemples:",
        "Feature:",
        "Scenario:",
        "Scenario Outline:",
        "Background:",
        "Rule:",
        "Examples:",
    ];
    const STEPS: [&str; 13] = [
        "Étant donné",
        "Etant donné",
        "Soit",
        "Quand",
        "Lorsque",
        "Alors",
        "Et ",
        "Mais ",
        "Given",
        "When",
        "Then",
        "And ",
        "But ",
    ];
    if t.starts_with('#') {
        Some("g-comment")
    } else if t.starts_with('@') {
        Some("g-tag")
    } else if HEADINGS.iter().any(|h| t.starts_with(h)) {
        Some("g-heading")
    } else if STEPS.iter().any(|s| t.starts_with(s)) {
        Some("g-step")
    } else if t.starts_with('|') {
        Some("g-table")
    } else {
        None
    }
}

/// Text of an entity reference (`&lt;`, `&#233;`…), split from the text by the reader.
fn xml_ref(r: &quick_xml::events::BytesRef<'_>) -> String {
    if let Ok(Some(c)) = r.resolve_char_ref() {
        return c.to_string();
    }
    match r.as_ref() {
        "lt" => "<",
        "gt" => ">",
        "amp" => "&",
        "quot" => "\"",
        "apos" => "'",
        other => return format!("&{other};"),
    }
    .to_string()
}

/// Text content of XML, with entities decoded.
fn xml_text(t: &quick_xml::events::BytesText<'_>) -> String {
    t.xml10_content().into_owned()
}

fn attr(e: &quick_xml::events::BytesStart<'_>, name: &str) -> Option<String> {
    e.attributes().flatten().find(|a| a.key.as_ref() == name).map(|a| {
        a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map(|v| v.into_owned())
            .unwrap_or_default()
    })
}

fn local(name: &str) -> String {
    name.rsplit(':').next().unwrap_or_default().to_string()
}

/// DMN decision tables as HTML tables; `None` if the XML cannot be read.
pub fn dmn(text: &str, l: &mut Linker<'_>) -> Option<String> {
    #[derive(Default)]
    struct Table {
        name: String,
        hit_policy: String,
        inputs: Vec<String>,
        outputs: Vec<String>,
        rules: Vec<(Vec<String>, Vec<String>, String)>,
    }
    let mut tables: Vec<Table> = Vec::new();
    let mut decision = String::new();
    let mut reader = Reader::from_str(text);
    let mut path: Vec<String> = Vec::new();
    let mut buf = String::new();
    loop {
        match reader.read_event().ok()? {
            XmlEvent::Start(e) => {
                let name = local(e.name().as_ref());
                start_dmn(&name, &e, &mut decision, &mut tables);
                path.push(name);
                buf.clear();
            }
            XmlEvent::Empty(e) => {
                let name = local(e.name().as_ref());
                start_dmn(&name, &e, &mut decision, &mut tables);
            }
            XmlEvent::Text(t) => buf.push_str(&xml_text(&t)),
            XmlEvent::GeneralRef(r) => buf.push_str(&xml_ref(&r)),
            XmlEvent::End(_) => {
                let name = path.pop().unwrap_or_default();
                let parent = path.last().cloned().unwrap_or_default();
                if let Some(t) = tables.last_mut() {
                    match (name.as_str(), parent.as_str()) {
                        ("text", "inputExpression") if t.inputs.last().is_some_and(String::is_empty) => {
                            *t.inputs.last_mut().expect("checked") = buf.trim().to_string();
                        }
                        ("text", "inputEntry") => {
                            if let Some(r) = t.rules.last_mut() {
                                r.0.push(buf.trim().to_string());
                            }
                        }
                        ("text", "outputEntry") => {
                            if let Some(r) = t.rules.last_mut() {
                                r.1.push(buf.trim().to_string());
                            }
                        }
                        ("description", "rule") => {
                            if let Some(r) = t.rules.last_mut() {
                                r.2 = buf.trim().to_string();
                            }
                        }
                        _ => {}
                    }
                }
                buf.clear();
            }
            XmlEvent::Eof => break,
            _ => {}
        }
    }

    fn start_dmn(name: &str, e: &quick_xml::events::BytesStart<'_>, decision: &mut String, tables: &mut Vec<Table>) {
        match name {
            "decision" => *decision = attr(e, "name").or_else(|| attr(e, "id")).unwrap_or_default(),
            "decisionTable" => tables.push(Table {
                name: decision.clone(),
                hit_policy: attr(e, "hitPolicy").unwrap_or_else(|| "UNIQUE".into()),
                ..Table::default()
            }),
            "input" => {
                if let Some(t) = tables.last_mut() {
                    t.inputs.push(attr(e, "label").unwrap_or_default());
                }
            }
            "output" => {
                if let Some(t) = tables.last_mut() {
                    t.outputs
                        .push(attr(e, "label").or_else(|| attr(e, "name")).unwrap_or_default());
                }
            }
            "rule" => {
                if let Some(t) = tables.last_mut() {
                    t.rules.push((Vec::new(), Vec::new(), String::new()));
                }
            }
            _ => {}
        }
    }

    if tables.is_empty() {
        return None;
    }
    let mut out = String::new();
    for t in &tables {
        out.push_str(&format!(
            "<h2>{}</h2>\n<p class=\"meta\">Politique de résultat : <code>{}</code></p>\n<table class=\"dmn\">\n<thead><tr><th>#</th>",
            l.text(&t.name, 0),
            esc(&t.hit_policy)
        ));
        for i in &t.inputs {
            out.push_str(&format!("<th class=\"in\">{}</th>", l.text(i, 0)));
        }
        for o in &t.outputs {
            out.push_str(&format!("<th class=\"out\">{}</th>", l.text(o, 0)));
        }
        out.push_str("<th>Note</th></tr></thead>\n<tbody>\n");
        for (n, (ins, outs, note)) in t.rules.iter().enumerate() {
            out.push_str(&format!("<tr><td>{}</td>", n + 1));
            for v in ins {
                out.push_str(&format!("<td class=\"in\"><code>{}</code></td>", esc(v)));
            }
            for v in outs {
                out.push_str(&format!("<td class=\"out\"><code>{}</code></td>", esc(v)));
            }
            out.push_str(&format!("<td>{}</td></tr>\n", l.text(note, 0)));
        }
        out.push_str("</tbody></table>\n");
    }
    Some(out)
}

/// BPMN processes as the list of their steps with what follows each one;
/// `None` if the XML cannot be read.
pub fn bpmn(text: &str, l: &mut Linker<'_>) -> Option<String> {
    struct Node {
        id: String,
        kind: String,
        name: String,
    }
    struct Flow {
        from: String,
        to: String,
        name: String,
    }
    let mut processes: Vec<(String, Vec<Node>, Vec<Flow>)> = Vec::new();
    let mut reader = Reader::from_str(text);
    let mut depth_in_process = 0usize;
    loop {
        let (e, empty) = match reader.read_event().ok()? {
            XmlEvent::Start(e) => (e, false),
            XmlEvent::Empty(e) => (e, true),
            XmlEvent::End(e) => {
                depth_in_process = depth_in_process.saturating_sub(1);
                drop(e);
                continue;
            }
            XmlEvent::Eof => break,
            _ => continue,
        };
        let name = local(e.name().as_ref());
        if name == "process" {
            processes.push((
                attr(&e, "name").or_else(|| attr(&e, "id")).unwrap_or_default(),
                Vec::new(),
                Vec::new(),
            ));
            if !empty {
                depth_in_process = 1;
            }
            continue;
        }
        if !empty && depth_in_process > 0 {
            depth_in_process += 1;
        }
        let Some((_, nodes, flows)) = processes.last_mut() else {
            continue;
        };
        if name == "sequenceFlow" {
            flows.push(Flow {
                from: attr(&e, "sourceRef").unwrap_or_default(),
                to: attr(&e, "targetRef").unwrap_or_default(),
                name: attr(&e, "name").unwrap_or_default(),
            });
        } else if let Some(kind) = bpmn_kind(&name) {
            nodes.push(Node {
                id: attr(&e, "id").unwrap_or_default(),
                kind: kind.to_string(),
                name: attr(&e, "name").unwrap_or_default(),
            });
        }
    }
    if processes.is_empty() {
        return None;
    }
    let mut out = String::new();
    for (pname, nodes, flows) in &processes {
        out.push_str(&format!(
            "<h2>{}</h2>\n<table class=\"bpmn\"><thead><tr><th>Étape</th><th>Type</th><th>Ensuite</th></tr></thead><tbody>\n",
            l.text(pname, 0)
        ));
        let label = |id: &str| {
            nodes
                .iter()
                .find(|n| n.id == id)
                .map_or(id.to_string(), |n| n.name.clone())
        };
        for n in nodes {
            let next: Vec<String> = flows
                .iter()
                .filter(|f| f.from == n.id)
                .map(|f| {
                    if f.name.is_empty() {
                        label(&f.to)
                    } else {
                        format!("{} → {}", f.name, label(&f.to))
                    }
                })
                .collect();
            let next: Vec<String> = next.iter().map(|s| l.text(s, 0)).collect();
            let shown = if n.name.is_empty() {
                n.id.clone()
            } else {
                n.name.clone()
            };
            out.push_str(&format!(
                "<tr><td>{}</td><td><span class=\"tag\">{}</span></td><td>{}</td></tr>\n",
                l.text(&shown, 0),
                n.kind,
                if next.is_empty() {
                    "—".to_string()
                } else {
                    next.join("<br>")
                }
            ));
        }
        out.push_str("</tbody></table>\n");
    }
    out.push_str("<p class=\"meta\">Vue en liste des étapes. Pour le diagramme, ouvre le fichier avec un éditeur BPMN (extension « BPMN/DMN Editor », demo.bpmn.io).</p>\n");
    Some(out)
}

fn bpmn_kind(name: &str) -> Option<&'static str> {
    Some(match name {
        "startEvent" => "Début",
        "endEvent" => "Fin",
        "intermediateCatchEvent" | "intermediateThrowEvent" => "Événement",
        "boundaryEvent" => "Événement attaché",
        "task" => "Tâche",
        "userTask" => "Tâche utilisateur",
        "serviceTask" => "Tâche automatique",
        "scriptTask" => "Script",
        "sendTask" => "Envoi",
        "receiveTask" => "Réception",
        "manualTask" => "Tâche manuelle",
        "businessRuleTask" => "Règle métier",
        "callActivity" => "Sous-processus appelé",
        "subProcess" => "Sous-processus",
        "exclusiveGateway" => "Décision (exclusive)",
        "parallelGateway" => "Parallèle",
        "inclusiveGateway" => "Décision (inclusive)",
        "eventBasedGateway" => "Attente d'événement",
        _ => return None,
    })
}

fn ystr(v: &Yaml, key: &str) -> String {
    v.get(key).and_then(Yaml::as_str).unwrap_or_default().to_string()
}

/// OpenAPI: one row per operation.
pub fn openapi(doc: &Yaml, l: &mut Linker<'_>) -> Option<String> {
    let paths = doc.get("paths")?.as_mapping()?;
    let info = doc.get("info");
    let mut out = String::new();
    if let Some(info) = info {
        out.push_str(&format!(
            "<p class=\"meta\">{} · version <code>{}</code></p>\n",
            l.text(&ystr(info, "title"), 0),
            esc(&ystr(info, "version"))
        ));
    }
    out.push_str("<table class=\"api\"><thead><tr><th>Méthode</th><th>Chemin</th><th>Opération</th><th>Résumé</th><th>Réponses</th></tr></thead><tbody>\n");
    for (path, item) in paths {
        let Some(item) = item.as_mapping() else { continue };
        for (method, op) in item {
            let method = method.as_str().unwrap_or_default();
            if !["get", "put", "post", "delete", "patch", "options", "head", "trace"].contains(&method) {
                continue;
            }
            let responses: Vec<String> = op
                .get("responses")
                .and_then(Yaml::as_mapping)
                .map(|r| {
                    r.keys()
                        .map(|k| k.as_str().map(str::to_string).unwrap_or_else(|| format!("{k:?}")))
                        .collect()
                })
                .unwrap_or_default();
            out.push_str(&format!(
                "<tr><td><span class=\"verb {method}\">{}</span></td><td><code>{}</code></td><td><code>{}</code></td><td>{}</td><td>{}</td></tr>\n",
                method.to_uppercase(),
                esc(path.as_str().unwrap_or_default()),
                esc(&ystr(op, "operationId")),
                l.text(&ystr(op, "summary"), 0),
                esc(&responses.join(", "))
            ));
        }
    }
    out.push_str("</tbody></table>\n");
    Some(out)
}

/// AsyncAPI: channels and messages.
pub fn asyncapi(doc: &Yaml, l: &mut Linker<'_>) -> Option<String> {
    let mut out = String::new();
    if let Some(channels) = doc.get("channels").and_then(Yaml::as_mapping) {
        out.push_str(
            "<h2>Canaux</h2>\n<table><thead><tr><th>Canal</th><th>Adresse</th><th>Messages</th></tr></thead><tbody>\n",
        );
        for (name, ch) in channels {
            let messages: Vec<String> = ch
                .get("messages")
                .and_then(Yaml::as_mapping)
                .map(|m| m.keys().filter_map(|k| k.as_str().map(esc)).collect())
                .unwrap_or_default();
            out.push_str(&format!(
                "<tr><td><code>{}</code></td><td><code>{}</code></td><td>{}</td></tr>\n",
                esc(name.as_str().unwrap_or_default()),
                esc(&ystr(ch, "address")),
                messages.join(", ")
            ));
        }
        out.push_str("</tbody></table>\n");
    }
    let messages = doc
        .get("components")
        .and_then(|c| c.get("messages"))
        .and_then(Yaml::as_mapping);
    if let Some(messages) = messages {
        out.push_str(
            "<h2>Messages</h2>\n<table><thead><tr><th>Message</th><th>Titre</th><th>Résumé</th></tr></thead><tbody>\n",
        );
        for (name, m) in messages {
            out.push_str(&format!(
                "<tr><td><code>{}</code></td><td>{}</td><td>{}</td></tr>\n",
                esc(name.as_str().unwrap_or_default()),
                l.text(&ystr(m, "title"), 0),
                l.text(&ystr(m, "summary"), 0)
            ));
        }
        out.push_str("</tbody></table>\n");
    }
    (!out.is_empty()).then_some(out)
}

/// Design tokens (W3C format): a table with a swatch for colours.
pub fn tokens(text: &str, l: &mut Linker<'_>) -> Option<String> {
    let doc: Json = serde_json::from_str(text).ok()?;
    let mut rows: Vec<(String, String, String, String)> = Vec::new();
    fn walk(v: &Json, path: &str, inherited: &str, rows: &mut Vec<(String, String, String, String)>) {
        let Some(map) = v.as_object() else { return };
        let ty = map.get("$type").and_then(Json::as_str).unwrap_or(inherited);
        if let Some(value) = map.get("$value") {
            let shown = match value {
                Json::String(s) => s.clone(),
                other => other.to_string(),
            };
            let desc = map.get("$description").and_then(Json::as_str).unwrap_or_default();
            rows.push((path.to_string(), ty.to_string(), shown, desc.to_string()));
            return;
        }
        for (k, child) in map {
            if !k.starts_with('$') {
                let p = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                };
                walk(child, &p, ty, rows);
            }
        }
    }
    walk(&doc, "", "", &mut rows);
    if rows.is_empty() {
        return None;
    }
    let mut out = String::from(
        "<table class=\"tokens\"><thead><tr><th>Jeton</th><th>Type</th><th>Valeur</th><th>Description</th></tr></thead><tbody>\n",
    );
    for (path, ty, value, desc) in rows {
        let swatch = if ty == "color" && is_css_color(&value) {
            format!("<span class=\"swatch\" style=\"background:{}\"></span>", esc(&value))
        } else {
            String::new()
        };
        out.push_str(&format!(
            "<tr><td><code>{}</code></td><td>{}</td><td>{swatch}<code>{}</code></td><td>{}</td></tr>\n",
            esc(&path),
            esc(&ty),
            esc(&value),
            l.text(&desc, 0)
        ));
    }
    out.push_str("</tbody></table>\n");
    Some(out)
}

/// Only plain colour values go into a `style` attribute.
fn is_css_color(v: &str) -> bool {
    let hex = v
        .strip_prefix('#')
        .is_some_and(|h| matches!(h.len(), 3 | 4 | 6 | 8) && h.chars().all(|c| c.is_ascii_hexdigit()));
    let func = (v.starts_with("rgb(") || v.starts_with("rgba(") || v.starts_with("hsl(") || v.starts_with("hsla("))
        && v.ends_with(')')
        && v.chars().all(|c| c.is_ascii_alphanumeric() || " ,.%()/".contains(c));
    hex || func
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Model;

    fn linker(m: &Model) -> Linker<'_> {
        Linker::new(m, "docs/x.html", Some("docs/x.md"))
    }

    #[test]
    fn markdown_keeps_mermaid_and_escapes_code() {
        let m = Model::default();
        let html = markdown(
            "# T\n\n```mermaid\nA --> B\n```\n\n```\n<x>\n```\n\n- [ ] q\n",
            &mut linker(&m),
        );
        assert!(html.contains("<pre class=\"mermaid\">A --&gt; B\n</pre>"), "{html}");
        assert!(
            html.contains("<pre class=\"code\"><code>&lt;x&gt;</code></pre>"),
            "{html}"
        );
        assert!(html.contains("type=\"checkbox\""), "{html}");
        assert!(
            html.contains("<span class=\"id unknown\"") || !html.contains("RG"),
            "{html}"
        );
    }

    #[test]
    fn markdown_never_runs_html_from_the_design() {
        let m = Model::default();
        let html = markdown(
            "<script>alert(1)</script>\n\nTexte <img src=x onerror=alert(1)> fin.\n\n<!-- note -->\n\n\
             [a](javascript:alert(1)) [b]( JaVaScript:x) [c](regles.md)\n",
            &mut linker(&m),
        );
        assert!(!html.contains("<script") && !html.contains("<img"), "{html}");
        assert!(html.contains("&lt;script&gt;") && html.contains("&lt;img"), "{html}");
        assert!(!html.contains("note"), "{html}");
        assert!(!html.to_lowercase().contains("javascript:"), "{html}");
        assert!(html.contains("href=\"regles.html\""), "{html}");
    }

    #[test]
    fn links_to_design_files_lead_to_their_pages() {
        let l = |u: &str| page_link(u.into()).to_string();
        assert_eq!(l("../03-uml/classes.puml"), "../03-uml/classes.puml.html");
        assert_eq!(l("regles.md#rg-001"), "regles.html#rg-001");
        assert_eq!(l("https://x.org/a.md"), "https://x.org/a.md");
        assert_eq!(l("#ancre"), "#ancre");
        assert_eq!(l("../03-uml/"), "../03-uml/");
    }

    #[test]
    fn gherkin_lines_are_classified() {
        assert_eq!(gherkin_class("  @RG-001"), Some("g-tag"));
        assert_eq!(gherkin_class("  Scénario: x"), Some("g-heading"));
        assert_eq!(gherkin_class("    Étant donné x"), Some("g-step"));
        assert_eq!(gherkin_class("x"), None);
    }

    #[test]
    fn dmn_and_bpmn() {
        let m = Model::default();
        let dmn_text = include_str!("../../template/docs/02-regles-metier/decisions/frais-service.dmn");
        let html = dmn(dmn_text, &mut linker(&m)).unwrap();
        assert!(html.contains("UNIQUE"));
        assert!(html.contains("<th class=\"in\">Total commande (FCFA)</th>"), "{html}");
        assert!(html.contains("<td class=\"in\"><code>&lt; 5000</code></td>"), "{html}");
        assert_eq!(html.matches("<tr><td>").count(), 3);

        let bpmn_text = include_str!("../../template/docs/02-regles-metier/processus/traitement-commande.bpmn");
        let html = bpmn(bpmn_text, &mut linker(&m)).unwrap();
        assert!(html.contains("Disponible ?"), "{html}");
        assert!(html.contains("Oui → Accepter ("), "{html}");
        assert!(html.contains("Événement attaché"), "{html}");
        assert_eq!(dmn("<a><b></a>", &mut linker(&m)), None);
    }

    #[test]
    fn api_and_tokens() {
        let m = Model::default();
        let doc: Yaml = serde_yaml_ng::from_str(
            "openapi: 3.1.0\ninfo:\n  title: T\n  version: '1'\npaths:\n  /orders:\n    post:\n      operationId: submitOrder\n      summary: S\n      responses:\n        '201': {}\n    parameters: []\n",
        )
        .unwrap();
        let html = openapi(&doc, &mut linker(&m)).unwrap();
        assert!(html.contains("<span class=\"verb post\">POST</span>"), "{html}");
        assert!(html.contains("submitOrder") && html.contains("201"), "{html}");

        let t = tokens(
            r##"{"color": {"$type": "color", "p": {"$value": "#1B4F8A"}, "x": {"$value": "red;}"}}}"##,
            &mut linker(&m),
        )
        .unwrap();
        assert!(t.contains("style=\"background:#1B4F8A\""), "{t}");
        assert!(!t.contains("background:red"), "only safe colour values are styled");
    }
}
