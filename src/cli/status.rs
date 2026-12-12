//! `cyanoplan status [dossier] [--format text|json]`

use std::io::Write;

use clap::ArgMatches;
use serde_json::json;

use super::style::Painter;
use super::target_dir;
use crate::core::{Config, Project};
use crate::extract::extract;
use crate::i18n::Catalog;
use crate::status::{StatusReport, status};

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let project = Project::load(&target_dir(m));
    if !project.has_docs() {
        let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.trace_no_docs())));
        return 1;
    }
    let config = Config::load(&project);
    let report = status(&project, &extract(&project), &config);
    if m.get_one::<String>("format").is_some_and(|f| f == "json") {
        let _ = writeln!(
            out,
            "{}",
            serde_json::to_string_pretty(&to_json(&report)).unwrap_or_default()
        );
        return 0;
    }
    print(&report, cat, out);
    0
}

pub(crate) fn to_json(r: &StatusReport) -> serde_json::Value {
    let pair = |(covered, total): (usize, usize)| json!({ "covered": covered, "total": total });
    json!({
        "tool": "cyanoplan",
        "version": crate::VERSION,
        "profile": r.profile,
        "layers": r.layers.iter().map(|l| json!({
            "layer": l.layer,
            "status": l.status,
            "elements": l.elements,
            "errors": l.errors,
            "warnings": l.warnings,
        })).collect::<Vec<_>>(),
        "globalErrors": r.global_errors,
        "globalWarnings": r.global_warnings,
        "coverage": {
            "rulesSpecified": pair(r.coverage.rules_specified),
            "useCasesWithBehavior": pair(r.coverage.use_cases_with_behavior),
            "useCasesWithScreen": pair(r.coverage.use_cases_with_screen),
            "screensWithWireframe": pair(r.coverage.screens_with_wireframe),
            "nonFunctionalWithAdr": pair(r.coverage.nfr_with_adr),
        },
        "nextToValidate": r.next_to_validate().map(|l| l.layer.clone()),
    })
}

fn print(r: &StatusReport, cat: &dyn Catalog, out: &mut dyn Write) {
    let p = Painter;
    let _ = writeln!(out, "{}\n", p.dim(&format!("  {}", cat.status_profile(&r.profile))));
    let [h_layer, h_status, h_elements, h_errors, h_warnings] = cat.status_headers();
    let _ = writeln!(
        out,
        "{}",
        p.bold(&format!(
            "  {h_layer:<20} {h_status:<10} {h_elements:>9} {h_errors:>8} {h_warnings:>8}"
        ))
    );
    for l in &r.layers {
        let status = l.status.clone().unwrap_or_else(|| "—".to_string());
        let line = format!(
            "  {:<20} {:<10} {:>9} {:>8} {:>8}",
            l.layer, status, l.elements, l.errors, l.warnings
        );
        let line = if l.errors > 0 {
            p.red(&line)
        } else if l.warnings > 0 {
            p.yellow(&line)
        } else if l.status.as_deref() == Some("validated") {
            p.green(&line)
        } else {
            line
        };
        let _ = writeln!(out, "{line}");
    }
    if r.global_errors + r.global_warnings > 0 {
        let _ = writeln!(
            out,
            "{}",
            p.red(&format!("  {}", cat.status_global(r.global_errors, r.global_warnings)))
        );
    }
    let c = &r.coverage;
    let mut parts = vec![
        cat.coverage_rules(c.rules_specified),
        cat.coverage_behavior(c.use_cases_with_behavior),
    ];
    if c.use_cases_with_screen.1 > 0 {
        parts.push(cat.coverage_screens(c.use_cases_with_screen));
    }
    if c.screens_with_wireframe.1 > 0 {
        parts.push(cat.coverage_wireframes(c.screens_with_wireframe));
    }
    parts.push(cat.coverage_adr(c.nfr_with_adr));
    let _ = writeln!(out, "\n  {}", cat.coverage_title());
    for part in parts {
        let _ = writeln!(out, "    {part}");
    }
    let next = match r.next_to_validate() {
        Some(l) => cat.status_next(&l.layer),
        None => cat.status_all_validated(),
    };
    let _ = writeln!(out, "\n  {}\n", p.bold(&next));
}
