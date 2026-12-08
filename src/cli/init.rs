//! `cyanoplan init [dossier] [--name NOM] [--profile PROFIL] [--force] [--yes]`
//!
//! In an interactive terminal, the missing name and profile are asked for;
//! with `--yes`, or when the input is not a terminal (CI, pipe), the
//! defaults are used without asking.

use std::io::Write;
use std::path::Path;

use clap::ArgMatches;
use dialoguer::console::Term;
use dialoguer::theme::{SimpleTheme, Theme};
use dialoguer::{Confirm, Input, Select};

/// The default theme, with the confirmation in French (`[O/n]`, `oui`).
struct French;

impl Theme for French {
    fn format_confirm_prompt(
        &self,
        f: &mut dyn std::fmt::Write,
        prompt: &str,
        default: Option<bool>,
    ) -> std::fmt::Result {
        let hint = match default {
            Some(true) => "[O/n]",
            Some(false) => "[o/N]",
            None => "[o/n]",
        };
        write!(f, "{prompt} {hint} ")
    }

    fn format_confirm_prompt_selection(
        &self,
        f: &mut dyn std::fmt::Write,
        prompt: &str,
        selection: Option<bool>,
    ) -> std::fmt::Result {
        match selection {
            Some(b) => write!(f, "{prompt} {}", if b { "oui" } else { "non" }),
            None => SimpleTheme.format_confirm_prompt_selection(f, prompt, None),
        }
    }
}

use super::style::Painter;
use super::target_dir;
use crate::i18n::Catalog;
use crate::templates::{DEFAULT_PROFILE, InitOptions, init, profile, profiles};

/// Answers given in the terminal; `None` if the user cancelled.
struct Answers {
    name: String,
    profile: String,
}

fn default_name(target: &Path) -> String {
    target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn ask(cat: &dyn Catalog, name: Option<String>, profile_id: Option<String>, target: &Path) -> Option<Answers> {
    let name = match name {
        Some(n) => n,
        None => Input::<String>::with_theme(&French)
            .with_prompt(cat.prompt_name())
            .default(default_name(target))
            .interact_text()
            .ok()?,
    };
    let profile_id = match profile_id {
        Some(p) => p,
        None => {
            let all = profiles();
            let items: Vec<String> = all.iter().map(|p| format!("{:<11} {}", p.id, p.label)).collect();
            let i = Select::with_theme(&French)
                .with_prompt(cat.prompt_profile())
                .items(&items)
                .default(0)
                .interact()
                .ok()?;
            all[i].id.to_string()
        }
    };
    let go = Confirm::with_theme(&French)
        .wait_for_newline(true)
        .with_prompt(cat.prompt_confirm(&name, &profile_id, &target.display().to_string()))
        .default(true)
        .interact()
        .ok()?;
    go.then_some(Answers {
        name,
        profile: profile_id,
    })
}

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let target = target_dir(m);
    let name = m.get_one::<String>("name").cloned();
    let profile_id = m.get_one::<String>("profile").cloned();
    let interactive = !m.get_flag("yes")
        && (name.is_none() || profile_id.is_none())
        && Term::stdout().is_term()
        && Term::stderr().is_term();
    let answers = if interactive {
        match ask(cat, name, profile_id, &target) {
            Some(a) => a,
            None => {
                let _ = writeln!(out, "{}\n", p.yellow(&format!("  {}", cat.init_cancelled())));
                return 1;
            }
        }
    } else {
        Answers {
            name: name.unwrap_or_else(|| default_name(&target)),
            profile: profile_id.unwrap_or_else(|| DEFAULT_PROFILE.to_string()),
        }
    };
    let opts = InitOptions {
        target: target.clone(),
        name: answers.name,
        force: m.get_flag("force"),
        profile: answers.profile,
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
    if let Some(prof) = profile(&opts.profile).filter(|p| p.id != DEFAULT_PROFILE) {
        let _ = writeln!(
            out,
            "{}",
            p.dim(&format!("    {}", cat.init_profile(prof.id, &prof.label)))
        );
    }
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
