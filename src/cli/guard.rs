//! `cyanoplan guard [dossier] [--since REF] [--install-hook [--force]]`

use std::fs;
use std::io::Write;

use clap::ArgMatches;

use super::style::Painter;
use super::target_dir;
use crate::core::Project;
use crate::guard::{HOOK_MARK, changed_since, guard, hook_script, hook_target};
use crate::i18n::Catalog;
use crate::trace::MATRIX_FILE;

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let root = target_dir(m);
    let fail = |out: &mut dyn Write, text: String| {
        let _ = writeln!(out, "{}\n", p.red(&format!("  {text}")));
        1
    };
    if m.get_flag("install-hook") {
        return install_hook(&root, m.get_flag("force"), cat, out);
    }
    let project = Project::load(&root);
    if !project.has_docs() {
        return fail(out, cat.trace_no_docs());
    }
    let since = m.get_one::<String>("since").map(String::as_str);
    let changed = match since.map(|s| changed_since(&root, s)).transpose() {
        Ok(c) => c,
        Err(e) => return fail(out, cat.guard_git_failed(&e)),
    };
    let report = guard(&project, cat, changed.as_deref());
    if report.passed() {
        let _ = writeln!(
            out,
            "{}\n",
            p.green(&format!("  {}", cat.guard_passed(report.warnings, since)))
        );
        return 0;
    }
    if report.errors > 0 {
        let _ = writeln!(out, "{}", p.red(&format!("  {}", cat.guard_errors(report.errors))));
    }
    if report.matrix_outdated {
        let _ = writeln!(out, "{}", p.red(&format!("  {}", cat.trace_outdated(MATRIX_FILE))));
    }
    for d in &report.drift {
        let _ = writeln!(out, "{}", p.red(&format!("  {}", cat.guard_drift(&d.file, &d.layer))));
    }
    let _ = writeln!(out, "\n{}\n", p.red_bold(&format!("  {}", cat.guard_failed())));
    1
}

fn install_hook(root: &std::path::Path, force: bool, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let (path, prefix) = match hook_target(root) {
        Ok(t) => t,
        Err(e) => {
            let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.guard_git_failed(&e))));
            return 1;
        }
    };
    let shown = path.display().to_string();
    let ours = fs::read_to_string(&path).is_ok_and(|t| t.contains(HOOK_MARK));
    if path.exists() && !ours && !force {
        let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.hook_exists(&shown))));
        return 1;
    }
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&path, hook_script(&prefix)));
    if let Err(e) = written {
        let _ = writeln!(
            out,
            "{}\n",
            p.red(&format!("  {}", cat.write_failed(&shown, &e.to_string())))
        );
        return 1;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o755));
    }
    let _ = writeln!(out, "{}\n", p.green(&format!("  {}", cat.hook_installed(&shown))));
    0
}
