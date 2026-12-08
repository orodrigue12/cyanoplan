//! Command line: argument parsing and dispatch.

mod add;
mod check;
mod export;
mod graph;
mod init;
mod serve;
mod status;
pub mod style;
mod trace;
mod validate;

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
    let sub = |name: &'static str| Command::new(name).disable_help_flag(true);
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
            sub("init")
                .arg(dir())
                .arg(Arg::new("name").long("name").value_name("NOM"))
                .arg(Arg::new("profile").long("profile").value_name("PROFIL").value_parser(
                    clap::builder::PossibleValuesParser::new(crate::templates::profiles().into_iter().map(|p| p.id)),
                ))
                .arg(Arg::new("force").long("force").action(ArgAction::SetTrue))
                .arg(Arg::new("yes").long("yes").short('y').action(ArgAction::SetTrue)),
        )
        .subcommand(
            sub("check").arg(dir()).arg(
                Arg::new("format")
                    .long("format")
                    .value_parser(["text", "json", "sarif"])
                    .default_value("text"),
            ),
        )
        .subcommand(
            sub("trace")
                .arg(dir())
                .arg(Arg::new("check").long("check").action(ArgAction::SetTrue)),
        )
        .subcommand(
            sub("graph")
                .arg(dir())
                .arg(
                    Arg::new("format")
                        .long("format")
                        .value_parser(["mermaid", "json"])
                        .default_value("mermaid"),
                )
                .arg(
                    Arg::new("output")
                        .long("output")
                        .short('o')
                        .value_parser(clap::value_parser!(PathBuf)),
                ),
        )
        .subcommand(
            sub("add")
                .arg(Arg::new("type").value_name("TYPE").required(true))
                .arg(Arg::new("title").value_name("TITRE").required(true))
                .arg(dir())
                .arg(Arg::new("dry-run").long("dry-run").action(ArgAction::SetTrue)),
        )
        .subcommand(
            sub("status").arg(dir()).arg(
                Arg::new("format")
                    .long("format")
                    .value_parser(["text", "json"])
                    .default_value("text"),
            ),
        )
        .subcommand(
            sub("validate")
                .arg(Arg::new("layer").value_name("COUCHE").required(true))
                .arg(dir())
                .arg(
                    Arg::new("to")
                        .long("to")
                        .value_parser(["draft", "review", "validated"])
                        .default_value("validated"),
                )
                .arg(Arg::new("force").long("force").action(ArgAction::SetTrue)),
        )
        .subcommand(
            sub("export")
                .arg(dir())
                .arg(
                    Arg::new("output")
                        .long("output")
                        .short('o')
                        .value_parser(clap::value_parser!(PathBuf)),
                )
                .arg(
                    Arg::new("pdf")
                        .long("pdf")
                        .value_name("FICHIER")
                        .num_args(0..=1)
                        .require_equals(true)
                        .value_parser(clap::value_parser!(PathBuf)),
                )
                .arg(Arg::new("plantuml-server").long("plantuml-server").value_name("URL")),
        )
        .subcommand(
            sub("serve")
                .arg(dir())
                .arg(
                    Arg::new("port")
                        .long("port")
                        .short('p')
                        .value_parser(clap::value_parser!(u16))
                        .default_value("4000"),
                )
                .arg(Arg::new("open").long("open").action(ArgAction::SetTrue))
                .arg(Arg::new("plantuml-server").long("plantuml-server").value_name("URL")),
        )
        .subcommand(Command::new("help"))
        .subcommand(Command::new("version"))
}

/// Whether a command writes machine-readable output on stdout, which must
/// not be preceded by the banner.
fn machine_output(matches: &ArgMatches) -> bool {
    match matches.subcommand() {
        Some(("check" | "status", m)) => m.get_one::<String>("format").is_some_and(|f| f != "text"),
        Some(("graph", m)) => m.get_one::<PathBuf>("output").is_none(),
        _ => false,
    }
}

/// Runs the command line and returns the process exit code.
pub fn run<I, T>(args: I, out: &mut dyn Write) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cat = catalog(Lang::default());
    let p = Painter;
    let parsed = command().try_get_matches_from(args);
    if !parsed.as_ref().is_ok_and(machine_output) {
        // Output errors (closed pipe…) are not worth a crash: ignore them.
        let _ = writeln!(out, "{}", banner(cat));
    }
    match parsed {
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
        Some(("trace", m)) => trace::run(m, cat, out),
        Some(("graph", m)) => graph::run(m, cat, out),
        Some(("add", m)) => add::run(m, cat, out),
        Some(("export", m)) => export::run(m, cat, out),
        Some(("serve", m)) => serve::run(m, cat, out),
        Some(("status", m)) => status::run(m, cat, out),
        Some(("validate", m)) => validate::run(m, cat, out),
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
