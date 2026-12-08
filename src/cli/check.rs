//! `cyanoplan check [dossier]`

use std::io::Write;

use clap::ArgMatches;

use super::style::Painter;
use super::target_dir;
use crate::checks::{Report, run_all};
use crate::core::{Project, Severity};
use crate::export::report::{to_json, to_sarif};
use crate::i18n::Catalog;

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let project = Project::load(&target_dir(m));
    let report = run_all(&project);
    let format = m.get_one::<String>("format").map_or("text", String::as_str);
    let json = match format {
        "json" => to_json(&report, cat),
        "sarif" => to_sarif(&report, cat),
        _ => return print(&report, cat, out),
    };
    let _ = writeln!(out, "{}", serde_json::to_string_pretty(&json).unwrap_or_default());
    u8::from(report.count(Severity::Error) > 0)
}

/// Prints the report and returns the exit code (1 if there is an error).
pub fn print(report: &Report, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    if let Some(s) = report.stats {
        let _ = writeln!(
            out,
            "{}",
            p.dim(&format!("  {}\n", cat.stats(s.rules, s.use_cases, s.events, s.screens)))
        );
    }
    for (severity, icon) in [(Severity::Error, "✖"), (Severity::Warning, "⚠"), (Severity::Info, "ℹ")] {
        for f in report.findings.iter().filter(|f| f.severity == severity) {
            let line = format!("  {icon} {}", cat.message(&f.message));
            let line = match severity {
                Severity::Error => p.red(&line),
                Severity::Warning => p.yellow(&line),
                Severity::Info => p.blue(&line),
            };
            let _ = writeln!(out, "{line}");
        }
    }
    let _ = writeln!(out);
    let errors = report.count(Severity::Error);
    let warnings = report.count(Severity::Warning);
    if errors > 0 {
        let _ = writeln!(
            out,
            "{}",
            p.red_bold(&format!("  {}\n", cat.summary_errors(errors, warnings)))
        );
        1
    } else if warnings > 0 {
        let _ = writeln!(
            out,
            "{}",
            p.yellow_bold(&format!("  {}\n", cat.summary_warnings(warnings)))
        );
        0
    } else {
        let _ = writeln!(out, "{}", p.green_bold(&format!("  {}\n", cat.summary_ok())));
        0
    }
}
