//! Language server (`cyanoplan lsp`): the checks, the definitions and the
//! citations of the design, live in any editor that speaks the Language
//! Server Protocol (VS Code, Cursor, Neovim, Zed, Helix, JetBrains…).
//!
//! JSON-RPC over stdin and stdout with `Content-Length` headers; documents
//! are synchronised whole (see ADR-0014). The server works on the texts the
//! editor holds, saved or not.

use std::collections::{BTreeSet, HashMap};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::checks::run_with;
use crate::core::ids::positions;
use crate::core::{Config, Project, Severity};
use crate::extract::extract;
use crate::i18n::Catalog;
use crate::model::{ElementType, Model};

const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_REQUEST: i64 = -32600;
/// Error code of a request received after `shutdown`.
const INVALID_AFTER_SHUTDOWN: i64 = -32600;

/// Completion item kind « Reference ».
const COMPLETION_REFERENCE: u64 = 18;

/// Where the analysis of the design stands.
struct Analysis {
    project: Project,
    model: Model,
}

pub struct Server {
    cat: &'static dyn Catalog,
    /// Folders the editor opened.
    workspace: Vec<PathBuf>,
    /// Folder of the design project (the one with `cyanoplan.json` or `docs/`).
    root: Option<PathBuf>,
    /// Texts of the documents open in the editor, by URI.
    open: HashMap<String, String>,
    /// URIs that currently show diagnostics.
    published: BTreeSet<String>,
    analysis: Option<Analysis>,
    /// Positions count UTF-8 bytes instead of UTF-16 units.
    utf8: bool,
    shutdown: bool,
    /// Set by `exit`: the process code.
    pub exit: Option<u8>,
}

impl Server {
    pub fn new(cat: &'static dyn Catalog) -> Self {
        Self {
            cat,
            workspace: Vec::new(),
            root: None,
            open: HashMap::new(),
            published: BTreeSet::new(),
            analysis: None,
            utf8: false,
            shutdown: false,
            exit: None,
        }
    }

    /// Handles one message; returns the messages to send back.
    pub fn handle(&mut self, msg: &Value) -> Vec<Value> {
        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(Value::as_str).unwrap_or_default();
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        if method.is_empty() {
            return Vec::new(); // a response to a request of ours: none are sent
        }
        let Some(id) = id else {
            return self.notification(method, &params);
        };
        if self.shutdown {
            return vec![error(id, INVALID_AFTER_SHUTDOWN, "shutdown")];
        }
        let mut out = Vec::new();
        let result = match method {
            "initialize" => Ok(self.initialize(&params)),
            "shutdown" => {
                self.shutdown = true;
                Ok(Value::Null)
            }
            "textDocument/hover" => Ok(self.hover(&params)),
            "textDocument/definition" => Ok(self.definition(&params)),
            "textDocument/references" => Ok(self.references(&params)),
            "textDocument/completion" => Ok(self.completion(&params)),
            "cyanoplan/design" => {
                if self.analysis.is_none() {
                    out.extend(self.analyse());
                }
                Ok(self.design())
            }
            _ => Err((METHOD_NOT_FOUND, format!("Method not found: {method}"))),
        };
        out.insert(
            0,
            match result {
                Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
                Err((code, message)) => error(id, code, &message),
            },
        );
        out
    }

    fn notification(&mut self, method: &str, params: &Value) -> Vec<Value> {
        let uri = params
            .pointer("/textDocument/uri")
            .and_then(Value::as_str)
            .unwrap_or_default();
        match method {
            "initialized" => self.analyse(),
            "exit" => {
                self.exit = Some(if self.shutdown { 0 } else { 1 });
                Vec::new()
            }
            "textDocument/didOpen" => {
                let text = params
                    .pointer("/textDocument/text")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                self.open.insert(uri.to_string(), text.to_string());
                if self.root.is_none() {
                    self.root = uri_to_path(uri).and_then(|p| find_root_above(&p));
                }
                self.analyse()
            }
            "textDocument/didChange" => {
                // Whole-document synchronisation: the last change holds the text.
                if let Some(text) = params
                    .get("contentChanges")
                    .and_then(Value::as_array)
                    .and_then(|c| c.last())
                    .and_then(|c| c.get("text"))
                    .and_then(Value::as_str)
                {
                    self.open.insert(uri.to_string(), text.to_string());
                }
                self.analyse()
            }
            "textDocument/didClose" => {
                self.open.remove(uri);
                self.analyse()
            }
            "textDocument/didSave" | "workspace/didChangeWatchedFiles" => self.analyse(),
            _ => Vec::new(), // $/cancelRequest, $/setTrace…
        }
    }

    fn initialize(&mut self, params: &Value) -> Value {
        let mut folders: Vec<PathBuf> = params
            .get("workspaceFolders")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|f| f.get("uri").and_then(Value::as_str).and_then(uri_to_path))
            .collect();
        if folders.is_empty() {
            folders.extend(params.get("rootUri").and_then(Value::as_str).and_then(uri_to_path));
        }
        self.root = folders.iter().find_map(|f| find_root_in(f));
        self.workspace = folders;
        self.utf8 = params
            .pointer("/capabilities/general/positionEncodings")
            .and_then(Value::as_array)
            .is_some_and(|e| e.iter().any(|v| v == "utf-8"));
        json!({
            "capabilities": {
                "positionEncoding": if self.utf8 { "utf-8" } else { "utf-16" },
                "textDocumentSync": { "openClose": true, "change": 1, "save": { "includeText": false } },
                "hoverProvider": true,
                "definitionProvider": true,
                "referencesProvider": true,
                "completionProvider": { "triggerCharacters": ["-"] },
            },
            "serverInfo": { "name": "cyanoplan", "version": crate::VERSION },
        })
    }

    /// Rebuilds the model from the disk and the open documents, and
    /// publishes the diagnostics of every file.
    fn analyse(&mut self) -> Vec<Value> {
        let Some(root) = self.root.clone() else {
            return Vec::new();
        };
        let mut project = Project::load(&root);
        for (uri, text) in &self.open {
            if let Some(rel) = uri_to_path(uri).and_then(|p| relative(&root, &p)) {
                project.set_text(&rel, text.clone());
            }
        }
        let model = extract(&project);
        let config = Config::load(&project);
        let report = run_with(&project, &model, &config);

        let mut by_file: HashMap<String, Vec<Value>> = HashMap::new();
        for f in &report.findings {
            let Some(loc) = &f.location else { continue };
            let line = loc.line.saturating_sub(1);
            let text = self.line_of(&project, &loc.file, line);
            let end = self.units(&text, text.len());
            by_file.entry(loc.file.clone()).or_default().push(json!({
                "range": { "start": { "line": line, "character": 0 }, "end": { "line": line, "character": end } },
                "severity": match f.severity {
                    Severity::Error => 1,
                    Severity::Warning => 2,
                    Severity::Info => 3,
                },
                "code": f.check,
                "source": "cyanoplan",
                "message": self.cat.message(&f.message),
            }));
        }
        let mut out = Vec::new();
        let mut now = BTreeSet::new();
        let mut files: Vec<_> = by_file.into_iter().collect();
        files.sort_by(|a, b| a.0.cmp(&b.0));
        for (file, diagnostics) in files {
            let uri = path_to_uri(&rel_path(&root, &file));
            now.insert(uri.clone());
            out.push(notify(
                "textDocument/publishDiagnostics",
                json!({ "uri": uri, "diagnostics": diagnostics }),
            ));
        }
        for uri in self.published.difference(&now) {
            out.push(notify(
                "textDocument/publishDiagnostics",
                json!({ "uri": uri, "diagnostics": [] }),
            ));
        }
        self.published = now;
        out.push(notify(
            "cyanoplan/changed",
            json!({
                "errors": report.count(Severity::Error),
                "warnings": report.count(Severity::Warning),
                "infos": report.count(Severity::Info),
            }),
        ));
        self.analysis = Some(Analysis { project, model });
        out
    }

    /// Line `line` (from 0) of a project file, as the editor holds it.
    fn line_of(&self, project: &Project, rel: &str, line: usize) -> String {
        let text = project
            .docs()
            .iter()
            .find(|f| f.rel == rel)
            .map_or_else(|| project.read(rel), |f| f.text.clone());
        text.lines().nth(line).unwrap_or_default().to_string()
    }

    /// Position units (UTF-16 or UTF-8) of the first `byte` bytes of a line.
    fn units(&self, line: &str, byte: usize) -> usize {
        let head = &line[..byte.min(line.len())];
        if self.utf8 {
            head.len()
        } else {
            head.encode_utf16().count()
        }
    }

    /// Byte offset of a position in a line.
    fn byte_at(&self, line: &str, units: usize) -> usize {
        if self.utf8 {
            return units.min(line.len());
        }
        let mut count = 0;
        for (i, c) in line.char_indices() {
            if count >= units {
                return i;
            }
            count += c.len_utf16();
        }
        line.len()
    }

    /// Text of the line of a position, and the byte offset of the cursor.
    fn cursor(&self, params: &Value) -> Option<(String, usize)> {
        let uri = params.pointer("/textDocument/uri")?.as_str()?;
        let line = params.pointer("/position/line")?.as_u64()? as usize;
        let character = params.pointer("/position/character")?.as_u64()? as usize;
        let text = match self.open.get(uri) {
            Some(t) => t.clone(),
            None => std::fs::read_to_string(uri_to_path(uri)?).ok()?,
        };
        let line_text = text.lines().nth(line).unwrap_or_default().to_string();
        let byte = self.byte_at(&line_text, character);
        Some((line_text, byte))
    }

    /// The identifier under the cursor.
    fn identifier(&self, params: &Value) -> Option<String> {
        let (line, byte) = self.cursor(params)?;
        positions(&line)
            .into_iter()
            .find(|(start, end, _)| *start <= byte && byte <= *end)
            .map(|(_, _, id)| id.to_string())
    }

    fn location(&self, file: &str, line: usize) -> Option<Value> {
        let root = self.root.as_ref()?;
        let line = line.saturating_sub(1);
        Some(json!({
            "uri": path_to_uri(&rel_path(root, file)),
            "range": { "start": { "line": line, "character": 0 }, "end": { "line": line, "character": 0 } },
        }))
    }

    fn hover(&self, params: &Value) -> Value {
        let (Some(id), Some(a)) = (self.identifier(params), &self.analysis) else {
            return Value::Null;
        };
        let site = self.cat.site();
        let cited = a.model.links_to(&id).count();
        let text = match a.model.element(&id) {
            Some(e) => format!(
                "**{id}** · {}\n\n{}\n\n{} `{}`, {} {} · {} : {cited}",
                self.cat.element_type_label(e.kind),
                e.title,
                site.defined_in,
                e.location.file,
                site.line,
                e.location.line,
                site.links_in,
            ),
            None => format!("**{id}** · {}", site.not_defined),
        };
        json!({ "contents": { "kind": "markdown", "value": text } })
    }

    fn definition(&self, params: &Value) -> Value {
        let (Some(id), Some(a)) = (self.identifier(params), &self.analysis) else {
            return Value::Null;
        };
        a.model
            .element(&id)
            .and_then(|e| self.location(&e.location.file, e.location.line))
            .unwrap_or(Value::Null)
    }

    fn references(&self, params: &Value) -> Value {
        let (Some(id), Some(a)) = (self.identifier(params), &self.analysis) else {
            return Value::Null;
        };
        let mut places: BTreeSet<(String, usize)> = a
            .model
            .links_to(&id)
            .map(|l| (l.location.file.clone(), l.location.line))
            .collect();
        let declaration = params.pointer("/context/includeDeclaration").and_then(Value::as_bool);
        if let Some(e) = a.model.element(&id).filter(|_| declaration != Some(false)) {
            places.insert((e.location.file.clone(), e.location.line));
        }
        Value::Array(places.iter().filter_map(|(f, l)| self.location(f, *l)).collect())
    }

    fn completion(&self, params: &Value) -> Value {
        let (Some((line, byte)), Some(a)) = (self.cursor(params), &self.analysis) else {
            return json!([]);
        };
        let before = &line[..byte];
        // `RG-`, `RG-00`, `ADR-1`… right before the cursor.
        let start = before
            .char_indices()
            .rev()
            .take_while(|(_, c)| c.is_ascii_alphanumeric() || *c == '-')
            .last()
            .map_or(byte, |(i, _)| i);
        let typed = &before[start..];
        let Some((prefix, digits)) = typed.split_once('-') else {
            return json!([]);
        };
        if ElementType::ALL.iter().all(|t| t.prefix() != prefix) || !digits.chars().all(|c| c.is_ascii_digit()) {
            return json!([]);
        }
        let position = params.get("position").cloned().unwrap_or(Value::Null);
        let range = json!({
            "start": { "line": position["line"], "character": self.units(&line, start) },
            "end": position,
        });
        let items: Vec<Value> = a
            .model
            .elements()
            .into_iter()
            .filter(|e| e.id.starts_with(typed))
            .map(|e| {
                json!({
                    "label": e.id,
                    "kind": COMPLETION_REFERENCE,
                    "detail": e.title,
                    "documentation": self.cat.element_type_label(e.kind),
                    "filterText": e.id,
                    "textEdit": { "range": range, "newText": e.id },
                })
            })
            .collect();
        json!({ "isIncomplete": false, "items": items })
    }

    /// The design for the editor's side view: layers with their status and
    /// elements, and the totals of the checks.
    fn design(&self) -> Value {
        let (Some(root), Some(a)) = (&self.root, &self.analysis) else {
            return Value::Null;
        };
        let config = Config::load(&a.project);
        let status = crate::status::status(&a.project, &a.model, &config);
        let layers: Vec<Value> = status
            .layers
            .iter()
            .map(|l| {
                let elements: Vec<Value> = a
                    .model
                    .elements()
                    .into_iter()
                    .filter(|e| e.kind.layer() == l.layer)
                    .map(|e| {
                        json!({
                            "id": e.id,
                            "title": e.title,
                            "type": self.cat.element_type_label(e.kind),
                            "location": self.location(&e.location.file, e.location.line),
                        })
                    })
                    .collect();
                json!({
                    "layer": l.layer,
                    "label": self.cat.layer_label(&l.layer),
                    "status": l.status,
                    "errors": l.errors,
                    "warnings": l.warnings,
                    "elements": elements,
                })
            })
            .collect();
        json!({
            "root": path_to_uri(root),
            "profile": status.profile,
            "layers": layers,
            "nextToValidate": status.next_to_validate().map(|l| l.layer.clone()),
        })
    }
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn notify(method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "method": method, "params": params })
}

/// Whether a folder is a design project.
fn is_project(dir: &Path) -> bool {
    dir.join("cyanoplan.json").is_file()
}

/// The project in a workspace folder: the folder itself, or one of its
/// sub-folders (two levels down).
fn find_root_in(dir: &Path) -> Option<PathBuf> {
    if is_project(dir) {
        return Some(dir.to_path_buf());
    }
    let children = |d: &Path| -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')))
            .collect();
        v.sort();
        v
    };
    for child in children(dir) {
        if is_project(&child) {
            return Some(child);
        }
        if let Some(found) = children(&child).into_iter().find(|c| is_project(c)) {
            return Some(found);
        }
    }
    None
}

/// The project holding a file: the nearest folder above with `cyanoplan.json`.
fn find_root_above(file: &Path) -> Option<PathBuf> {
    file.ancestors().skip(1).find(|d| is_project(d)).map(Path::to_path_buf)
}

/// Path of `file` relative to `root`, with `/`.
fn relative(root: &Path, file: &Path) -> Option<String> {
    let rel = file.strip_prefix(root).ok()?;
    Some(
        rel.components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/"),
    )
}

fn rel_path(root: &Path, rel: &str) -> PathBuf {
    rel.split('/').fold(root.to_path_buf(), |p, part| p.join(part))
}

/// Path of a `file://` URI.
pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let decoded = crate::site::server::percent_decode(rest);
    // `/C:/x` on Windows.
    let bytes = decoded.as_bytes();
    if bytes.len() > 2 && bytes[0] == b'/' && bytes[2] == b':' && bytes[1].is_ascii_alphabetic() {
        return Some(PathBuf::from(&decoded[1..]));
    }
    Some(PathBuf::from(decoded))
}

/// `file://` URI of a path.
pub fn path_to_uri(path: &Path) -> String {
    crate::site::pdf::file_url(path)
}

/// Reads one message (`Content-Length` header, then the body); `None` at
/// the end of the input.
pub fn read_message(input: &mut impl BufRead) -> std::io::Result<Option<Value>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            if length.is_some() {
                break;
            }
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse::<usize>().ok();
            }
        }
    }
    let mut body = vec![0; length.unwrap_or(0)];
    input.read_exact(&mut body)?;
    Ok(Some(serde_json::from_slice(&body).unwrap_or_else(
        |e| json!({ "jsonrpc": "2.0", "method": "$/invalid", "params": e.to_string() }),
    )))
}

pub fn write_message(output: &mut impl Write, msg: &Value) -> std::io::Result<()> {
    let body = msg.to_string();
    write!(output, "Content-Length: {}\r\n\r\n{body}", body.len())?;
    output.flush()
}

/// Serves until `exit` or the end of the input; returns the exit code.
pub fn run(server: &mut Server, mut input: impl BufRead, mut output: impl Write) -> std::io::Result<u8> {
    while let Some(msg) = read_message(&mut input)? {
        if msg.get("method").and_then(Value::as_str) == Some("$/invalid") {
            let reply = error(Value::Null, INVALID_REQUEST, "invalid JSON");
            write_message(&mut output, &reply)?;
            continue;
        }
        for reply in server.handle(&msg) {
            write_message(&mut output, &reply)?;
        }
        if let Some(code) = server.exit {
            return Ok(code);
        }
    }
    Ok(if server.shutdown { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::i18n::{Lang, catalog};

    fn uri(p: &TestProject, rel: &str) -> String {
        path_to_uri(&rel_path(p.dir.path(), rel))
    }

    fn request(id: u64, method: &str, params: Value) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
    }

    fn started(p: &TestProject) -> (Server, Vec<Value>) {
        let mut s = Server::new(catalog(Lang::default()));
        let root = path_to_uri(p.dir.path());
        let init = s.handle(&request(
            1,
            "initialize",
            json!({ "rootUri": root, "capabilities": {} }),
        ));
        assert_eq!(init[0]["result"]["capabilities"]["positionEncoding"], "utf-16");
        let out = s.handle(&json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }));
        (s, out)
    }

    fn at(p: &TestProject, rel: &str, line: u64, character: u64) -> Value {
        json!({ "textDocument": { "uri": uri(p, rel) }, "position": { "line": line, "character": character } })
    }

    /// Line (from 0) and column of the first `needle` in a file.
    fn find(p: &TestProject, rel: &str, needle: &str) -> (u64, u64) {
        let text = std::fs::read_to_string(rel_path(p.dir.path(), rel)).unwrap();
        for (i, l) in text.lines().enumerate() {
            if let Some(c) = l.find(needle) {
                return (i as u64, l[..c].encode_utf16().count() as u64);
            }
        }
        panic!("{needle} not in {rel}");
    }

    #[test]
    fn a_clean_project_has_no_problem() {
        let p = TestProject::from_profile("web", &[]);
        let (_, out) = started(&p);
        let changed = out.iter().find(|m| m["method"] == "cyanoplan/changed").unwrap();
        assert_eq!(changed["params"]["errors"], 0);
        assert_eq!(changed["params"]["warnings"], 0);
    }

    #[test]
    fn unsaved_edits_show_and_clear_problems() {
        let p = TestProject::from_profile("web", &[]);
        let (mut s, _) = started(&p);
        let rel = "docs/02-regles-metier/regles.md";
        let u = uri(&p, rel);
        let text = std::fs::read_to_string(rel_path(p.dir.path(), rel)).unwrap();
        s.handle(&json!({ "jsonrpc": "2.0", "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": u, "languageId": "markdown", "version": 1, "text": text } } }));
        let broken = format!("{text}\n| RG-001 | Doublon | — |\n");
        let out = s.handle(&json!({ "jsonrpc": "2.0", "method": "textDocument/didChange",
            "params": { "textDocument": { "uri": u, "version": 2 }, "contentChanges": [{ "text": broken }] } }));
        let diags: Vec<&Value> = out
            .iter()
            .filter(|m| m["method"] == "textDocument/publishDiagnostics" && m["params"]["uri"] == u)
            .flat_map(|m| m["params"]["diagnostics"].as_array().unwrap())
            .collect();
        assert!(
            diags.iter().any(|d| d["code"] == "duplicate-id" && d["severity"] == 1),
            "{diags:?}"
        );
        assert!(
            std::fs::read_to_string(rel_path(p.dir.path(), rel)).unwrap() == text,
            "disk untouched"
        );

        let out = s.handle(&json!({ "jsonrpc": "2.0", "method": "textDocument/didChange",
            "params": { "textDocument": { "uri": u, "version": 3 }, "contentChanges": [{ "text": text }] } }));
        let cleared = out.iter().any(|m| {
            m["method"] == "textDocument/publishDiagnostics"
                && m["params"]["uri"] == u
                && m["params"]["diagnostics"].as_array().unwrap().is_empty()
        });
        assert!(cleared, "{out:?}");
    }

    #[test]
    fn hover_definition_and_references() {
        let p = TestProject::from_profile("web", &[]);
        let (mut s, _) = started(&p);
        let feature = "docs/02-regles-metier/features/commande.feature";
        let (line, col) = find(&p, feature, "RG-003");
        let r = s.handle(&request(2, "textDocument/hover", at(&p, feature, line, col + 2)));
        let hover = r[0]["result"]["contents"]["value"].as_str().unwrap();
        assert!(hover.starts_with("**RG-003** · Règle de gestion"), "{hover}");
        assert!(hover.contains("docs/02-regles-metier/regles.md"), "{hover}");

        let r = s.handle(&request(3, "textDocument/definition", at(&p, feature, line, col)));
        assert_eq!(r[0]["result"]["uri"], uri(&p, "docs/02-regles-metier/regles.md"));

        let mut params = at(&p, feature, line, col);
        params["context"] = json!({ "includeDeclaration": true });
        let r = s.handle(&request(4, "textDocument/references", params));
        let refs = r[0]["result"].as_array().unwrap();
        assert!(refs.len() > 2, "{refs:?}");
        assert!(refs.iter().any(|l| l["uri"] == uri(&p, feature)));

        // Not on an identifier.
        let r = s.handle(&request(5, "textDocument/hover", at(&p, feature, 0, 0)));
        assert!(r[0]["result"].is_null() || r[0]["result"]["contents"]["value"].as_str().is_some());
    }

    #[test]
    fn completion_offers_identifiers_of_the_typed_type() {
        let p = TestProject::from_profile("web", &[]);
        let (mut s, _) = started(&p);
        let rel = "docs/03-uml/cas-utilisation.md";
        let u = uri(&p, rel);
        let text = "Voir é RG-00\n";
        s.handle(&json!({ "jsonrpc": "2.0", "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": u, "languageId": "markdown", "version": 1, "text": text } } }));
        // After « RG-00 »: column 12 in UTF-16 (« é » is one unit).
        let r = s.handle(&request(2, "textDocument/completion", at(&p, rel, 0, 12)));
        let items = r[0]["result"]["items"].as_array().unwrap();
        assert!(!items.is_empty());
        assert!(items.iter().all(|i| i["label"].as_str().unwrap().starts_with("RG-00")));
        assert_eq!(items[0]["textEdit"]["range"]["start"]["character"], 7);
        let r = s.handle(&request(3, "textDocument/completion", at(&p, rel, 0, 4)));
        assert_eq!(r[0]["result"], json!([]));
    }

    #[test]
    fn design_lists_layers_and_elements() {
        let p = TestProject::from_profile("web", &[]);
        let (mut s, _) = started(&p);
        let r = s.handle(&request(2, "cyanoplan/design", json!({})));
        let layers = r[0]["result"]["layers"].as_array().unwrap();
        let rules = layers.iter().find(|l| l["layer"] == "02-regles-metier").unwrap();
        assert_eq!(rules["status"], "draft");
        assert!(
            rules["elements"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["id"] == "RG-001")
        );
    }

    #[test]
    fn transport_and_lifecycle() {
        let p = TestProject::from_profile("web", &[]);
        let root = path_to_uri(p.dir.path());
        let frame = |v: Value| {
            let b = v.to_string();
            format!("Content-Length: {}\r\n\r\n{b}", b.len())
        };
        let input = [
            frame(request(1, "initialize", json!({ "rootUri": root, "capabilities": {} }))),
            frame(json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} })),
            frame(request(2, "shutdown", Value::Null)),
            frame(json!({ "jsonrpc": "2.0", "method": "exit" })),
        ]
        .concat();
        let mut out = Vec::new();
        let code = run(&mut Server::new(catalog(Lang::default())), input.as_bytes(), &mut out).unwrap();
        assert_eq!(code, 0);
        let mut reader = std::io::BufReader::new(out.as_slice());
        let first = read_message(&mut reader).unwrap().unwrap();
        assert_eq!(first["result"]["serverInfo"]["name"], "cyanoplan");
    }

    #[test]
    fn uris_round_trip() {
        let p = Path::new("/tmp/mon projet/é.md");
        assert_eq!(uri_to_path(&path_to_uri(p)).unwrap(), p);
        assert_eq!(uri_to_path("file:///C:/x/a.md").unwrap(), PathBuf::from("C:/x/a.md"));
        assert_eq!(uri_to_path("untitled:1"), None);
    }
}
