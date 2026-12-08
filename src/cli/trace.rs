//! `cyanoplan trace [dossier] [--check]`

use std::fs;
use std::io::Write;

use clap::ArgMatches;

use super::style::Painter;
use super::target_dir;
use crate::core::Project;
use crate::extract::extract;
use crate::i18n::Catalog;
use crate::trace::{MATRIX_FILE, current_block, render_block, update};

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let project = Project::load(&target_dir(m));
    if !project.has_docs() {
        let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.trace_no_docs())));
        return 1;
    }
    let (block, rows) = render_block(&extract(&project), cat);
    let path = project.root().join(MATRIX_FILE);
    let old = fs::read_to_string(&path).ok();
    let up_to_date = old.as_deref().and_then(current_block).as_deref() == Some(block.as_str());

    if m.get_flag("check") {
        if up_to_date {
            let _ = writeln!(
                out,
                "{}\n",
                p.green(&format!("  {}", cat.trace_up_to_date(MATRIX_FILE)))
            );
            return 0;
        }
        let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.trace_outdated(MATRIX_FILE))));
        return 1;
    }
    if up_to_date {
        let _ = writeln!(out, "{}\n", p.green(&format!("  {}", cat.trace_unchanged(MATRIX_FILE))));
        return 0;
    }
    let new = update(old.as_deref(), &block, cat);
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&path, new));
    if let Err(e) = written {
        let _ = writeln!(
            out,
            "{}\n",
            p.red(&format!("  {}", cat.write_failed(MATRIX_FILE, &e.to_string())))
        );
        return 1;
    }
    let _ = writeln!(
        out,
        "{}\n",
        p.green(&format!("  {}", cat.trace_written(MATRIX_FILE, rows)))
    );
    0
}
