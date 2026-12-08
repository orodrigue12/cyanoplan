//! Command line: argument parsing and dispatch.

mod check;
mod init;
pub mod style;

use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

use clap::error::{ContextKind, ErrorKind};
use clap::{Arg, ArgAction, ArgMatches, Command};

use crate::i18n::{Catalog, Lang, catalog};
use style::{Painter, banner};

fn command() -> Command {
    let dir = || {
        Arg::new("dir")
            .value_name("DOSSIER")
            .value_parser(clap::value_parser!(PathBuf))
    };
    Command::new("cyanoplan")
        .disable_help_flag(true)
        .disable_version_flag(true)
        .disable_help_subcommand(true)
        .allow_external_subcommands(true)
        .arg(Arg::new("help").short('h').long("help").action(ArgAction::SetTrue))
        .arg(
            Arg::new("version")
                .short('v')
                .long("version")
                .action(ArgAction::SetTrue),
        )
        .subcommand(
            Command::new("init")
                .disable_help_flag(true)
                .arg(dir())
                .arg(Arg::new("name").long("name").value_name("NOM"))
                .arg(Arg::new("force").long("force").action(ArgAction::SetTrue)),
        )
        .subcommand(Command::new("check").disable_help_flag(true).arg(dir()))
        .subcommand(Command::new("help"))
        .subcommand(Command::new("version"))
}

/// Runs the command line and returns the process exit code.
pub fn run<I, T>(args: I, out: &mut dyn Write) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cat = catalog(Lang::default());
    let p = Painter;
    // Output errors (closed pipe…) are not worth a crash: ignore them.
    let _ = writeln!(out, "{}", banner(cat));
    match command().try_get_matches_from(args) {
        Ok(matches) => dispatch(&matches, cat, out),
        Err(err) => {
            let _ = writeln!(out, "{}\n", p.red(&format!("  {}", argument_error(&err, cat))));
            let _ = writeln!(out, "{}", cat.help());
            1
        }
    }
}

fn dispatch(matches: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    match matches.subcommand() {
        Some(("init", m)) => init::run(m, cat, out),
        Some(("check", m)) => check::run(m, cat, out),
        Some(("version", _)) => 0,
        Some(("help", _)) => {
            let _ = writeln!(out, "{}", cat.help());
            0
        }
        Some((other, _)) => {
            let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.unknown_command(other))));
            let _ = writeln!(out, "{}", cat.help());
            1
        }
        None if matches.get_flag("version") => 0,
        None => {
            let _ = writeln!(out, "{}", cat.help());
            0
        }
    }
}

/// Translates a parsing error from clap.
fn argument_error(err: &clap::Error, cat: &dyn Catalog) -> String {
    let arg = match err.get(ContextKind::InvalidArg) {
        Some(clap::error::ContextValue::String(s)) => s.clone(),
        Some(clap::error::ContextValue::Strings(v)) => v.join(", "),
        _ => String::new(),
    };
    match err.kind() {
        ErrorKind::UnknownArgument => cat.unexpected_argument(&arg),
        ErrorKind::InvalidValue | ErrorKind::MissingRequiredArgument | ErrorKind::NoEquals => cat.missing_value(&arg),
        _ => cat.invalid_arguments(),
    }
}

/// Folder argument of a command, resolved to an absolute path.
fn target_dir(m: &ArgMatches) -> PathBuf {
    let dir = m
        .get_one::<PathBuf>("dir")
        .cloned()
        .unwrap_or_else(|| PathBuf::from("."));
    crate::core::fs::resolve(&dir)
}
