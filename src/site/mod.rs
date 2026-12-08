//! Static site of the design (`cyanoplan export`, `cyanoplan serve`).
//!
//! Every page works offline, opened straight from the disk (`file://`):
//! links are relative, the search index is a script, and Mermaid is
//! embedded in the binary.

pub mod html;
pub mod pdf;
pub mod plantuml;
pub mod render;
pub mod server;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde_json::json;

use crate::checks::run_with;
use crate::core::date::today_utc;
use crate::core::{Config, DocFile, Project, Severity};
use crate::extract::extract;
use crate::i18n::Catalog;
use crate::model::{ElementType, Model, Node};
use crate::status::{StatusReport, status};
use html::{Linker, element_path, esc, page_path, root_of};
use plantuml::{Cache, Renderer};

const STYLE: &str = include_str!("assets/style.css");
const SCRIPT: &str = include_str!("assets/site.js");
const LIVE: &str = include_str!("assets/live.js");
const MERMAID: &[u8] = include_bytes!("../../assets/vendor/mermaid/mermaid.min.js");
const MERMAID_LICENSE: &str = include_str!("../../assets/vendor/mermaid/LICENSE");

/// Options of the site.
#[derive(Debug, Clone)]
pub struct Options {
    pub plantuml: Renderer,
    /// Pages poll the server and reload when the design changes (`serve`).
    pub live_reload: bool,
}

/// The files of the site, by path.
#[derive(Debug, Default)]
pub struct Site {
    pub files: BTreeMap<String, Vec<u8>>,
}

impl Site {
    /// Number of HTML pages.
    pub fn pages(&self) -> usize {
        self.files.keys().filter(|k| k.ends_with(".html")).count()
    }

    /// Writes the site into `dir` (created if needed).
    pub fn write(&self, dir: &Path) -> io::Result<()> {
        for (path, bytes) in &self.files {
            let dest = path.split('/').fold(dir.to_path_buf(), |p, part| p.join(part));
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(dest, bytes)?;
        }
        Ok(())
    }
}

/// Everything the pages share.
struct Ctx<'a> {
    project: &'a Project,
    model: Model,
    config: Config,
    status: StatusReport,
    cat: &'a dyn Catalog,
    opts: &'a Options,
    name: String,
    date: String,
    /// `(layer, files)` of `docs/`, in folder order.
    tree: Vec<(String, Vec<String>)>,
}

/// Layer folder of a design file (`docs/02-regles-metier/…` → `02-regles-metier`).
fn layer_dir(rel: &str) -> String {
    rel.strip_prefix("docs/")
        .and_then(|r| r.split_once('/'))
        .map(|(l, _)| l.to_string())
        .unwrap_or_default()
}

fn file_name(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

/// Title of a design file: its first Markdown heading, else its name.
fn file_title(f: &DocFile) -> String {
    if f.rel.ends_with(".md") {
        if let Some(h) = f.text.lines().find_map(|l| l.strip_prefix("# ")) {
            return h.trim().to_string();
        }
    }
    file_name(&f.rel).to_string()
}

/// Builds the whole site in memory.
pub fn build(project: &Project, opts: &Options, cat: &dyn Catalog, cache: &mut Cache) -> Site {
    let model = extract(project);
    let config = Config::load(project);
    let status = status(project, &model, &config);
    let name = config
        .raw
        .get("project")
        .and_then(|v| v.as_str())
        .unwrap_or("Cyanoplan")
        .to_string();
    let mut tree: Vec<(String, Vec<String>)> = Vec::new();
    for f in project.docs() {
        let layer = layer_dir(&f.rel);
        match tree.iter_mut().find(|(l, _)| *l == layer) {
            Some((_, files)) => files.push(f.rel.clone()),
            None => tree.push((layer, vec![f.rel.clone()])),
        }
    }
    let ctx = Ctx {
        project,
        model,
        config,
        status,
        cat,
        opts,
        name,
        date: today_utc(),
        tree,
    };
    let mut site = Site::default();
    let mut put = |path: String, html: String| {
        site.files.insert(path, html.into_bytes());
    };

    put("index.html".into(), home(&ctx));
    for f in project.docs() {
        let path = page_path(&f.rel);
        let body = doc_page(&ctx, f, &path, cache, true);
        put(path.clone(), layout(&ctx, &path, &file_title(f), &body, Some(&f.rel)));
    }
    put("elements.html".into(), elements_index(&ctx));
    for e in ctx.model.elements() {
        let path = element_path(&e.id);
        put(path.clone(), element_page(&ctx, &e.id, &path));
    }
    for id in undefined_ids(&ctx.model) {
        let path = element_path(&id);
        put(path.clone(), element_page(&ctx, &id, &path));
    }
    put("graphe.html".into(), graph_page(&ctx));
    put("verifications.html".into(), checks_page(&ctx));
    site.files.insert("assets/style.css".into(), STYLE.as_bytes().to_vec());
    site.files.insert("assets/site.js".into(), SCRIPT.as_bytes().to_vec());
    site.files
        .insert("assets/search-index.js".into(), search_index(&ctx).into_bytes());
    site.files.insert("assets/mermaid.min.js".into(), MERMAID.to_vec());
    site.files
        .insert("assets/mermaid.LICENSE.txt".into(), MERMAID_LICENSE.as_bytes().to_vec());
    if opts.live_reload {
        site.files.insert("assets/live.js".into(), LIVE.as_bytes().to_vec());
    }
    site
}

/// Identifiers cited somewhere but defined nowhere: they get a page too, so
/// that no link of the site is broken.
fn undefined_ids(model: &Model) -> Vec<String> {
    let mut ids: Vec<String> = model
        .links
        .iter()
        .map(|l| l.to.clone())
        .filter(|id| !model.is_defined(id))
        .collect();
    ids.sort_by_key(|i| crate::core::ids::sort_key(i));
    ids.dedup();
    ids
}

/// The page frame: header, navigation, content.
fn layout(ctx: &Ctx<'_>, path: &str, title: &str, body: &str, current: Option<&str>) -> String {
    let t = ctx.cat.site();
    let root = root_of(path);
    let mut nav = String::new();
    let link = |href: &str, label: &str, active: bool| {
        format!(
            "<a href=\"{root}{href}\"{}>{}</a>",
            if active { " class=\"active\"" } else { "" },
            esc(label)
        )
    };
    nav.push_str(&format!(
        "<div class=\"nav-main\">{}{}{}{}</div>\n",
        link("index.html", t.home, path == "index.html"),
        link("elements.html", t.elements, path == "elements.html"),
        link("graphe.html", t.graph, path == "graphe.html"),
        link("verifications.html", t.checks, path == "verifications.html"),
    ));
    for (layer, files) in &ctx.tree {
        let open = current.is_some_and(|c| layer_dir(c) == *layer);
        nav.push_str(&format!(
            "<details{}><summary>{}</summary>\n",
            if open { " open" } else { "" },
            esc(ctx.cat.layer_label(layer))
        ));
        for f in files {
            let shown = f.strip_prefix(&format!("docs/{layer}/")).unwrap_or(f);
            nav.push_str(&link(&page_path(f), shown, current == Some(f.as_str())));
            nav.push('\n');
        }
        nav.push_str("</details>\n");
    }
    let mermaid = if body.contains("class=\"mermaid") {
        format!(
            "<script src=\"{root}assets/mermaid.min.js\"></script>\n<script>mermaid.initialize({{startOnLoad:true,securityLevel:'strict',theme:matchMedia('(prefers-color-scheme: dark)').matches?'dark':'default'}});</script>\n"
        )
    } else {
        String::new()
    };
    let live = if ctx.opts.live_reload {
        format!("<script src=\"{root}assets/live.js\"></script>\n")
    } else {
        String::new()
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="generator" content="Cyanoplan {version}">
<title>{title} — {name}</title>
<link rel="stylesheet" href="{root}assets/style.css">
</head>
<body data-root="{root}">
<header class="top">
<button class="menu" aria-label="{menu}" onclick="document.body.classList.toggle('nav-open')">☰</button>
<a class="brand" href="{root}index.html">◆ {name}</a>
<div class="search"><input type="search" id="search" placeholder="{search}" autocomplete="off" aria-label="{search}"><div id="results" data-empty="{no_result}"></div></div>
</header>
<nav class="side">
{nav}</nav>
<main>
{body}
<footer>{generated} {version} · {date}</footer>
</main>
<script src="{root}assets/search-index.js"></script>
<script src="{root}assets/site.js"></script>
{mermaid}{live}</body>
</html>
"#,
        version = crate::VERSION,
        title = esc(title),
        name = esc(&ctx.name),
        menu = t.menu,
        search = t.search,
        no_result = t.no_result,
        generated = t.generated_by,
        date = ctx.date,
    )
}

/// Body of the page of a design file.
fn doc_page(ctx: &Ctx<'_>, f: &DocFile, path: &str, cache: &mut Cache, links: bool) -> String {
    let t = ctx.cat.site();
    let mut l = Linker::new(&ctx.model, path, Some(&f.rel));
    l.links = links;
    let ext = f
        .rel
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    let header = format!("<p class=\"path\"><code>{}</code></p>\n", esc(&f.rel));
    let content = match ext.as_str() {
        "md" | "markdown" => render::markdown(&f.text, &mut l),
        "feature" => render::source(&f.text, &mut l, Some(render::gherkin_class)),
        "puml" | "plantuml" | "pu" => match cache.render(&ctx.opts.plantuml, &f.text) {
            Some(svg) => format!("{svg}\n{}", render::folded_source(&f.text, &mut l, t.source)),
            None => format!(
                "<p class=\"note\">{}</p>\n{}",
                esc(t.diagram_not_drawn),
                render::source(&f.text, &mut l, None)
            ),
        },
        "dmn" => with_source(render::dmn(&f.text, &mut l), f, &mut l, t.source),
        "bpmn" => with_source(render::bpmn(&f.text, &mut l), f, &mut l, t.source),
        "yaml" | "yml" => {
            let doc: Option<serde_yaml_ng::Value> = serde_yaml_ng::from_str(&f.text).ok();
            let view = doc.as_ref().and_then(|d| {
                if d.get("openapi").is_some() {
                    render::openapi(d, &mut l)
                } else if d.get("asyncapi").is_some() {
                    render::asyncapi(d, &mut l)
                } else {
                    None
                }
            });
            with_source(view, f, &mut l, t.source)
        }
        "json" if file_name(&f.rel).contains("token") => {
            with_source(render::tokens(&f.text, &mut l), f, &mut l, t.source)
        }
        _ => render::source(&f.text, &mut l, None),
    };
    let title = if ext == "md" {
        String::new()
    } else {
        format!("<h1>{}</h1>\n", esc(file_name(&f.rel)))
    };
    format!("{title}{header}{content}")
}

fn with_source(view: Option<String>, f: &DocFile, l: &mut Linker<'_>, label: &str) -> String {
    match view {
        Some(v) => format!("{v}{}", render::folded_source(&f.text, l, label)),
        None => render::source(&f.text, l, None),
    }
}

fn pair((covered, total): (usize, usize)) -> String {
    let pct = (covered * 100).checked_div(total).unwrap_or(100);
    format!("<span class=\"bar\"><span style=\"width:{pct}%\"></span></span> {covered}/{total}")
}

fn status_table(ctx: &Ctx<'_>) -> String {
    let t = ctx.cat.site();
    let mut out = format!(
        "<table class=\"status\"><thead><tr><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th></tr></thead><tbody>\n",
        t.layer, t.status, t.count, t.errors, t.warnings
    );
    for l in &ctx.status.layers {
        let status = l.status.clone().unwrap_or_else(|| "—".into());
        let class = if l.errors > 0 {
            "err"
        } else if l.warnings > 0 {
            "warn"
        } else if status == "validated" {
            "ok"
        } else {
            ""
        };
        out.push_str(&format!(
            "<tr class=\"{class}\"><td>{}</td><td><span class=\"tag {status}\">{status}</span></td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            esc(ctx.cat.layer_label(&l.layer)),
            l.elements,
            l.errors,
            l.warnings
        ));
    }
    out.push_str("</tbody></table>\n");
    out
}

fn coverage_list(ctx: &Ctx<'_>) -> String {
    let c = &ctx.status.coverage;
    let cat = ctx.cat;
    let mut items = vec![
        (cat.coverage_rules((0, 0)), c.rules_specified),
        (cat.coverage_behavior((0, 0)), c.use_cases_with_behavior),
    ];
    if c.use_cases_with_screen.1 > 0 {
        items.push((cat.coverage_screens((0, 0)), c.use_cases_with_screen));
    }
    if c.screens_with_wireframe.1 > 0 {
        items.push((cat.coverage_wireframes((0, 0)), c.screens_with_wireframe));
    }
    items.push((cat.coverage_adr((0, 0)), c.nfr_with_adr));
    let mut out = String::from("<ul class=\"coverage\">\n");
    for (label, p) in items {
        // The catalog labels end with the figures « 0/0 »: keep the words only.
        let words = label.trim_end_matches(|ch: char| ch.is_ascii_digit() || ch == '/' || ch == ' ');
        out.push_str(&format!("<li><span>{}</span> {}</li>\n", esc(words), pair(p)));
    }
    out.push_str("</ul>\n");
    out
}

fn home(ctx: &Ctx<'_>) -> String {
    let t = ctx.cat.site();
    let report = run_with(ctx.project, &ctx.model, &ctx.config);
    let (errors, warnings) = (report.count(Severity::Error), report.count(Severity::Warning));
    let summary = if errors > 0 {
        ctx.cat.summary_errors(errors, warnings)
    } else if warnings > 0 {
        ctx.cat.summary_warnings(warnings)
    } else {
        ctx.cat.summary_ok().to_string()
    };
    let next = match ctx.status.next_to_validate() {
        Some(l) => ctx.cat.status_next(&l.layer),
        None => ctx.cat.status_all_validated(),
    };
    let body = format!(
        "<h1>{name}</h1>\n<p class=\"meta\">{profile} : <strong>{prof}</strong> · <a href=\"verifications.html\">{summary}</a></p>\n<h2>{progress}</h2>\n{table}<p>{next}</p>\n<h2>{coverage}</h2>\n{cov}",
        name = esc(&ctx.name),
        profile = t.profile,
        prof = esc(&ctx.status.profile),
        summary = esc(&summary),
        progress = t.progress,
        table = status_table(ctx),
        next = esc(&next),
        coverage = t.coverage,
        cov = coverage_list(ctx),
    );
    layout(ctx, "index.html", t.home, &body, None)
}

fn elements_index(ctx: &Ctx<'_>) -> String {
    let t = ctx.cat.site();
    let mut body = format!("<h1>{}</h1>\n", t.elements);
    for kind in ElementType::ALL {
        let elements = ctx.model.elements_of(kind);
        if elements.is_empty() {
            continue;
        }
        body.push_str(&format!(
            "<h2>{} <span class=\"count\">{}</span></h2>\n<table><thead><tr><th>{}</th><th>{}</th><th>{}</th></tr></thead><tbody>\n",
            esc(ctx.cat.element_type_label(kind)),
            elements.len(),
            t.id,
            t.title,
            t.defined_in
        ));
        for e in elements {
            body.push_str(&format!(
                "<tr><td><a class=\"id\" href=\"{}\">{}</a></td><td>{}</td><td><a href=\"{}#{}\">{}</a></td></tr>\n",
                element_path(&e.id),
                e.id,
                esc(&e.title),
                page_path(&e.location.file),
                e.id,
                esc(&e.location.to_string())
            ));
        }
        body.push_str("</tbody></table>\n");
    }
    layout(ctx, "elements.html", t.elements, &body, None)
}

fn element_page(ctx: &Ctx<'_>, id: &str, path: &str) -> String {
    let t = ctx.cat.site();
    let root = root_of(path);
    let m = &ctx.model;
    let element = m.element(id);
    let kind = crate::model::ElementType::of(id)
        .map(|k| ctx.cat.element_type_label(k))
        .unwrap_or_default();
    let title = element.map(|e| e.title.clone()).unwrap_or_default();
    let mut body = format!(
        "<h1><span class=\"id\">{id}</span> {}</h1>\n<p class=\"meta\">{}</p>\n",
        esc(&title),
        esc(kind)
    );
    match element {
        Some(e) => body.push_str(&format!(
            "<p>{} <a href=\"{root}{}#{id}\">{}</a></p>\n",
            t.defined_in,
            page_path(&e.location.file),
            esc(&e.location.to_string())
        )),
        None => body.push_str(&format!("<p class=\"note err\">{}</p>\n", t.not_defined)),
    }
    let link_to = |other: &str| {
        let label = m
            .element(other)
            .map(|e| format!(" {}", esc(&e.title)))
            .unwrap_or_default();
        format!(
            "<a class=\"id\" href=\"{root}{}\">{other}</a>{label}",
            element_path(other)
        )
    };
    let at = |file: &str, line: usize| {
        let anchor = if file.ends_with(".md") {
            String::new()
        } else {
            format!("#L{line}")
        };
        format!(
            "<a class=\"loc\" href=\"{root}{}{anchor}\">{file}:{line}</a>",
            page_path(file)
        )
    };
    // Links grouped by kind, in both directions.
    let mut outgoing: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for l in m.links_from(id) {
        outgoing
            .entry(ctx.cat.link_label(l.kind.code()))
            .or_default()
            .push(format!(
                "{} <span class=\"muted\">({})</span>",
                link_to(&l.to),
                at(&l.location.file, l.location.line)
            ));
    }
    let mut incoming: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut files: Vec<String> = Vec::new();
    for l in m.links_to(id) {
        match &l.from {
            Node::Element(from) => incoming
                .entry(ctx.cat.link_label(l.kind.code()))
                .or_default()
                .push(format!(
                    "{} <span class=\"muted\">({})</span>",
                    link_to(from),
                    at(&l.location.file, l.location.line)
                )),
            Node::File(_) => files.push(at(&l.location.file, l.location.line)),
        }
    }
    for (title, groups) in [(t.links_out, &outgoing), (t.links_in, &incoming)] {
        if groups.is_empty() {
            continue;
        }
        body.push_str(&format!("<h2>{title}</h2>\n"));
        for (kind, items) in groups {
            body.push_str(&format!("<h3>{}</h3>\n<ul>\n", esc(kind)));
            for i in items.iter().fold(Vec::<&String>::new(), |mut acc, i| {
                if !acc.contains(&i) {
                    acc.push(i);
                }
                acc
            }) {
                body.push_str(&format!("<li>{i}</li>\n"));
            }
            body.push_str("</ul>\n");
        }
    }
    if !files.is_empty() {
        files.dedup();
        body.push_str(&format!("<h2>{}</h2>\n<ul>\n", t.cited_in));
        for f in files {
            body.push_str(&format!("<li>{f}</li>\n"));
        }
        body.push_str("</ul>\n");
    }
    if let Some(graph) = local_graph(ctx, id) {
        body.push_str(&format!(
            "<h2>{}</h2>\n<pre class=\"mermaid\">{}</pre>\n",
            t.neighbourhood,
            esc(&graph)
        ));
    }
    let current = element.map(|e| e.location.file.clone());
    layout(ctx, path, &format!("{id} {title}"), &body, current.as_deref())
}

/// The element and its direct neighbours, as a small Mermaid flowchart
/// (`None` when it has no neighbour element).
fn local_graph(ctx: &Ctx<'_>, id: &str) -> Option<String> {
    let m = &ctx.model;
    let node = |x: &str| {
        let title: String = m
            .element(x)
            .map(|e| e.title.chars().take(40).collect())
            .unwrap_or_default();
        let label = if title.is_empty() {
            x.to_string()
        } else {
            format!("{x} · {title}")
        };
        format!("{}[\"{}\"]", x.replace('-', "_"), label.replace('"', "#quot;"))
    };
    let mut edges: Vec<String> = Vec::new();
    for l in m.links_from(id).filter(|l| l.kind != crate::model::LinkKind::Traces) {
        let e = format!(
            "  {} -->|{}| {}",
            node(id),
            ctx.cat.link_label(l.kind.code()),
            node(&l.to)
        );
        if !edges.contains(&e) {
            edges.push(e);
        }
    }
    for l in m.links_to(id).filter(|l| l.kind != crate::model::LinkKind::Traces) {
        if let Node::Element(from) = &l.from {
            let e = format!(
                "  {} -->|{}| {}",
                node(from),
                ctx.cat.link_label(l.kind.code()),
                node(id)
            );
            if !edges.contains(&e) {
                edges.push(e);
            }
        }
    }
    if edges.is_empty() {
        return None;
    }
    Some(format!(
        "flowchart LR\n{}\n  style {} stroke-width:3px\n",
        edges.join("\n"),
        id.replace('-', "_")
    ))
}

fn graph_page(ctx: &Ctx<'_>) -> String {
    let t = ctx.cat.site();
    let mermaid = crate::export::graph::to_mermaid(&ctx.model, ctx.cat);
    let body = format!(
        "<h1>{}</h1>\n<p class=\"meta\">{}</p>\n<pre class=\"mermaid graph\">{}</pre>\n",
        t.graph,
        t.graph_hint,
        esc(&mermaid)
    );
    layout(ctx, "graphe.html", t.graph, &body, None)
}

fn checks_page(ctx: &Ctx<'_>) -> String {
    let t = ctx.cat.site();
    let report = run_with(ctx.project, &ctx.model, &ctx.config);
    let mut body = format!("<h1>{}</h1>\n", t.checks);
    if report.findings.is_empty() {
        body.push_str(&format!("<p class=\"note ok\">{}</p>\n", t.no_finding));
    } else {
        body.push_str(&format!(
            "<table class=\"findings\"><thead><tr><th>{}</th><th>{}</th><th>{}</th></tr></thead><tbody>\n",
            t.severity, t.message, t.location
        ));
        let mut l = Linker::new(&ctx.model, "verifications.html", None);
        for sev in [Severity::Error, Severity::Warning, Severity::Info] {
            for f in report.findings.iter().filter(|f| f.severity == sev) {
                let loc = f
                    .location
                    .as_ref()
                    .filter(|loc| ctx.project.exists(&loc.file))
                    .map(|loc| {
                        let anchor = if loc.file.ends_with(".md") {
                            String::new()
                        } else {
                            format!("#L{}", loc.line)
                        };
                        format!(
                            "<a href=\"{}{anchor}\">{}</a>",
                            page_path(&loc.file),
                            esc(&loc.to_string())
                        )
                    })
                    .unwrap_or_default();
                body.push_str(&format!(
                    "<tr class=\"{}\"><td><span class=\"tag {}\">{}</span><br><code class=\"muted\">{}</code></td><td>{}</td><td>{loc}</td></tr>\n",
                    sev.code(),
                    sev.code(),
                    sev.code(),
                    f.check,
                    l.text(&ctx.cat.message(&f.message), 0)
                ));
            }
        }
        body.push_str("</tbody></table>\n");
    }
    layout(ctx, "verifications.html", t.checks, &body, None)
}

fn search_index(ctx: &Ctx<'_>) -> String {
    let mut entries = Vec::new();
    for e in ctx.model.elements() {
        entries.push(json!({ "t": format!("{} {}", e.id, e.title), "u": element_path(&e.id), "k": ctx.cat.element_type_label(e.kind) }));
    }
    for f in ctx.project.docs() {
        entries.push(json!({ "t": file_title(f), "u": page_path(&f.rel), "k": f.rel }));
    }
    format!(
        "window.CYANOPLAN_INDEX = {};\n",
        serde_json::to_string(&entries).unwrap_or_else(|_| "[]".into())
    )
}

/// A single printable page with the whole design, for the PDF.
pub fn print_document(project: &Project, opts: &Options, cat: &dyn Catalog, cache: &mut Cache) -> String {
    let model = extract(project);
    let config = Config::load(project);
    let status = status(project, &model, &config);
    let name = config
        .raw
        .get("project")
        .and_then(|v| v.as_str())
        .unwrap_or("Cyanoplan")
        .to_string();
    let ctx = Ctx {
        project,
        model,
        config,
        status,
        cat,
        opts,
        name,
        date: today_utc(),
        tree: Vec::new(),
    };
    let t = cat.site();
    let mut toc = String::new();
    let mut sections = String::new();
    for (i, f) in project.docs().iter().enumerate() {
        let anchor = format!("f{i}");
        toc.push_str(&format!(
            "<li><a href=\"#{anchor}\">{}</a> <code>{}</code></li>\n",
            esc(&file_title(f)),
            esc(&f.rel)
        ));
        let body = doc_page(&ctx, f, "print.html", cache, false);
        sections.push_str(&format!("<section class=\"file\" id=\"{anchor}\">\n{body}</section>\n"));
    }
    let mermaid = if sections.contains("class=\"mermaid") {
        format!(
            "<script>{}</script>\n<script>mermaid.initialize({{startOnLoad:true,securityLevel:'strict'}});</script>\n",
            String::from_utf8_lossy(MERMAID)
        )
    } else {
        String::new()
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>{title} — {name}</title>
<style>{STYLE}</style>
</head>
<body class="print">
<main>
<section class="cover">
<p class="meta">{title}</p>
<h1>{name}</h1>
<p class="meta">{profile} : {prof} · {date} · Cyanoplan {version}</p>
<h2>{progress}</h2>
{table}
<h2>{coverage}</h2>
{cov}
</section>
<section class="toc"><h2>{contents}</h2><ol>
{toc}</ol></section>
{sections}</main>
{mermaid}</body>
</html>
"#,
        title = t.print_title,
        name = esc(&ctx.name),
        profile = t.profile,
        prof = esc(&ctx.status.profile),
        date = ctx.date,
        version = crate::VERSION,
        progress = t.progress,
        table = status_table(&ctx),
        coverage = t.coverage,
        cov = coverage_list(&ctx),
        contents = t.contents,
    )
}
