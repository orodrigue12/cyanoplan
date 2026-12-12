//! MCP server (`cyanoplan mcp`): the design of a project, as tools and
//! resources for AI agents, over JSON-RPC on stdin and stdout.
//!
//! The server follows the stateless protocol of MCP 2026-07-28: every
//! request carries its protocol version in `params._meta`, and
//! `server/discover` describes the server. Clients of earlier versions
//! (2024-11-05 to 2025-11-25) open with `initialize`; the server then
//! answers them as those versions define. Nothing but JSON-RPC messages is
//! written on stdout, one per line (see ADR-0013).

use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use unicode_normalization::UnicodeNormalization;

use crate::checks::run_all;
use crate::core::{Config, Project};
use crate::extract::extract;
use crate::i18n::Catalog;
use crate::model::{ElementType, LinkKind, Model, Node};

/// Protocol version of the stateless protocol.
pub const PROTOCOL: &str = "2026-07-28";
/// Earlier versions, served after `initialize`; the first is preferred.
pub const LEGACY: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_SERVER: &str = "io.modelcontextprotocol/serverInfo";
const URI_PREFIX: &str = "cyanoplan:///";

// JSON-RPC and MCP error codes.
const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const UNSUPPORTED_VERSION: i64 = -32022;

/// A JSON-RPC error.
struct RpcError {
    code: i64,
    message: String,
    data: Option<Value>,
}

impl RpcError {
    fn new(code: i64, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }
}

/// The server of one project.
pub struct Server {
    root: PathBuf,
    cat: &'static dyn Catalog,
    /// Version agreed with `initialize`, for a client of an earlier version.
    legacy: Option<String>,
}

impl Server {
    pub fn new(root: &Path, cat: &'static dyn Catalog) -> Self {
        Self {
            root: root.to_path_buf(),
            cat,
            legacy: None,
        }
    }

    /// Answers one line of input; `None` for a notification.
    pub fn handle(&mut self, line: &str) -> Option<Value> {
        let msg: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => return Some(error_response(Value::Null, RpcError::new(PARSE_ERROR, e.to_string()))),
        };
        let Some(obj) = msg.as_object() else {
            return Some(error_response(
                Value::Null,
                RpcError::new(INVALID_REQUEST, "a JSON-RPC object is expected"),
            ));
        };
        let id = obj.get("id").cloned();
        let Some(method) = obj.get("method").and_then(Value::as_str) else {
            // A response from the client, or an invalid message.
            return id.map(|id| error_response(id, RpcError::new(INVALID_REQUEST, "method is missing")));
        };
        let params = obj.get("params").cloned().unwrap_or_else(|| json!({}));
        let id = id?; // notifications (initialized, cancelled…) need no answer
        Some(match self.request(method, &params) {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err(e) => error_response(id, e),
        })
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value, RpcError> {
        match method {
            "initialize" => return Ok(self.initialize(params)),
            "ping" if self.legacy.is_some() => return Ok(json!({})),
            _ => {}
        }
        if self.legacy.is_none() {
            check_version(params)?;
        }
        let mut result = match method {
            "server/discover" => self.discover(),
            "tools/list" => json!({ "tools": self.tools() }),
            "tools/call" => self.call(params)?,
            "resources/list" => json!({ "resources": self.resources() }),
            "resources/read" => self.read(params)?,
            "resources/templates/list" => json!({ "resourceTemplates": [] }),
            _ => return Err(RpcError::new(METHOD_NOT_FOUND, format!("Method not found: {method}"))),
        };
        if self.legacy.is_none() {
            result["resultType"] = json!("complete");
            result["_meta"] = json!({ META_SERVER: server_info() });
        }
        Ok(result)
    }

    /// Handshake of a client of an earlier version.
    fn initialize(&mut self, params: &Value) -> Value {
        let asked = params
            .get("protocolVersion")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let version = LEGACY.iter().find(|v| **v == asked).copied().unwrap_or(LEGACY[0]);
        self.legacy = Some(version.to_string());
        json!({
            "protocolVersion": version,
            "capabilities": { "tools": {}, "resources": {} },
            "serverInfo": server_info(),
            "instructions": self.cat.mcp().instructions,
        })
    }

    fn discover(&self) -> Value {
        json!({
            "supportedVersions": [PROTOCOL],
            "capabilities": { "tools": {}, "resources": {} },
            "instructions": self.cat.mcp().instructions,
        })
    }

    fn tools(&self) -> Value {
        let t = self.cat.mcp();
        let string = |d: &str| json!({ "type": "string", "description": d });
        let boolean = |d: &str| json!({ "type": "boolean", "description": d });
        let none = json!({ "type": "object", "additionalProperties": false });
        let read_only = json!({ "readOnlyHint": true, "openWorldHint": false });
        let writes = json!({
            "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false
        });
        json!([
            { "name": "check", "title": "check", "description": t.check,
              "inputSchema": none, "annotations": read_only },
            { "name": "status", "title": "status", "description": t.status,
              "inputSchema": none, "annotations": read_only },
            { "name": "get_element", "title": "get_element", "description": t.get_element,
              "inputSchema": { "type": "object", "properties": { "id": string(t.id) },
                               "required": ["id"], "additionalProperties": false },
              "annotations": read_only },
            { "name": "search", "title": "search", "description": t.search,
              "inputSchema": { "type": "object", "properties": {
                  "query": string(t.query),
                  "type": { "type": "string", "description": t.kind, "enum": type_names() },
                  "limit": { "type": "integer", "minimum": 1, "maximum": 500, "description": t.limit },
              }, "required": ["query"], "additionalProperties": false },
              "annotations": read_only },
            { "name": "neighbourhood", "title": "neighbourhood", "description": t.neighbourhood,
              "inputSchema": { "type": "object", "properties": {
                  "id": string(t.id),
                  "depth": { "type": "integer", "minimum": 1, "maximum": 3, "description": t.depth },
              }, "required": ["id"], "additionalProperties": false },
              "annotations": read_only },
            { "name": "trace", "title": "trace", "description": t.trace,
              "inputSchema": { "type": "object", "properties": { "check_only": boolean(t.check_only) },
                               "additionalProperties": false },
              "annotations": { "readOnlyHint": false, "destructiveHint": false,
                               "idempotentHint": true, "openWorldHint": false } },
            { "name": "add", "title": "add", "description": t.add,
              "inputSchema": { "type": "object", "properties": {
                  "type": { "type": "string", "description": t.add_type, "enum": type_names() },
                  "title": string(t.title),
                  "dry_run": boolean(t.dry_run),
              }, "required": ["type", "title"], "additionalProperties": false },
              "annotations": writes },
        ])
    }

    fn call(&self, params: &Value) -> Result<Value, RpcError> {
        let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
        let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
        let project = Project::load(&self.root);
        if !project.has_docs() && name != "status" {
            return Ok(tool_error(self.cat.mcp().no_docs));
        }
        let outcome = match name {
            "check" => Ok(crate::export::report::to_json(&run_all(&project), self.cat)),
            "status" => {
                if !project.has_docs() {
                    return Ok(tool_error(self.cat.mcp().no_docs));
                }
                let model = extract(&project);
                let config = Config::load(&project);
                Ok(crate::cli::status_json(&crate::status::status(
                    &project, &model, &config,
                )))
            }
            "get_element" => self.get_element(&extract(&project), &args),
            "search" => Ok(search(&extract(&project), &args)),
            "neighbourhood" => self.neighbourhood(&extract(&project), &args),
            "trace" => trace(&project, self.cat, &args),
            "add" => add(&project, self.cat, &args),
            _ => return Err(RpcError::new(INVALID_PARAMS, format!("Unknown tool: {name}"))),
        };
        Ok(match outcome {
            Ok(value) => json!({
                "content": [{ "type": "text", "text": serde_json::to_string_pretty(&value).unwrap_or_default() }],
                "isError": false,
            }),
            Err(message) => tool_error(&message),
        })
    }

    fn get_element(&self, model: &Model, args: &Value) -> Result<Value, String> {
        let id = arg_str(args, "id")?;
        let cited: Vec<Value> = model.links_to(id).map(link_in).collect();
        let Some(e) = model.element(id) else {
            if cited.is_empty() {
                return Err(format!("{} : {id}", self.cat.mcp().unknown_element));
            }
            return Ok(json!({ "id": id, "defined": false, "linksIn": cited }));
        };
        Ok(json!({
            "id": e.id,
            "type": e.kind.code(),
            "title": e.title,
            "layer": e.kind.layer(),
            "defined": true,
            "definedIn": { "file": e.location.file, "line": e.location.line },
            "linksOut": model.links_from(id).map(|l| json!({
                "to": l.to, "kind": l.kind.code(), "file": l.location.file, "line": l.location.line,
            })).collect::<Vec<_>>(),
            "linksIn": cited,
        }))
    }

    fn neighbourhood(&self, model: &Model, args: &Value) -> Result<Value, String> {
        let id = arg_str(args, "id")?;
        if !model.is_defined(id) && model.links_to(id).next().is_none() {
            return Err(format!("{} : {id}", self.cat.mcp().unknown_element));
        }
        let depth = args.get("depth").and_then(Value::as_u64).unwrap_or(1).clamp(1, 3);
        let mut seen: BTreeSet<String> = BTreeSet::from([id.to_string()]);
        let mut edges: BTreeSet<(String, String, &'static str)> = BTreeSet::new();
        let mut queue = VecDeque::from([(id.to_string(), 0u64)]);
        while let Some((node, d)) = queue.pop_front() {
            if d == depth {
                continue;
            }
            for l in model.links.iter().filter(|l| l.kind != LinkKind::Traces) {
                let Node::Element(from) = &l.from else { continue };
                let other = if *from == node {
                    &l.to
                } else if l.to == node {
                    from
                } else {
                    continue;
                };
                if *from == l.to {
                    continue;
                }
                edges.insert((from.clone(), l.to.clone(), l.kind.code()));
                if seen.insert(other.clone()) {
                    queue.push_back((other.clone(), d + 1));
                }
            }
        }
        let nodes: Vec<Value> = seen
            .iter()
            .map(|n| match model.element(n) {
                Some(e) => json!({ "id": n, "type": e.kind.code(), "title": e.title }),
                None => json!({ "id": n, "defined": false }),
            })
            .collect();
        let edges: Vec<Value> = edges
            .into_iter()
            .map(|(from, to, kind)| json!({ "from": from, "to": to, "kind": kind }))
            .collect();
        Ok(json!({ "id": id, "depth": depth, "nodes": nodes, "edges": edges }))
    }

    fn resources(&self) -> Value {
        let project = Project::load(&self.root);
        let mut files: Vec<String> = project.docs().iter().map(|f| f.rel.clone()).collect();
        if self.root.join("cyanoplan.json").is_file() {
            files.insert(0, "cyanoplan.json".to_string());
        }
        Value::Array(
            files
                .iter()
                .map(|rel| {
                    json!({
                        "uri": format!("{URI_PREFIX}{rel}"),
                        "name": rel,
                        "description": self.cat.mcp().resource,
                        "mimeType": mime(rel),
                    })
                })
                .collect(),
        )
    }

    fn read(&self, params: &Value) -> Result<Value, RpcError> {
        let uri = params.get("uri").and_then(Value::as_str).unwrap_or_default();
        let not_found = || {
            let mut e = RpcError::new(INVALID_PARAMS, "Resource not found");
            e.data = Some(json!({ "uri": uri }));
            e
        };
        let rel = uri.strip_prefix(URI_PREFIX).ok_or_else(not_found)?;
        // Only files listed by resources/list: no path from the client reaches the disk.
        let project = Project::load(&self.root);
        let text = if rel == "cyanoplan.json" {
            fs::read_to_string(self.root.join("cyanoplan.json")).map_err(|_| not_found())?
        } else {
            project
                .docs()
                .iter()
                .find(|f| f.rel == rel)
                .map(|f| f.text.clone())
                .ok_or_else(not_found)?
        };
        Ok(json!({ "contents": [{ "uri": uri, "mimeType": mime(rel), "text": text }] }))
    }
}

/// Checks the protocol version a request of the stateless protocol carries.
fn check_version(params: &Value) -> Result<(), RpcError> {
    let Some(version) = params.pointer("/_meta").and_then(|m| m.get(META_VERSION)) else {
        return Err(RpcError::new(
            INVALID_PARAMS,
            format!("Missing _meta \"{META_VERSION}\""),
        ));
    };
    if version.as_str() == Some(PROTOCOL) {
        return Ok(());
    }
    let mut e = RpcError::new(UNSUPPORTED_VERSION, "Unsupported protocol version");
    e.data = Some(json!({ "supported": [PROTOCOL], "requested": version }));
    Err(e)
}

fn server_info() -> Value {
    json!({ "name": "cyanoplan", "title": "Cyanoplan", "version": crate::VERSION })
}

fn error_response(id: Value, e: RpcError) -> Value {
    let mut error = json!({ "code": e.code, "message": e.message });
    if let Some(data) = e.data {
        error["data"] = data;
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": error })
}

fn tool_error(message: &str) -> Value {
    json!({ "content": [{ "type": "text", "text": message }], "isError": true })
}

fn arg_str<'a>(args: &'a Value, name: &str) -> Result<&'a str, String> {
    args.get(name)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("« {name} » est requis"))
}

fn type_names() -> Vec<String> {
    ElementType::ALL
        .iter()
        .map(|t| t.prefix().to_ascii_lowercase())
        .collect()
}

fn link_in(l: &crate::model::Link) -> Value {
    let from = match &l.from {
        Node::Element(e) => json!({ "element": e }),
        Node::File(f) => json!({ "file": f }),
    };
    json!({ "from": from, "kind": l.kind.code(), "file": l.location.file, "line": l.location.line })
}

/// Lowercase without accents, to compare titles.
fn fold(text: &str) -> String {
    text.nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

fn search(model: &Model, args: &Value) -> Value {
    let query = fold(args.get("query").and_then(Value::as_str).unwrap_or_default().trim());
    let kind = args
        .get("type")
        .and_then(Value::as_str)
        .and_then(crate::add::parse_type);
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(50).clamp(1, 500) as usize;
    let all: Vec<_> = model
        .elements()
        .into_iter()
        .filter(|e| kind.is_none_or(|k| e.kind == k))
        .filter(|e| fold(&e.id).contains(&query) || fold(&e.title).contains(&query))
        .collect();
    json!({
        "total": all.len(),
        "results": all.iter().take(limit).map(|e| json!({
            "id": e.id, "type": e.kind.code(), "title": e.title,
            "file": e.location.file, "line": e.location.line,
        })).collect::<Vec<_>>(),
    })
}

fn trace(project: &Project, cat: &dyn Catalog, args: &Value) -> Result<Value, String> {
    use crate::trace::{MATRIX_FILE, current_block, render_block, update};
    let (block, rows) = render_block(&extract(project), cat);
    let path = project.root().join(MATRIX_FILE);
    let old = fs::read_to_string(&path).ok();
    let up_to_date = old.as_deref().and_then(current_block).as_deref() == Some(block.as_str());
    let check_only = args.get("check_only").and_then(Value::as_bool).unwrap_or(false);
    if up_to_date || check_only {
        return Ok(json!({ "file": MATRIX_FILE, "upToDate": up_to_date, "written": false, "rows": rows }));
    }
    let new = update(old.as_deref(), &block, cat);
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&path, new))
        .map_err(|e| cat.write_failed(MATRIX_FILE, &e.to_string()))?;
    Ok(json!({ "file": MATRIX_FILE, "upToDate": true, "written": true, "rows": rows }))
}

fn add(project: &Project, cat: &dyn Catalog, args: &Value) -> Result<Value, String> {
    let kind = arg_str(args, "type")?;
    let title = arg_str(args, "title")?;
    let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    let plan = crate::add::plan(project, &extract(project), kind, title).map_err(|e| cat.add_error(&e))?;
    if !dry_run {
        for edit in &plan.edits {
            let path = edit
                .rel
                .split('/')
                .fold(project.root().to_path_buf(), |acc, p| acc.join(p));
            path.parent()
                .map_or(Ok(()), fs::create_dir_all)
                .and_then(|()| fs::write(&path, &edit.after))
                .map_err(|e| cat.write_failed(&edit.rel, &e.to_string()))?;
        }
    }
    Ok(json!({
        "id": plan.id,
        "written": !dry_run,
        "edits": plan.edits.iter().map(|e| json!({
            "file": e.rel,
            "created": e.before.is_none(),
            "addedLines": crate::add::added_lines(e),
        })).collect::<Vec<_>>(),
        "next": cat.add_next_steps(&plan.id),
    }))
}

fn mime(rel: &str) -> &'static str {
    match rel.rsplit('.').next().unwrap_or_default() {
        "md" => "text/markdown",
        "json" => "application/json",
        "yaml" | "yml" => "application/yaml",
        "dmn" | "bpmn" | "xml" => "application/xml",
        _ => "text/plain",
    }
}

/// Serves requests read from `input` until it ends.
pub fn serve(server: &mut Server, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = server.handle(&line) {
            writeln!(output, "{reply}")?;
            output.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::test_support::TestProject;
    use crate::i18n::{Lang, catalog};

    fn server(p: &TestProject) -> Server {
        Server::new(p.dir.path(), catalog(Lang::default()))
    }

    fn modern(method: &str, params: Value) -> String {
        let mut params = params;
        params["_meta"] = json!({ META_VERSION: PROTOCOL, "io.modelcontextprotocol/clientCapabilities": {} });
        json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": params }).to_string()
    }

    fn call(s: &mut Server, tool: &str, args: Value) -> (Value, bool) {
        let r = s
            .handle(&modern("tools/call", json!({ "name": tool, "arguments": args })))
            .unwrap();
        let res = &r["result"];
        let text = res["content"][0]["text"].as_str().unwrap().to_string();
        let error = res["isError"].as_bool().unwrap();
        (serde_json::from_str(&text).unwrap_or(Value::String(text)), error)
    }

    #[test]
    fn discover_and_versions() {
        let p = TestProject::from_profile("web", &[]);
        let mut s = server(&p);
        let r = s.handle(&modern("server/discover", json!({}))).unwrap();
        assert_eq!(r["id"], 7);
        assert_eq!(r["result"]["supportedVersions"], json!([PROTOCOL]));
        assert_eq!(r["result"]["resultType"], "complete");
        assert_eq!(r["result"]["_meta"][META_SERVER]["name"], "cyanoplan");

        let old = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list",
                          "params": { "_meta": { META_VERSION: "1900-01-01" } } });
        let r = s.handle(&old.to_string()).unwrap();
        assert_eq!(r["error"]["code"], UNSUPPORTED_VERSION);
        assert_eq!(r["error"]["data"]["requested"], "1900-01-01");

        let r = s.handle(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
        assert_eq!(s.handle("{oops").unwrap()["error"]["code"], PARSE_ERROR);
        let r = s.handle(&modern("nope/nope", json!({}))).unwrap();
        assert_eq!(r["error"]["code"], METHOD_NOT_FOUND);
    }

    #[test]
    fn legacy_clients_initialize_first() {
        let p = TestProject::from_profile("web", &[]);
        let mut s = server(&p);
        let init = r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"x","version":"1"}}}"#;
        let r = s.handle(init).unwrap();
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(r["result"]["serverInfo"]["name"], "cyanoplan");
        assert!(
            s.handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
                .is_none()
        );
        let r = s.handle(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).unwrap();
        assert_eq!(r["result"]["tools"].as_array().unwrap().len(), 7);
        assert!(r["result"].get("resultType").is_none());
        assert_eq!(
            s.handle(r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#).unwrap()["result"],
            json!({})
        );

        let mut s = server(&p);
        let r = s.handle(r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2099-01-01"}}"#);
        assert_eq!(r.unwrap()["result"]["protocolVersion"], LEGACY[0]);
    }

    #[test]
    fn tools_read_the_design() {
        let p = TestProject::from_profile("web", &[]);
        let mut s = server(&p);
        let tools = s.handle(&modern("tools/list", json!({}))).unwrap();
        let names: Vec<&str> = tools["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "check",
                "status",
                "get_element",
                "search",
                "neighbourhood",
                "trace",
                "add"
            ]
        );
        assert!(!names.contains(&"validate"), "validating stays a human decision");

        let (check, err) = call(&mut s, "check", json!({}));
        assert!(!err);
        assert_eq!(check["summary"]["errors"], 0, "{check}");

        let (rg, _) = call(&mut s, "get_element", json!({ "id": "RG-003" }));
        assert_eq!(rg["type"], "business-rule");
        assert_eq!(rg["definedIn"]["file"], "docs/02-regles-metier/regles.md");
        assert!(!rg["linksIn"].as_array().unwrap().is_empty());
        let (missing, err) = call(&mut s, "get_element", json!({ "id": "RG-999" }));
        assert!(err, "{missing}");

        let (found, _) = call(&mut s, "search", json!({ "query": "COMMANDE", "type": "uc" }));
        assert!(found["total"].as_u64().unwrap() >= 1, "{found}");
        assert!(
            found["results"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["type"] == "use-case")
        );

        let (n, _) = call(&mut s, "neighbourhood", json!({ "id": "RG-003", "depth": 2 }));
        assert!(n["nodes"].as_array().unwrap().len() > 2, "{n}");

        let (st, _) = call(&mut s, "status", json!({}));
        assert_eq!(st["profile"], "web");
    }

    #[test]
    fn tools_write_the_design() {
        let p = TestProject::from_profile("web", &[]);
        let mut s = server(&p);
        let (dry, _) = call(&mut s, "add", json!({ "type": "rg", "title": "Test", "dry_run": true }));
        assert_eq!(dry["written"], false);
        let (added, err) = call(&mut s, "add", json!({ "type": "rg", "title": "Une règle de test" }));
        assert!(!err, "{added}");
        assert_eq!(added["id"], dry["id"]);
        let regles = fs::read_to_string(p.dir.path().join("docs/02-regles-metier/regles.md")).unwrap();
        assert!(regles.contains("Une règle de test"));

        let (t, _) = call(&mut s, "trace", json!({ "check_only": true }));
        assert_eq!(t["written"], false);
        let (t, _) = call(&mut s, "trace", json!({}));
        assert_eq!(t["upToDate"], true);
        let (bad, err) = call(&mut s, "add", json!({ "type": "xyz", "title": "x" }));
        assert!(err, "{bad}");
    }

    #[test]
    fn resources_are_the_design_files_only() {
        let p = TestProject::from_profile("web", &[]);
        let mut s = server(&p);
        let list = s.handle(&modern("resources/list", json!({}))).unwrap();
        let uris: Vec<&str> = list["result"]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["uri"].as_str().unwrap())
            .collect();
        assert!(uris.contains(&"cyanoplan:///docs/02-regles-metier/regles.md"));
        let r = s
            .handle(&modern(
                "resources/read",
                json!({ "uri": "cyanoplan:///docs/02-regles-metier/regles.md" }),
            ))
            .unwrap();
        assert!(r["result"]["contents"][0]["text"].as_str().unwrap().contains("RG-001"));
        assert_eq!(r["result"]["contents"][0]["mimeType"], "text/markdown");
        for uri in [
            "cyanoplan:///../Cargo.toml",
            "cyanoplan:///docs/../cyanoplan.json.bak",
            "file:///etc/passwd",
        ] {
            let r = s.handle(&modern("resources/read", json!({ "uri": uri }))).unwrap();
            assert_eq!(r["error"]["code"], INVALID_PARAMS, "{uri}");
        }
    }

    #[test]
    fn serve_writes_one_line_per_answer() {
        let p = TestProject::from_profile("web", &[]);
        let mut s = server(&p);
        let input = format!(
            "{}\n\n{}\n",
            modern("server/discover", json!({})),
            r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{}}"#
        );
        let mut out = Vec::new();
        serve(&mut s, input.as_bytes(), &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.lines().count(), 1, "{text}");
    }
}
