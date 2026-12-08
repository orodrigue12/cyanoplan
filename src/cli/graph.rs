//! `cyanoplan graph [dossier] [--format mermaid|json] [--output fichier]`

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use clap::ArgMatches;

use super::style::Painter;
use super::target_dir;
use crate::core::Project;
use crate::export::graph::{to_json, to_mermaid};
use crate::extract::extract;
use crate::i18n::Catalog;

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let model = extract(&Project::load(&target_dir(m)));
    let text = match m.get_one::<String>("format").map(String::as_str) {
        Some("json") => serde_json::to_string_pretty(&to_json(&model)).unwrap_or_default() + "\n",
        _ => to_mermaid(&model, cat),
    };
    let Some(output) = m.get_one::<PathBuf>("output") else {
        let _ = write!(out, "{text}");
        return 0;
    };
    let shown = output.display().to_string();
    let written = output
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(output, text));
    if let Err(e) = written {
        let _ = writeln!(
            out,
            "{}\n",
            p.red(&format!("  {}", cat.write_failed(&shown, &e.to_string())))
        );
        return 1;
    }
    let msg = cat.graph_written(&shown, model.elements().len(), model.links.len());
    let _ = writeln!(out, "{}\n", p.green(&format!("  {msg}")));
    0
}
