//! PDF through a Chromium-based browser already installed (Chrome,
//! Chromium, Edge), in headless mode. No PDF engine is embedded.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::plantuml::find_in_path;

/// A browser able to print to PDF: `CYANOPLAN_BROWSER`, then the usual
/// install places of Chrome, Chromium and Edge.
pub fn find_browser() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("CYANOPLAN_BROWSER").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p));
    }
    let fixed: &[&str] = if cfg!(target_os = "macos") {
        &[
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
        ]
    } else if cfg!(windows) {
        &[
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        ]
    } else {
        &[]
    };
    fixed.iter().map(PathBuf::from).find(|p| p.is_file()).or_else(|| {
        [
            "google-chrome",
            "google-chrome-stable",
            "chromium",
            "chromium-browser",
            "microsoft-edge",
            "chrome",
            "msedge",
        ]
        .iter()
        .find_map(|n| find_in_path(n))
    })
}

/// `file://` URL of an absolute path.
pub fn file_url(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    let s = if s.starts_with('/') { s } else { format!("/{s}") };
    let mut out = String::from("file://");
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~:".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Prints `html` (an absolute path) to `pdf` with the browser. Diagrams
/// drawn by scripts (Mermaid) get time to render before printing.
pub fn print(browser: &Path, html: &Path, pdf: &Path) -> Result<(), String> {
    // A PDF left by an earlier run must not pass for this one.
    let _ = std::fs::remove_file(pdf);
    // A throwaway browser profile, so that the user's own is never touched.
    let profile = std::env::temp_dir().join(format!("cyanoplan-pdf-{}", std::process::id()));
    let out = Command::new(browser)
        .arg("--headless")
        .arg("--disable-gpu")
        .arg("--no-sandbox")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--disable-extensions")
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg("--no-pdf-header-footer")
        .arg("--run-all-compositor-stages-before-draw")
        .arg("--virtual-time-budget=20000")
        .arg(format!("--print-to-pdf={}", pdf.display()))
        .arg(file_url(html))
        .output()
        .map_err(|e| e.to_string());
    let _ = std::fs::remove_dir_all(&profile);
    let out = out?;
    if pdf.is_file() && pdf.metadata().is_ok_and(|m| m.len() > 0) {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("échec du navigateur")
            .trim()
            .to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_urls_are_encoded() {
        assert_eq!(
            file_url(Path::new("/tmp/mon projet/é.html")),
            "file:///tmp/mon%20projet/%C3%A9.html"
        );
        assert_eq!(file_url(Path::new("C:\\x\\a.html")), "file:///C:/x/a.html");
    }
}
