//! `cyanoplan validate <couche> [dossier] [--to draft|review|validated] [--force]`

use std::fs;
use std::io::Write;

use clap::ArgMatches;

use super::style::Painter;
use super::target_dir;
use crate::core::Project;
use crate::core::stats::CONFIG_FILE;
use crate::extract::extract;
use crate::i18n::Catalog;
use crate::status::validate;

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let project = Project::load(&target_dir(m));
    let layer = m.get_one::<String>("layer").map_or("", String::as_str);
    let to = m.get_one::<String>("to").map_or("validated", String::as_str);
    let v = match validate(&project, &extract(&project), layer, to, m.get_flag("force")) {
        Ok(v) => v,
        Err(e) => {
            let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.validate_error(&e))));
            return 1;
        }
    };
    let unchanged = v.from.as_deref() == Some(v.to.as_str());
    if let Err(e) = if unchanged {
        Ok(())
    } else {
        fs::write(project.root().join(CONFIG_FILE), &v.config_text)
    } {
        let _ = writeln!(
            out,
            "{}\n",
            p.red(&format!("  {}", cat.write_failed(CONFIG_FILE, &e.to_string())))
        );
        return 1;
    }
    let _ = writeln!(
        out,
        "{}",
        p.green(&format!("  {}", cat.validate_done(&v.layer, v.from.as_deref(), &v.to)))
    );
    if v.accepted_warnings > 0 {
        let _ = writeln!(
            out,
            "{}",
            p.yellow(&format!("  {}", cat.validate_forced(v.accepted_warnings)))
        );
    }
    let _ = writeln!(out);
    0
}
