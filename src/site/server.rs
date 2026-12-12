//! A small HTTP server for `cyanoplan serve`, on the standard library only.
//!
//! It listens on 127.0.0.1 only, serves the site kept in memory (no file of
//! the disk is ever read from a URL, so no path can escape the site), and
//! exposes `/__cyanoplan/version`, which changes when the design changes.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use super::Site;

pub const VERSION_PATH: &str = "/__cyanoplan/version";

/// The site being served and its version.
#[derive(Debug, Default)]
pub struct Shared {
    pub site: RwLock<Site>,
    pub version: AtomicU64,
}

impl Shared {
    pub fn replace(&self, site: Site) {
        if let Ok(mut s) = self.site.write() {
            *s = site;
        }
        self.version.fetch_add(1, Ordering::SeqCst);
    }
}

/// An HTTP answer.
#[derive(Debug, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub body: Vec<u8>,
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, e)| e) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

pub(crate) fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Some(b) = std::str::from_utf8(&bytes[i + 1..i + 3])
                .ok()
                .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The answer to a request line (`GET /docs/x.html HTTP/1.1`).
pub fn respond(site: &Site, version: u64, request_line: &str) -> Response {
    let mut parts = request_line.split_whitespace();
    let (method, target) = (parts.next().unwrap_or_default(), parts.next().unwrap_or("/"));
    if method != "GET" && method != "HEAD" {
        return Response {
            status: 405,
            content_type: "text/plain; charset=utf-8",
            body: b"405".to_vec(),
        };
    }
    let path = percent_decode(target.split(['?', '#']).next().unwrap_or("/"));
    if path == VERSION_PATH {
        return Response {
            status: 200,
            content_type: "text/plain; charset=utf-8",
            body: version.to_string().into_bytes(),
        };
    }
    let mut key = path.trim_start_matches('/').to_string();
    if key.is_empty() || key.ends_with('/') {
        key.push_str("index.html");
    }
    match site.files.get(&key) {
        Some(body) => Response { status: 200, content_type: content_type(&key), body: body.clone() },
        None => Response {
            status: 404,
            content_type: "text/html; charset=utf-8",
            body: b"<!DOCTYPE html><meta charset=utf-8><p>404 \xe2\x80\x94 page introuvable. <a href=\"/\">Accueil</a></p>".to_vec(),
        },
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Bad Request",
    }
}

fn handle(mut stream: TcpStream, shared: &Shared) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::new();
    let mut chunk = [0u8; 2048];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 16 * 1024 {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    let text = String::from_utf8_lossy(&buf);
    let line = text.lines().next().unwrap_or_default().to_string();
    let response = match shared.site.read() {
        Ok(site) => respond(&site, shared.version.load(Ordering::SeqCst), &line),
        Err(_) => Response {
            status: 500,
            content_type: "text/plain",
            body: Vec::new(),
        },
    };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        response.status,
        reason(response.status),
        response.content_type,
        response.body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    if !line.starts_with("HEAD ") {
        let _ = stream.write_all(&response.body);
    }
}

/// Accepts connections forever, one thread each.
pub fn run(listener: TcpListener, shared: Arc<Shared>) {
    for stream in listener.incoming().flatten() {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || handle(stream, &shared));
    }
}

/// Fingerprint of the design files: changes when one is added, removed or
/// modified.
pub fn fingerprint(root: &Path) -> u64 {
    let mut h = DefaultHasher::new();
    let mut entries: Vec<(String, u64, u128)> = Vec::new();
    let mut stack = vec![root.join("docs")];
    while let Some(dir) = stack.pop() {
        let Ok(read) = std::fs::read_dir(&dir) else { continue };
        for e in read.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(m) = e.metadata() {
                let mtime = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos());
                entries.push((p.to_string_lossy().into_owned(), m.len(), mtime));
            }
        }
    }
    if let Ok(m) = std::fs::metadata(root.join("cyanoplan.json")) {
        let mtime = m
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos());
        entries.push(("cyanoplan.json".into(), m.len(), mtime));
    }
    entries.sort();
    entries.hash(&mut h);
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site() -> Site {
        let mut s = Site::default();
        s.files.insert("index.html".into(), b"home".to_vec());
        s.files.insert("docs/a b.html".into(), b"doc".to_vec());
        s.files.insert("assets/style.css".into(), b"css".to_vec());
        s
    }

    #[test]
    fn routes() {
        let s = site();
        assert_eq!(respond(&s, 3, "GET / HTTP/1.1").body, b"home");
        assert_eq!(respond(&s, 3, "GET /docs/a%20b.html?x=1 HTTP/1.1").body, b"doc");
        assert_eq!(
            respond(&s, 3, "GET /assets/style.css HTTP/1.1").content_type,
            "text/css; charset=utf-8"
        );
        assert_eq!(respond(&s, 3, "GET /__cyanoplan/version HTTP/1.1").body, b"3");
        assert_eq!(respond(&s, 3, "GET /../../etc/passwd HTTP/1.1").status, 404);
        assert_eq!(respond(&s, 3, "POST / HTTP/1.1").status, 405);
        assert_eq!(percent_decode("%C3%A9%2"), "é%2");
        assert_eq!(percent_decode("%é"), "%é");
    }
}
