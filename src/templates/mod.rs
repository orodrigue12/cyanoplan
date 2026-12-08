//! The design template embedded in the binary, and project initialisation.
//!
//! `template/` is the common base (it is the `web` profile). Each folder of
//! `profiles/` holds a `profile.json` manifest and an optional `files/`
//! overlay:
//!
//! - `remove`: base files (or folders ending with `/`) the profile drops;
//! - `patches`: small edits of base files, so that the example stays written
//!   once: `{"file", "after" | "before": "text of a line", "insert": "lines"}`
//!   or `{"file", "replace": "text", "with": "text"}`;
//! - `files/`: files added to the base, or replacing base files.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use include_dir::{Dir, DirEntry, include_dir};
use regex::{Captures, Regex};

use crate::core::DocFile;
use crate::core::date::today_utc;
use crate::core::fs::slugify;
use crate::extract::extract_docs;
use crate::i18n::{Lang, catalog};
use crate::trace::{MATRIX_FILE, render_block, update};

static TEMPLATE: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/template");
static PROFILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/profiles");

/// Profile used when none is given.
pub const DEFAULT_PROFILE: &str = "web";

/// Extensions of the files in which `{{VARIABLES}}` are replaced.
const TEXT_EXTENSIONS: &[&str] = &[
    "md", "mdc", "json", "yaml", "yml", "puml", "cml", "c4", "dbml", "feature", "dmn", "bpmn", "txt",
];

static VARIABLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{([A-Za-z0-9_]+)\}\}").expect("valid regex"));

/// A file of the embedded template.
#[derive(Debug, Clone, Copy)]
pub struct TemplateFile {
    /// Path relative to the template root, with `/`.
    pub rel: &'static str,
    pub contents: &'static [u8],
}

/// Every file of the base template, sorted by name at each folder level.
pub fn files() -> Vec<TemplateFile> {
    let mut out = Vec::new();
    collect(&TEMPLATE, "", &mut out);
    out
}

/// A project profile (`web`, `mobile`, `api`, `saas`, `entreprise`).
#[derive(Debug, Clone)]
pub struct Profile {
    pub id: &'static str,
    pub label: String,
    pub description: String,
    /// Base files (or folders, ending with `/`) the profile does not use.
    pub remove: Vec<String>,
    pub patches: Vec<Patch>,
    overlay: Option<&'static Dir<'static>>,
}

/// An edit of a base file by a profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patch {
    pub file: String,
    pub kind: PatchKind,
    /// Text searched for: part of a line for `After`/`Before`, any text for `Replace`.
    pub anchor: String,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchKind {
    After,
    Before,
    Replace,
}

impl Patch {
    fn parse(v: &serde_json::Value) -> Option<Self> {
        let get = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
        let (kind, anchor, text) = if let Some(a) = get("after") {
            (PatchKind::After, a, get("insert")?)
        } else if let Some(a) = get("before") {
            (PatchKind::Before, a, get("insert")?)
        } else {
            (PatchKind::Replace, get("replace")?, get("with")?)
        };
        Some(Self {
            file: get("file")?,
            kind,
            anchor,
            text,
        })
    }

    /// Applies the patch; `None` when the anchor is not found exactly once.
    pub fn apply(&self, text: &str) -> Option<String> {
        if text.matches(self.anchor.as_str()).count() != 1 {
            return None;
        }
        let start = text.find(self.anchor.as_str())?;
        match self.kind {
            PatchKind::Replace => Some(text.replacen(self.anchor.as_str(), &self.text, 1)),
            PatchKind::After => {
                let end = text[start..].find('\n').map_or(text.len(), |i| start + i + 1);
                let sep = if end == text.len() && !text.ends_with('\n') {
                    "\n"
                } else {
                    ""
                };
                Some(format!("{}{sep}{}\n{}", &text[..end], self.text, &text[end..]))
            }
            PatchKind::Before => {
                let line = text[..start].rfind('\n').map_or(0, |i| i + 1);
                Some(format!("{}{}\n{}", &text[..line], self.text, &text[line..]))
            }
        }
    }
}

/// Every profile, the default one first.
pub fn profiles() -> Vec<Profile> {
    let mut out: Vec<Profile> = PROFILES
        .dirs()
        .filter_map(|dir| {
            let id = dir.path().file_name()?.to_str()?;
            let manifest = dir.get_file(dir.path().join("profile.json"))?;
            let v: serde_json::Value = serde_json::from_slice(manifest.contents()).expect("valid profile.json");
            let text = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_string();
            let remove = v
                .get("remove")
                .and_then(|r| r.as_array())
                .map(|r| r.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                .unwrap_or_default();
            let patches = v
                .get("patches")
                .and_then(|r| r.as_array())
                .map(|r| r.iter().map(|p| Patch::parse(p).expect("valid patch")).collect())
                .unwrap_or_default();
            Some(Profile {
                id,
                label: text("label"),
                description: text("description"),
                remove,
                patches,
                overlay: dir.get_dir(dir.path().join("files")),
            })
        })
        .collect();
    out.sort_by_key(|p| (p.id != DEFAULT_PROFILE, v_order(p.id)));
    out
}

/// Display order of the profiles, from the simplest to the largest.
fn v_order(id: &str) -> usize {
    ["web", "mobile", "api", "saas", "entreprise"]
        .iter()
        .position(|p| *p == id)
        .unwrap_or(usize::MAX)
}

pub fn profile(id: &str) -> Option<Profile> {
    profiles().into_iter().find(|p| p.id == id)
}

impl Profile {
    /// Files of the project this profile creates, sorted like [`files`],
    /// with the patches applied. A patch whose anchor is missing is skipped
    /// (a unit test makes sure none is).
    pub fn files(&self) -> Vec<(&'static str, std::borrow::Cow<'static, [u8]>)> {
        self.raw_files()
            .into_iter()
            .map(|f| {
                let mut bytes = std::borrow::Cow::Borrowed(f.contents);
                for patch in self.patches.iter().filter(|p| p.file == f.rel) {
                    if let Some(t) = patch.apply(&String::from_utf8_lossy(&bytes)) {
                        bytes = std::borrow::Cow::Owned(t.into_bytes());
                    }
                }
                (f.rel, bytes)
            })
            .collect()
    }

    /// Patches whose anchor is not found exactly once in their file.
    pub fn broken_patches(&self) -> Vec<&Patch> {
        let files = self.raw_files();
        let mut texts: Vec<(&str, String)> = files
            .iter()
            .map(|f| (f.rel, String::from_utf8_lossy(f.contents).into_owned()))
            .collect();
        let mut broken = Vec::new();
        for patch in &self.patches {
            match texts
                .iter_mut()
                .find(|(rel, _)| *rel == patch.file)
                .and_then(|(_, t)| patch.apply(t).map(|n| (t, n)))
            {
                Some((t, n)) => *t = n,
                None => broken.push(patch),
            }
        }
        broken
    }

    fn raw_files(&self) -> Vec<TemplateFile> {
        let removed = |rel: &str| {
            self.remove.iter().any(|r| {
                if r.ends_with('/') {
                    rel.starts_with(r.as_str())
                } else {
                    rel == r
                }
            })
        };
        let mut out: Vec<TemplateFile> = files().into_iter().filter(|f| !removed(f.rel)).collect();
        if let Some(dir) = self.overlay {
            let mut extra = Vec::new();
            collect(dir, &format!("{}/", dir.path().to_str().expect("UTF-8")), &mut extra);
            for f in extra {
                match out.iter_mut().find(|o| o.rel == f.rel) {
                    Some(o) => *o = f,
                    None => out.push(f),
                }
            }
        }
        out.sort_by(|a, b| a.rel.split('/').cmp(b.rel.split('/')));
        out
    }
}

fn collect(dir: &'static Dir<'static>, prefix: &str, out: &mut Vec<TemplateFile>) {
    let mut entries: Vec<&'static DirEntry<'static>> = dir.entries().iter().collect();
    entries.sort_by_key(|e| e.path().file_name().map(|n| n.to_os_string()));
    for entry in entries {
        match entry {
            DirEntry::Dir(d) => collect(d, prefix, out),
            DirEntry::File(f) => {
                let path = f.path().to_str().expect("template paths are UTF-8");
                let rel = path.strip_prefix(prefix).unwrap_or(path);
                out.push(TemplateFile {
                    rel,
                    contents: f.contents(),
                });
            }
        }
    }
}

/// Values substituted for `{{NAME}}` placeholders.
#[derive(Debug, Clone, Default)]
pub struct Variables(BTreeMap<&'static str, String>);

impl Variables {
    /// Standard variables for a project name.
    pub fn for_project(name: &str) -> Self {
        Self::new(name, DEFAULT_PROFILE)
    }

    pub fn new(name: &str, profile: &str) -> Self {
        let mut vars = BTreeMap::new();
        vars.insert("PROFILE", profile.to_string());
        vars.insert("PROJECT_NAME", name.to_string());
        vars.insert("PROJECT_SLUG", slugify(name));
        vars.insert("DATE", today_utc());
        vars.insert("CYANOPLAN_VERSION", crate::VERSION.to_string());
        Self(vars)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }
}

/// Replaces known `{{NAME}}` placeholders; unknown ones are left as they are.
pub fn render(text: &str, vars: &Variables) -> String {
    VARIABLE
        .replace_all(text, |c: &Captures| {
            vars.get(&c[1]).map_or_else(|| c[0].to_string(), str::to_string)
        })
        .into_owned()
}

fn is_text(rel: &str) -> bool {
    Path::new(rel)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| TEXT_EXTENSIONS.contains(&e))
}

/// Options of `cyanoplan init`.
#[derive(Debug, Clone)]
pub struct InitOptions {
    pub target: PathBuf,
    pub name: String,
    pub force: bool,
    /// Profile identifier; see [`profiles`].
    pub profile: String,
}

/// What `init` did.
#[derive(Debug, Clone, Default)]
pub struct InitOutcome {
    pub created: usize,
    /// Template files not written because they already existed.
    pub skipped: Vec<String>,
}

/// Files of a new project with `profile`, variables replaced, and the
/// traceability matrix generated from the other files.
pub fn render_project(profile: &Profile, vars: &Variables) -> Vec<(&'static str, Vec<u8>)> {
    let mut out: Vec<(&'static str, Vec<u8>)> = profile
        .files()
        .into_iter()
        .map(|(rel, contents)| {
            let bytes = if is_text(rel) {
                render(&String::from_utf8_lossy(&contents), vars).into_bytes()
            } else {
                contents.into_owned()
            };
            (rel, bytes)
        })
        .collect();
    let docs: Vec<DocFile> = out
        .iter()
        .filter(|(rel, _)| rel.starts_with("docs/") && *rel != MATRIX_FILE)
        .map(|(rel, b)| DocFile {
            rel: (*rel).to_string(),
            text: String::from_utf8_lossy(b).into_owned(),
        })
        .collect();
    let cat = catalog(Lang::default());
    let (block, _) = render_block(&extract_docs(&docs), cat);
    match out.iter_mut().find(|(rel, _)| *rel == MATRIX_FILE) {
        Some((_, b)) => *b = update(Some(&String::from_utf8_lossy(b)), &block, cat).into_bytes(),
        None => out.push((MATRIX_FILE, cat.matrix_document(&block).into_bytes())),
    }
    out
}

/// Copies the template of the chosen profile into `target`, replacing the
/// variables in text files. Existing files are kept unless `force` is set.
pub fn init(opts: &InitOptions) -> io::Result<InitOutcome> {
    let profile = profile(&opts.profile).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("profil inconnu : {}", opts.profile),
        )
    })?;
    let vars = Variables::new(&opts.name, profile.id);
    fs::create_dir_all(&opts.target)?;
    let mut outcome = InitOutcome::default();
    for (rel, bytes) in render_project(&profile, &vars) {
        let dest = rel.split('/').fold(opts.target.clone(), |p, part| p.join(part));
        if dest.exists() && !opts.force {
            outcome.skipped.push(rel.to_string());
            continue;
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&dest, bytes)?;
        outcome.created += 1;
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_is_embedded_with_hidden_files() {
        let rels: Vec<_> = files().iter().map(|f| f.rel).collect();
        assert_eq!(rels.len(), 48);
        assert_eq!(rels[0], ".claude/commands/cyano-architecture.md");
        assert!(rels.contains(&".mcp.json"));
        assert!(rels.contains(&"docs/99-tracabilite/matrice.md"));
    }

    #[test]
    fn render_replaces_known_variables_only() {
        let vars = Variables::for_project("Épicerie Démo");
        assert_eq!(
            render("{{PROJECT_NAME}}/{{PROJECT_SLUG}}/{{OTHER}}", &vars),
            "Épicerie Démo/epicerie_demo/{{OTHER}}"
        );
        assert_eq!(render("{{DATE}}", &vars).len(), 10);
    }

    #[test]
    fn init_keeps_existing_files_unless_forced() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("p");
        let opts = InitOptions {
            target: target.clone(),
            name: "Demo".into(),
            force: false,
            profile: DEFAULT_PROFILE.into(),
        };
        let first = init(&opts).unwrap();
        assert_eq!((first.created, first.skipped.len()), (48, 0));
        let vision = fs::read_to_string(target.join("docs/00-vision/vision.md")).unwrap();
        assert!(vision.starts_with("# Vision produit — Demo"));
        assert!(!vision.contains("{{"));

        fs::write(target.join("AGENTS.md"), "mine").unwrap();
        let again = init(&opts).unwrap();
        assert_eq!((again.created, again.skipped.len()), (0, 48));
        assert_eq!(fs::read_to_string(target.join("AGENTS.md")).unwrap(), "mine");

        let forced = init(&InitOptions { force: true, ..opts }).unwrap();
        assert_eq!(forced.created, 48);
        assert_ne!(fs::read_to_string(target.join("AGENTS.md")).unwrap(), "mine");
    }

    #[test]
    fn web_profile_is_the_base_template_unchanged() {
        let web = profile("web").unwrap();
        let vars = Variables::new("Demo", "web");
        let base: Vec<(String, Vec<u8>)> = files()
            .into_iter()
            .map(|f| {
                let b = if is_text(f.rel) {
                    render(&String::from_utf8_lossy(f.contents), &vars).into_bytes()
                } else {
                    f.contents.to_vec()
                };
                (f.rel.to_string(), b)
            })
            .collect();
        let rendered: Vec<(String, Vec<u8>)> = render_project(&web, &vars)
            .into_iter()
            .map(|(r, b)| (r.to_string(), b))
            .collect();
        assert_eq!(rendered, base, "the template matrix must match `cyanoplan trace`");
    }

    #[test]
    fn profiles_are_listed_default_first() {
        let ids: Vec<_> = profiles().iter().map(|p| p.id).collect();
        assert_eq!(ids, ["web", "mobile", "api", "saas", "entreprise"]);
        assert!(
            profiles()
                .iter()
                .all(|p| !p.label.is_empty() && !p.description.is_empty())
        );
    }

    #[test]
    fn every_patch_applies_exactly_once() {
        for p in profiles() {
            let broken: Vec<_> = p.broken_patches().into_iter().map(|b| (&b.file, &b.anchor)).collect();
            assert!(broken.is_empty(), "profile {}: {broken:?}", p.id);
        }
    }

    #[test]
    fn patches() {
        let after = Patch {
            file: String::new(),
            kind: PatchKind::After,
            anchor: "b".into(),
            text: "X".into(),
        };
        assert_eq!(after.apply("a\nb1\nc\n").unwrap(), "a\nb1\nX\nc\n");
        assert_eq!(after.apply("a\nb").unwrap(), "a\nb\nX\n");
        assert_eq!(after.apply("b b"), None, "ambiguous anchor");
        assert_eq!(after.apply("a"), None, "missing anchor");
        let before = Patch {
            kind: PatchKind::Before,
            ..after.clone()
        };
        assert_eq!(before.apply("a\nxb\n").unwrap(), "a\nX\nxb\n");
        let replace = Patch {
            kind: PatchKind::Replace,
            anchor: "b\nc".into(),
            ..after
        };
        assert_eq!(replace.apply("a\nb\nc\n").unwrap(), "a\nX\n");
    }
}
