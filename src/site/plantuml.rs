//! PlantUML diagrams as SVG.
//!
//! Offline by default: diagrams are drawn only with a PlantUML installed on
//! the machine (`CYANOPLAN_PLANTUML` command, `plantuml` in the PATH, or
//! `PLANTUML_JAR` with `java`). A PlantUML server is used only when asked
//! with `--plantuml-server URL`: then the page links to the server, which
//! receives the diagram text.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// How diagrams are drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Renderer {
    /// Source only.
    None,
    /// A local command reading the diagram on stdin and writing SVG on stdout.
    Local { program: PathBuf, args: Vec<String> },
    /// Images served by a PlantUML server (`https://…/plantuml`).
    Server(String),
}

impl Renderer {
    /// The renderer to use: the server if given, else a local PlantUML if found.
    pub fn detect(server: Option<&str>) -> Self {
        if let Some(url) = server {
            return Self::Server(url.trim_end_matches('/').to_string());
        }
        let pipe = [
            "-tsvg".to_string(),
            "-pipe".to_string(),
            "-charset".to_string(),
            "UTF-8".to_string(),
        ];
        if let Some(cmd) = std::env::var_os("CYANOPLAN_PLANTUML").filter(|c| !c.is_empty()) {
            return Self::Local {
                program: PathBuf::from(cmd),
                args: pipe.to_vec(),
            };
        }
        if let Some(p) = find_in_path("plantuml") {
            return Self::Local {
                program: p,
                args: pipe.to_vec(),
            };
        }
        if let (Some(jar), Some(java)) = (std::env::var_os("PLANTUML_JAR"), find_in_path("java")) {
            let mut args = vec![
                "-Djava.awt.headless=true".to_string(),
                "-jar".to_string(),
                jar.to_string_lossy().into_owned(),
            ];
            args.extend(pipe);
            return Self::Local { program: java, args };
        }
        Self::None
    }

    pub fn describe(&self) -> String {
        match self {
            Self::None => "aucun (sources affichées)".to_string(),
            Self::Local { program, .. } => format!("PlantUML local ({})", program.display()),
            Self::Server(url) => format!("serveur {url}"),
        }
    }
}

/// An executable in the PATH.
pub fn find_in_path(name: &str) -> Option<PathBuf> {
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.BAT;.CMD".into())
            .split(';')
            .map(str::to_lowercase)
            .collect()
    } else {
        vec![String::new()]
    };
    std::env::split_paths(&std::env::var_os("PATH")?).find_map(|dir| {
        exts.iter()
            .map(|e| dir.join(format!("{name}{e}")))
            .find(|p| is_executable(p))
    })
}

fn is_executable(p: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        p.is_file() && p.metadata().is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        p.is_file()
    }
}

/// Draws diagrams and remembers them (for `serve`, which rebuilds often).
#[derive(Debug, Default)]
pub struct Cache {
    svgs: HashMap<String, Option<String>>,
}

impl Cache {
    /// HTML of the drawing, or `None` when it cannot be drawn.
    pub fn render(&mut self, renderer: &Renderer, source: &str) -> Option<String> {
        match renderer {
            Renderer::None => None,
            Renderer::Server(url) => {
                let hex: String = source.bytes().map(|b| format!("{b:02x}")).collect();
                Some(format!(
                    "<img class=\"diagram\" alt=\"diagramme\" src=\"{}/svg/~h{hex}\">",
                    super::html::esc(url)
                ))
            }
            Renderer::Local { program, args } => self
                .svgs
                .entry(source.to_string())
                .or_insert_with(|| run(program, args, source))
                .clone()
                .map(|svg| format!("<div class=\"diagram\">{svg}</div>")),
        }
    }
}

fn run(program: &Path, args: &[String], source: &str) -> Option<String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(source.as_bytes()).ok()?;
    let out = child.wait_with_output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let start = text.find("<svg")?;
    let end = text.rfind("</svg>")? + "</svg>".len();
    // A PlantUML syntax error still produces an image: keep it, it shows the error.
    (out.status.success() || start < end).then(|| text[start..end].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_url_carries_the_hex_source() {
        let r = Renderer::detect(Some("https://example.org/plantuml/"));
        let html = Cache::default().render(&r, "A").unwrap();
        assert_eq!(
            html,
            "<img class=\"diagram\" alt=\"diagramme\" src=\"https://example.org/plantuml/svg/~h41\">"
        );
        assert_eq!(Cache::default().render(&Renderer::None, "A"), None);
    }

    #[cfg(unix)]
    #[test]
    fn local_command_output_is_cached() {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("fake-plantuml");
        let counter = dir.path().join("count");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\necho x >> '{}'\ncat > /dev/null\necho '<?xml?><svg>ok</svg>'\n",
                counter.display()
            ),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let r = Renderer::Local {
            program: script,
            args: vec![],
        };
        let mut cache = Cache::default();
        assert_eq!(
            cache.render(&r, "@startuml\n@enduml").unwrap(),
            "<div class=\"diagram\"><svg>ok</svg></div>"
        );
        cache.render(&r, "@startuml\n@enduml");
        assert_eq!(std::fs::read_to_string(counter).unwrap().lines().count(), 1);
    }
}
