//! End-to-end tests: run the `cyanoplan` binary and compare its output with
//! the output of the JavaScript v0.1.0 CLI, recorded in `tests/golden/`.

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
fn init_then_check_matches_v0_1_0() {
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
fn check_without_design_matches_v0_1_0() {
    let (_d, root) = temp();
    assert_golden("check_empty", &["check", s(&root.join("missing"))], None, 1);
    assert_golden("check_nodocs", &["check", s(&root)], None, 1);
}

/// Same broken project as the one used to record the v0.1.0 output.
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
fn check_broken_project_matches_v0_1_0() {
    let (_d, root) = temp();
    let p2 = root.join("p2");
    broken_project(&p2);
    assert_golden("check_broken", &["check", s(&p2)], None, 1);
}

#[test]
fn check_invalid_config_matches_v0_1_0_except_parser_message() {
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
fn help_version_and_unknown_command_match_v0_1_0() {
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
