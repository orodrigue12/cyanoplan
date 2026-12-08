//! `cyanoplan add <type> "Titre" [dossier] [--dry-run]`

use std::fs;
use std::io::Write;

use clap::ArgMatches;

use super::style::Painter;
use super::target_dir;
use crate::add::{added_lines, plan};
use crate::core::Project;
use crate::extract::extract;
use crate::i18n::Catalog;

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let project = Project::load(&target_dir(m));
    let kind = m.get_one::<String>("type").map_or("", String::as_str);
    let title = m.get_one::<String>("title").map_or("", String::as_str);
    let dry_run = m.get_flag("dry-run");
    let plan = match plan(&project, &extract(&project), kind, title) {
        Ok(plan) => plan,
        Err(e) => {
            let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.add_error(&e))));
            return 1;
        }
    };
    for edit in &plan.edits {
        if !dry_run {
            let path = edit
                .rel
                .split('/')
                .fold(project.root().to_path_buf(), |acc, part| acc.join(part));
            let written = path
                .parent()
                .map_or(Ok(()), fs::create_dir_all)
                .and_then(|()| fs::write(&path, &edit.after));
            if let Err(e) = written {
                let _ = writeln!(
                    out,
                    "{}\n",
                    p.red(&format!("  {}", cat.write_failed(&edit.rel, &e.to_string())))
                );
                return 1;
            }
        }
        let line = cat.add_written(&plan.id, &edit.rel, edit.before.is_none(), dry_run);
        let _ = writeln!(out, "{}", p.green(&format!("  {line}")));
        for l in added_lines(edit) {
            let _ = writeln!(out, "{}", p.dim(&format!("    + {l}")));
        }
    }
    let _ = writeln!(out, "\n  {}\n", cat.add_next_steps(&plan.id));
    0
}
