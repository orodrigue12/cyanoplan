//! `cyanoplan init [dossier] [--name NOM] [--force]`

use std::io::Write;

use clap::ArgMatches;

use super::style::Painter;
use super::target_dir;
use crate::i18n::Catalog;
use crate::templates::{InitOptions, init};

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let target = target_dir(m);
    let name = m.get_one::<String>("name").cloned().unwrap_or_else(|| {
        target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    let opts = InitOptions {
        target: target.clone(),
        name,
        force: m.get_flag("force"),
    };
    let outcome = match init(&opts) {
        Ok(o) => o,
        Err(e) => {
            let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.init_failed(&e.to_string()))));
            return 1;
        }
    };

    let _ = writeln!(
        out,
        "{}",
        p.green(&format!(
            "  {}",
            cat.init_created(outcome.created, &target.display().to_string())
        ))
    );
    if !outcome.skipped.is_empty() {
        let _ = writeln!(
            out,
            "{}",
            p.yellow(&format!("  {}", cat.init_skipped(outcome.skipped.len())))
        );
        for f in &outcome.skipped {
            let _ = writeln!(out, "{}", p.dim(&format!("      {f}")));
        }
    }
    let bold = |s: &str| p.bold(s);
    let _ = writeln!(
        out,
        "\n{}\n\n  {}\n",
        cat.init_next_steps(&bold),
        p.dim(cat.init_example_notice())
    );
    0
}
