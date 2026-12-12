//! End-to-end tests: run the `cyanoplan` binary and compare its output with
//! the outputs recorded in `tests/golden/` (first recorded from the
//! JavaScript v0.1.0 CLI, then updated on purpose at each version).
//!
//! `UPDATE_GOLDEN=1 cargo test --test cli` rewrites the golden files from the
//! current output; review the diff before committing it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_cyanoplan");

/// Runs the binary; returns (stdout, exit code). Output is not a terminal,
/// so it has no colours.
fn run(args: &[&str]) -> (String, i32) {
    let out = Command::new(BIN)
        .args(args)
        .env_remove("CLICOLOR_FORCE")
        .output()
        .expect("binary runs");
    assert!(
        out.stderr.is_empty(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    (String::from_utf8(out.stdout).unwrap(), out.status.code().unwrap())
}

/// Expected output: golden file with its placeholders filled in.
fn golden(name: &str, target: Option<&Path>) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.txt"));
    let mut text = fs::read_to_string(path)
        .unwrap()
        .replace("\r\n", "\n")
        .replace("{VERSION}", env!("CARGO_PKG_VERSION"));
    if let Some(t) = target {
        text = text.replace("{TARGET}", &t.display().to_string());
    }
    text
}

fn assert_golden(name: &str, args: &[&str], target: Option<&Path>, code: i32) {
    let (out, status) = run(args);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        let mut text = out.replace(env!("CARGO_PKG_VERSION"), "{VERSION}");
        if let Some(t) = target {
            text = text.replace(&t.display().to_string(), "{TARGET}");
        }
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/golden")
            .join(format!("{name}.txt"));
        fs::write(path, text).unwrap();
    }
    assert_eq!(out, golden(name, target), "output of {args:?}");
    assert_eq!(status, code, "exit code of {args:?}");
}

/// A temporary folder whose path is already in its final, absolute form.
fn temp() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    (dir, path)
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

fn edit(root: &Path, rel: &str, f: impl FnOnce(String) -> String) {
    let p = root.join(rel);
    let text = fs::read_to_string(&p).unwrap();
    fs::write(p, f(text)).unwrap();
}

#[test]
fn init_then_check() {
    let (_d, root) = temp();
    let p1 = root.join("p1");
    assert_golden("init_fresh", &["init", s(&p1), "--name", "Épicerie Démo"], Some(&p1), 0);
    assert_golden("check_fresh", &["check", s(&p1)], None, 0);
    assert_golden("init_again", &["init", s(&p1)], Some(&p1), 0);

    let vision = fs::read_to_string(p1.join("docs/00-vision/vision.md")).unwrap();
    assert!(vision.starts_with("# Vision produit — Épicerie Démo\n"));
    let dbml = fs::read_to_string(p1.join("docs/05-donnees/schema.dbml")).unwrap();
    assert!(dbml.contains("Project epicerie_demo {"));
}

#[test]
fn check_without_design() {
    let (_d, root) = temp();
    assert_golden("check_empty", &["check", s(&root.join("missing"))], None, 1);
    assert_golden("check_nodocs", &["check", s(&root)], None, 1);
}

/// The broken project used to record the v0.1.0 output, kept since.
fn broken_project(root: &Path) {
    run(&["init", s(root), "--name", "X"]);
    edit(root, "docs/02-regles-metier/features/commande.feature", |t| {
        t + "\n@RG-099\nScénario: x\n"
    });
    edit(root, "docs/02-regles-metier/regles.md", |t| {
        t + "| RG-008 | Contrainte | Nouvelle | x | y | draft |\n"
    });
    fs::write(root.join("docs/00-vision/extra.md"), "hello {{OOPS}} and {{MORE}}\n").unwrap();
    edit(root, "docs/03-uml/cas-utilisation.md", |t| {
        t.replacen("## UC-002 — Traiter une commande", "## UC-02 x", 1)
    });
    edit(root, "docs/06-api/asyncapi.yaml", |t| {
        t.replacen("EVT-003 Commande prête", "Commande prête", 1)
    });
    edit(root, "docs/99-tracabilite/matrice.md", |t| {
        t.replacen("UC-004", "UC-04", 1)
    });
    fs::write(
        root.join("cyanoplan.json"),
        r#"{ "layers": {"00-vision": "validated", "01-domaine": 3 } }"#,
    )
    .unwrap();
    fs::remove_file(root.join("docs/05-donnees/schema.dbml")).unwrap();
}

#[test]
fn check_broken_project() {
    let (_d, root) = temp();
    let p2 = root.join("p2");
    broken_project(&p2);
    assert_golden("check_broken", &["check", s(&p2)], None, 1);
}

#[test]
fn check_invalid_config_except_parser_message() {
    let (_d, root) = temp();
    let p3 = root.join("p3");
    broken_project(&p3);
    fs::write(p3.join("cyanoplan.json"), "{bad\n").unwrap();
    let (out, code) = run(&["check", s(&p3)]);
    assert_eq!(code, 1);
    // The JSON parser's own wording differs between Node and Rust.
    let expected = golden("check_badjson", None);
    let mut actual_lines = out.lines();
    for line in expected.lines() {
        let actual = actual_lines.next().unwrap_or_default();
        match line.split_once("{JSON_ERROR}") {
            Some((prefix, _)) => assert!(actual.starts_with(prefix) && actual.len() > prefix.len(), "{actual}"),
            None => assert_eq!(actual, line),
        }
    }
    assert!(actual_lines.next().is_none());
}

#[test]
fn help_version_and_unknown_command() {
    assert_golden("noargs", &[], None, 0);
    for args in [&["help"][..], &["--help"], &["-h"]] {
        assert_golden("help", args, None, 0);
    }
    for args in [&["version"][..], &["--version"], &["-v"]] {
        assert_golden("version", args, None, 0);
    }
    assert_golden("unknown", &["foo"], None, 1);
}

#[test]
fn invalid_arguments_are_reported_in_french() {
    let (out, code) = run(&["check", "--nope"]);
    assert_eq!(code, 1);
    assert!(out.contains("Argument inattendu : --nope"), "{out}");
    assert!(out.contains("Usage :"));
}

fn fresh(root: &Path) -> PathBuf {
    let p = root.join("p");
    run(&["init", s(&p), "--name", "X"]);
    p
}

#[test]
fn trace_rewrites_only_the_marked_block() {
    let (_d, root) = temp();
    let p = fresh(&root);
    let (out, code) = run(&["trace", s(&p), "--check"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("à jour"), "{out}");

    let matrix = p.join("docs/99-tracabilite/matrice.md");
    let original = fs::read_to_string(&matrix).unwrap();
    edit(&p, "docs/99-tracabilite/matrice.md", |t| {
        t.replacen("| EXI-001", "| EXI-009", 1) + "\nNote ajoutée à la main.\n"
    });
    let (out, code) = run(&["trace", s(&p), "--check"]);
    assert_eq!(code, 1, "{out}");
    let (_, code) = run(&["check", s(&p)]);
    assert_eq!(code, 0, "an outdated matrix is a warning");

    let (out, code) = run(&["trace", s(&p)]);
    assert_eq!(code, 0, "{out}");
    let text = fs::read_to_string(&matrix).unwrap();
    assert_eq!(text, original + "\nNote ajoutée à la main.\n");
    assert_eq!(run(&["trace", s(&p), "--check"]).1, 0);
}

#[test]
fn graph_exports_mermaid_and_json() {
    let (_d, root) = temp();
    let p = fresh(&root);
    let (out, code) = run(&["graph", s(&p)]);
    assert_eq!(code, 0);
    assert!(out.starts_with("flowchart LR\n"), "{out}");
    assert!(out.contains("UC_001"), "{out}");

    let (out, code) = run(&["graph", s(&p), "--format", "json"]);
    assert_eq!(code, 0);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let elements = v["elements"].as_array().unwrap();
    assert!(elements.iter().any(|e| e["id"] == "RG-007"));
    assert!(!v["links"].as_array().unwrap().is_empty());

    let file = root.join("graphe.mmd");
    let (out, code) = run(&["graph", s(&p), "--output", s(&file)]);
    assert_eq!(code, 0);
    assert!(out.contains("graphe.mmd"), "{out}");
    assert!(fs::read_to_string(file).unwrap().starts_with("flowchart LR"));
}

#[test]
fn check_reports_in_json_and_sarif() {
    let (_d, root) = temp();
    let p = root.join("p2");
    broken_project(&p);

    let (out, code) = run(&["check", s(&p), "--format", "json"]);
    assert_eq!(code, 1);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let findings = v["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|f| f["check"] == "unknown-reference" && f["severity"] == "error")
    );
    assert!(findings.iter().any(|f| f["file"] == "docs/02-regles-metier/regles.md"));

    let (out, code) = run(&["check", s(&p), "--format", "sarif"]);
    assert_eq!(code, 1);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["version"], "2.1.0");
    let run0 = &v["runs"][0];
    assert_eq!(run0["tool"]["driver"]["name"], "cyanoplan");
    let results = run0["results"].as_array().unwrap();
    assert_eq!(results.len(), findings.len());
    assert!(
        results
            .iter()
            .all(|r| r["locations"][0]["physicalLocation"]["artifactLocation"]["uri"].is_string())
    );
}

#[test]
fn severities_come_from_the_configuration() {
    let (_d, root) = temp();
    let p = root.join("p2");
    broken_project(&p);
    fs::write(
        p.join("cyanoplan.json"),
        r#"{ "checks": { "unknown-reference": "off", "required-files": "warning", "template-vars": "off", "duplicate-id": "error" } }"#,
    )
    .unwrap();
    let (out, code) = run(&["check", s(&p)]);
    assert!(!out.contains("n'est défini nulle part"), "{out}");
    assert!(!out.contains("RG-099"), "{out}");
    assert!(out.contains("⚠ Fichier manquant"), "{out}");
    assert_eq!(code, 0, "no error left: {out}");

    fs::write(
        p.join("cyanoplan.json"),
        r#"{ "checks": { "nope": "error", "duplicate-id": "fatal" } }"#,
    )
    .unwrap();
    let (out, code) = run(&["check", s(&p)]);
    assert_eq!(code, 1);
    assert!(out.contains("nope"), "{out}");
    assert!(out.contains("fatal"), "{out}");
}

#[test]
fn every_profile_creates_a_clean_design() {
    let (_d, root) = temp();
    for profile in ["web", "mobile", "api", "saas", "entreprise"] {
        let p = root.join(profile);
        let (out, code) = run(&["init", s(&p), "--name", "X", "--profile", profile]);
        assert_eq!(code, 0, "{out}");
        let config = fs::read_to_string(p.join("cyanoplan.json")).unwrap();
        assert!(config.contains(&format!("\"profile\": \"{profile}\"")), "{config}");
        let (out, code) = run(&["check", s(&p)]);
        assert_eq!(code, 0, "{profile}: {out}");
        assert!(out.contains("Conception cohérente et traçable"), "{profile}: {out}");
        assert!(!out.contains('⚠'), "{profile}: {out}");
        assert_eq!(run(&["trace", s(&p), "--check"]).1, 0, "{profile}");
    }
    assert!(!root.join("api/docs/07-ux-ui").exists());
    assert!(
        root.join("mobile/docs/04-architecture/adr/0005-plateforme-mobile.md")
            .exists()
    );
    let (out, code) = run(&["init", s(&root.join("z")), "--profile", "jeu"]);
    assert_eq!(code, 1, "{out}");
}

#[test]
fn add_writes_the_next_identifier_in_its_source_of_truth() {
    let (_d, root) = temp();
    let p = fresh(&root);
    let rules = p.join("docs/02-regles-metier/regles.md");
    let before = fs::read_to_string(&rules).unwrap();

    let (out, code) = run(&["add", "rg", "Trois commandes au plus", s(&p), "--dry-run"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("RG-008") && out.contains("--dry-run"), "{out}");
    assert_eq!(fs::read_to_string(&rules).unwrap(), before);

    let (out, code) = run(&["add", "rg", "Trois commandes au plus", s(&p)]);
    assert_eq!(code, 0, "{out}");
    assert!(
        fs::read_to_string(&rules)
            .unwrap()
            .contains("| RG-008 | — | Trois commandes au plus | — | — | draft |")
    );
    let (out, _) = run(&["check", s(&p)]);
    assert!(out.contains("8 règles"), "{out}");
    assert!(out.contains("RG-008 n'a pas de spécification exécutable"), "{out}");

    let (out, code) = run(&["add", "adr", "Cache", s(&p)]);
    assert_eq!(code, 0, "{out}");
    assert!(p.join("docs/04-architecture/adr/0005-cache.md").exists());

    let (out, code) = run(&["add", "xyz", "a", s(&p)]);
    assert_eq!(code, 1);
    assert!(out.contains("Type inconnu"), "{out}");
}

#[test]
fn status_and_validate_follow_the_design_order() {
    let (_d, root) = temp();
    let p = fresh(&root);
    let (out, code) = run(&["status", s(&p)]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Prochaine couche à valider : 00-vision"), "{out}");
    assert!(out.contains("2/5"), "{out}");

    let (out, code) = run(&["validate", "02", s(&p)]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("couches précédentes"), "{out}");

    let config = p.join("cyanoplan.json");
    let before = fs::read_to_string(&config).unwrap();
    let (out, code) = run(&["validate", "vision", s(&p)]);
    assert_eq!(code, 0, "{out}");
    let after = fs::read_to_string(&config).unwrap();
    assert_eq!(
        after,
        before.replace("\"00-vision\": \"draft\"", "\"00-vision\": \"validated\"")
    );

    let (out, code) = run(&["status", s(&p), "--format", "json"]);
    assert_eq!(code, 0);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["layers"][0]["status"], "validated");
    assert_eq!(v["nextToValidate"], "01-domaine");
    assert_eq!(v["coverage"]["rulesSpecified"]["total"], 7);

    // A warning in the layer blocks the validation, unless --force.
    edit(&p, "docs/02-regles-metier/regles.md", |t| {
        t.replace("| RG-007 |", "| RG-007 | x |\n| RG-008 |")
    });
    run(&["validate", "01", s(&p)]);
    let (out, code) = run(&["validate", "02", s(&p)]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("--force"), "{out}");
    let (out, code) = run(&["validate", "02", s(&p), "--force"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("accepté"), "{out}");
}

/// Every relative link (`href`, `src`) of every page of an exported site
/// leads to a file of the site, and every `#anchor` to an `id` of that page.
fn assert_no_broken_link(site: &Path) {
    let attr = regex::Regex::new(r#"(?:href|src)="([^"]*)""#).unwrap();
    let mut pages = Vec::new();
    let mut stack = vec![site.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "html") {
                pages.push(p);
            }
        }
    }
    assert!(pages.len() > 20, "only {} pages", pages.len());
    let mut broken = Vec::new();
    for page in &pages {
        let text = fs::read_to_string(page).unwrap();
        for c in attr.captures_iter(&text) {
            let link = c[1].replace("&amp;", "&");
            if link.is_empty() || link.contains("://") || link.starts_with("data:") || link.starts_with("mailto:") {
                continue;
            }
            let (path, anchor) = match link.split_once('#') {
                Some((p, a)) => (p, Some(a)),
                None => (link.as_str(), None),
            };
            let target = if path.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(path)
            };
            if !target.is_file() {
                broken.push(format!("{} → {link}", page.display()));
                continue;
            }
            if let Some(a) = anchor.filter(|a| !a.is_empty()) {
                let t = fs::read_to_string(&target).unwrap_or_default();
                if !t.contains(&format!("id=\"{a}\"")) {
                    broken.push(format!("{} → {link} (ancre)", page.display()));
                }
            }
        }
    }
    assert!(broken.is_empty(), "liens cassés :\n{}", broken.join("\n"));
}

#[test]
fn export_writes_a_site_without_broken_links() {
    for profile in ["web", "api"] {
        let (_d, root) = temp();
        let (_, code) = run(&["init", s(&root), "--name", "Épicerie", "--profile", profile]);
        assert_eq!(code, 0);
        let (out, code) = run(&["export", s(&root)]);
        assert_eq!(code, 0, "{out}");
        assert!(out.contains("Site généré"), "{out}");
        let site = root.join("site");
        for page in [
            "index.html",
            "elements.html",
            "graphe.html",
            "verifications.html",
            "elements/RG-001.html",
        ] {
            assert!(site.join(page).is_file(), "{profile}: {page}");
        }
        assert_no_broken_link(&site);
        // Offline: no page loads anything from the network.
        let index = fs::read_to_string(site.join("index.html")).unwrap();
        assert!(!index.contains("src=\"http"), "{index}");
    }
}

#[test]
fn export_without_design_fails() {
    let (_d, root) = temp();
    let (out, code) = run(&["export", s(&root)]);
    assert_eq!(code, 1, "{out}");
    assert!(!root.join("site").exists());
}

#[test]
fn export_pdf_reports_a_browser_failure_and_keeps_the_printable_page() {
    let (_d, root) = temp();
    run(&["init", s(&root), "--name", "Épicerie", "--yes"]);
    let missing = root.join("pas-de-navigateur");
    let out = Command::new(BIN)
        .args(["export", s(&root), "--pdf"])
        .env("CYANOPLAN_BROWSER", &missing)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("Version imprimable"), "{text}");
    let html = fs::read_to_string(root.join("site/conception.html")).unwrap();
    assert!(html.contains("RG-001") && html.contains("Épicerie"));
    assert!(!root.join("site/conception.pdf").exists());
}

#[cfg(unix)]
#[test]
fn export_pdf_uses_the_given_browser() {
    use std::os::unix::fs::PermissionsExt;
    let (_d, root) = temp();
    run(&["init", s(&root), "--name", "Épicerie", "--yes"]);
    // A stand-in browser: writes the file named by --print-to-pdf=.
    let fake = root.join("faux-chrome");
    fs::write(
        &fake,
        "#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in --print-to-pdf=*) printf '%%PDF-1.4' > \"${a#--print-to-pdf=}\";; esac; done\n",
    )
    .unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    let pdf = root.join("conception-finale.pdf");
    let out = Command::new(BIN)
        .args(["export", s(&root), &format!("--pdf={}", pdf.display())])
        .env("CYANOPLAN_BROWSER", &fake)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.contains("PDF généré"), "{text}");
    assert_eq!(fs::read(&pdf).unwrap(), b"%PDF-1.4");
}

/// GET on the preview server; returns (status line, body).
fn http_get(addr: &str, path: &str) -> (String, String) {
    use std::io::{Read, Write};
    let mut s = std::net::TcpStream::connect(addr).unwrap();
    write!(s, "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n").unwrap();
    let mut raw = Vec::new();
    s.read_to_end(&mut raw).unwrap();
    let raw = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
    (head.lines().next().unwrap_or_default().to_string(), body.to_string())
}

#[test]
fn serve_previews_and_rebuilds_on_change() {
    use std::io::{BufRead, BufReader};
    use std::time::{Duration, Instant};
    let (_d, root) = temp();
    run(&["init", s(&root), "--name", "Épicerie", "--yes"]);
    let mut child = Command::new(BIN)
        .args(["serve", s(&root), "--port", "0"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    struct Kill(std::process::Child);
    impl Drop for Kill {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut first = String::new();
    while !first.contains("http://") {
        first.clear();
        assert!(reader.read_line(&mut first).unwrap() > 0, "serve stopped");
    }
    let child = Kill(child);
    let addr = first
        .split("http://")
        .nth(1)
        .and_then(|r| r.split('/').next())
        .unwrap_or_else(|| panic!("no address in {first:?}"))
        .to_string();
    assert!(addr.starts_with("127.0.0.1:"), "{addr}");

    let (status, body) = http_get(&addr, "/");
    assert!(status.contains("200"), "{status}");
    assert!(body.contains("Épicerie") && body.contains("live.js"), "{body}");
    let (status, _) = http_get(&addr, "/elements/RG-001.html");
    assert!(status.contains("200"), "{status}");
    let (status, _) = http_get(&addr, "/../Cargo.toml");
    assert!(status.contains("404"), "{status}");

    let log = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    {
        let log = std::sync::Arc::clone(&log);
        std::thread::spawn(move || {
            for line in reader.lines().map_while(Result::ok) {
                log.lock().unwrap().push_str(&line);
                log.lock().unwrap().push('\n');
            }
        });
    }
    let (_, v1) = http_get(&addr, "/__cyanoplan/version");
    edit(&root, "docs/02-regles-metier/regles.md", |t| {
        t.replace("SUBMITTED", "SOUMISE")
    });
    let start = Instant::now();
    loop {
        let (_, v2) = http_get(&addr, "/__cyanoplan/version");
        if v2 != v1 {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "no rebuild: v1={v1} v2={v2}\n{}",
            log.lock().unwrap()
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    let (_, page) = http_get(&addr, "/docs/02-regles-metier/regles.html");
    assert!(page.contains("SOUMISE"), "rebuilt page");
    drop(child);
}

fn git(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn guard_blocks_changes_to_validated_layers() {
    let (_d, root) = temp();
    run(&["init", s(&root), "--name", "Épicerie", "--yes"]);
    let (out, code) = run(&["guard", s(&root)]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Garde passée"), "{out}");

    git(&root, &["init", "-q"]);
    // No commit yet: everything is new, and nothing is validated.
    let (out, code) = run(&["guard", s(&root), "--since", "HEAD"]);
    assert_eq!(code, 0, "{out}");
    for layer in ["00", "01", "02"] {
        let (out, code) = run(&["validate", layer, s(&root)]);
        assert_eq!(code, 0, "{out}");
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "conception"]);
    let (out, code) = run(&["guard", s(&root), "--since", "HEAD"]);
    assert_eq!(code, 0, "{out}");

    edit(&root, "docs/02-regles-metier/regles.md", |t| {
        t.replace("SUBMITTED", "SOUMISE")
    });
    let (out, code) = run(&["guard", s(&root), "--since", "HEAD"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("docs/02-regles-metier/regles.md a changé alors que la couche 02-regles-metier est validée"),
        "{out}"
    );
    let (out, code) = run(&["guard", s(&root), "--since", "pas-une-branche"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("git"), "{out}");

    // Back to review: the change is allowed again.
    let (_, code) = run(&["validate", "02", s(&root), "--to", "review"]);
    assert_eq!(code, 0);
    let (out, code) = run(&["guard", s(&root), "--since", "HEAD"]);
    assert_eq!(code, 0, "{out}");
}

#[cfg(unix)]
#[test]
fn guard_installs_a_pre_commit_hook() {
    let (_d, root) = temp();
    git(&root, &["init", "-q"]);
    let project = root.join("conception");
    run(&["init", s(&project), "--name", "Épicerie", "--yes"]);
    let (out, code) = run(&["guard", s(&project), "--install-hook"]);
    assert_eq!(code, 0, "{out}");
    let hook = root.join(".git/hooks/pre-commit");
    let script = fs::read_to_string(&hook).unwrap();
    assert!(script.contains("/conception/\""), "{script}");
    // Installing again replaces our own hook; another hook is kept.
    assert_eq!(run(&["guard", s(&project), "--install-hook"]).1, 0);
    fs::write(&hook, "#!/bin/sh\nexit 0\n").unwrap();
    let (out, code) = run(&["guard", s(&project), "--install-hook"]);
    assert_eq!(code, 1, "{out}");
    assert_eq!(fs::read_to_string(&hook).unwrap(), "#!/bin/sh\nexit 0\n");
    assert_eq!(run(&["guard", s(&project), "--install-hook", "--force"]).1, 0);

    // The hook runs the guard: a broken design cannot be committed.
    let bin_dir = Path::new(BIN).parent().unwrap();
    let path = format!("{}:{}", bin_dir.display(), std::env::var("PATH").unwrap_or_default());
    fs::remove_file(project.join("docs/02-regles-metier/regles.md")).unwrap();
    git(&root, &["add", "-A"]);
    let out = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(["commit", "-q", "-m", "x"])
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(!out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(all.contains("Garde refusée"), "{all}");
}

#[test]
fn mcp_answers_on_stdout_only() {
    use std::io::Write;
    let (_d, root) = temp();
    run(&["init", s(&root), "--name", "Épicerie", "--yes"]);
    let mut child = Command::new(BIN)
        .args(["mcp", s(&root)])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let meta = r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}"#;
    let input = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"server/discover\",\"params\":{{{meta}}}}}\n\
         {{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"get_element\",\"arguments\":{{\"id\":\"RG-001\"}},{meta}}}}}\n"
    );
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert!(out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<serde_json::Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert_eq!(lines[0]["result"]["supportedVersions"][0], "2026-07-28");
    assert!(
        lines[1]["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("docs/02-regles-metier/regles.md")
    );
}

#[test]
fn every_command_explains_itself() {
    for command in [
        "init", "check", "trace", "graph", "export", "serve", "add", "status", "validate", "guard", "mcp",
    ] {
        let (out, code) = run(&[command, "--help"]);
        assert_eq!(code, 0, "{command}: {out}");
        assert!(out.contains(&format!("  cyanoplan {command} ")), "{command}: {out}");
        assert!(out.contains("Codes de sortie") || command == "mcp", "{command}");
        let (again, _) = run(&["help", command]);
        assert_eq!(again, out, "{command}");
    }
    let (out, code) = run(&["help", "inconnue"]);
    assert_eq!(code, 1);
    assert!(out.contains("Commande inconnue : inconnue"), "{out}");
}

#[test]
fn the_complete_example_stays_complete() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/epicerie");
    let (out, code) = run(&["check", s(&example)]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Conception cohérente et traçable"), "{out}");
    let (out, code) = run(&["guard", s(&example)]);
    assert_eq!(code, 0, "{out}");
    let (json, _) = run(&["status", s(&example), "--format", "json"]);
    let status: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(
        status["layers"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l["status"] == "validated"),
        "{json}"
    );
    for (name, pair) in status["coverage"].as_object().unwrap() {
        assert_eq!(pair["covered"], pair["total"], "{name}");
    }
    let (out, code) = run(&["validate", "02", s(&example)]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("déjà au statut validated"), "{out}");
}

/// Compares a generated documentation page with the one in `website/`, or
/// rewrites it with `UPDATE_GOLDEN=1`.
fn assert_doc_page(rel: &str, expected: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("website").join(rel);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        fs::write(&path, expected).unwrap();
        return;
    }
    let actual = fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    assert!(
        actual == expected,
        "website/{rel} ne correspond plus à l'aide intégrée : UPDATE_GOLDEN=1 cargo test --test cli"
    );
}

const DOC_NOTICE: &str = "<!-- Page générée à partir de l'aide intégrée (UPDATE_GOLDEN=1 cargo test --test cli). Ne pas modifier à la main. -->\n\n";

#[test]
fn the_command_reference_matches_the_built_in_help() {
    let commands = [
        "init", "check", "trace", "graph", "export", "serve", "add", "status", "validate", "guard", "mcp", "lsp",
    ];
    let (overview, _) = run(&["help"]);
    for line in overview.lines().filter(|l| l.trim_start().starts_with("cyanoplan ")) {
        let name = line.split_whitespace().nth(1).unwrap();
        assert!(
            name == "help" || commands.contains(&name),
            "commande non documentée : {name}"
        );
    }
    let mut page = format!(
        "{DOC_NOTICE}# Commandes\n\nChaque commande s'écrit `cyanoplan` ou, en plus court, `cyano`. Cette page reprend l'aide intégrée : `cyano <commande> --help` affiche le même texte dans le terminal.\n"
    );
    for name in commands {
        let (help, code) = run(&["help", name]);
        assert_eq!(code, 0);
        let body: Vec<&str> = help
            .lines()
            .skip_while(|l| !l.trim_start().starts_with("cyanoplan "))
            .collect();
        let body = body
            .iter()
            .map(|l| l.strip_prefix("  ").unwrap_or(l))
            .collect::<Vec<_>>()
            .join("\n");
        page.push_str(&format!("\n## {name}\n\n```text\n{}\n```\n", body.trim_end()));
    }
    assert_doc_page("reference/commandes.md", &page);
}

#[test]
fn the_check_reference_matches_the_checks() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/epicerie");
    let (sarif, _) = run(&["check", s(&example), "--format", "sarif"]);
    let sarif: serde_json::Value = serde_json::from_str(&sarif).unwrap();
    let mut page = format!(
        "{DOC_NOTICE}# Vérifications\n\n`cyano check` lit tous les fichiers de `docs/`, construit le graphe de traçabilité puis applique ces vérifications. Le niveau de chacune se règle dans `cyanoplan.json` : voir [Configuration](./configuration).\n\n::: v-pre\n| Vérification | Niveau par défaut | Ce qui est vérifié |\n|---|---|---|\n"
    );
    for rule in sarif["runs"][0]["tool"]["driver"]["rules"].as_array().unwrap() {
        let level = match rule["defaultConfiguration"]["level"].as_str().unwrap() {
            "error" => "erreur",
            "warning" => "avertissement",
            _ => "info",
        };
        page.push_str(&format!(
            "| `{}` | {level} | {} |\n",
            rule["id"].as_str().unwrap(),
            rule["shortDescription"]["text"].as_str().unwrap()
        ));
    }
    page.push_str(":::\n\n`check` sort avec le code 1 dès qu'il reste une erreur ; les avertissements et les informations ne le font pas échouer.\n");
    assert_doc_page("reference/verifications.md", &page);
}
