//! File system helpers: deterministic directory walk, paths and slugs.

use std::fs;
use std::path::{Component, Path, PathBuf};

use unicode_normalization::UnicodeNormalization;

/// Lists every file under `dir`, recursively, as paths relative to `dir`
/// joined with `/`. Entries are sorted by name at each level, so the order
/// is the same on every platform. A missing directory gives an empty list.
pub fn walk(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    walk_into(dir, "", &mut out);
    out
}

fn walk_into(dir: &Path, prefix: &str, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir {
            walk_into(&entry.path(), &rel, out);
        } else {
            out.push(rel);
        }
    }
}

/// Reads a file as text, replacing invalid UTF-8. Missing or unreadable
/// files give an empty string.
pub fn read_text(path: &Path) -> String {
    fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

/// Makes a path absolute and removes `.` and `..` segments without touching
/// the file system (like Node's `path.resolve`).
pub fn resolve(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !matches!(
                    out.components().next_back(),
                    Some(Component::RootDir | Component::Prefix(_)) | None
                ) {
                    out.pop();
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// Turns a project name into a lowercase identifier: accents removed,
/// any run of other characters replaced by `_`. Falls back to `projet`.
pub fn slugify(name: &str) -> String {
    let ascii: String = name
        .nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .collect::<String>()
        .to_lowercase();
    let mut slug = String::with_capacity(ascii.len());
    let mut pending_sep = false;
    for c in ascii.chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            if pending_sep && !slug.is_empty() {
                slug.push('_');
            }
            pending_sep = false;
            slug.push(c);
        } else {
            pending_sep = true;
        }
    }
    if slug.is_empty() { "projet".to_string() } else { slug }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_removes_accents_and_separators() {
        assert_eq!(slugify("Épicerie Démo"), "epicerie_demo");
        assert_eq!(slugify("  Mon -- Projet 2 "), "mon_projet_2");
        assert_eq!(slugify("***"), "projet");
        assert_eq!(slugify(""), "projet");
    }

    #[test]
    fn walk_is_sorted_per_level() {
        let dir = tempfile::tempdir().unwrap();
        for f in ["b.txt", "a/z.txt", "a-b.txt", "a/c/d.txt"] {
            let p = dir.path().join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, "").unwrap();
        }
        assert_eq!(walk(dir.path()), ["a/c/d.txt", "a/z.txt", "a-b.txt", "b.txt"]);
        assert!(walk(&dir.path().join("missing")).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn resolve_removes_dot_segments() {
        assert_eq!(resolve(Path::new("/a/b/../c/./d")), PathBuf::from("/a/c/d"));
        assert_eq!(resolve(Path::new("/../x")), PathBuf::from("/x"));
    }
}
