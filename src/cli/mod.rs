//! Command line: argument parsing and dispatch.

mod add;
mod check;
mod export;
mod graph;
mod guard;
mod init;
mod lsp;
mod mcp;
mod serve;
mod status;
pub mod style;

pub(crate) use status::to_json as status_json;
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
        .subcommand(
            sub("guard")
                .arg(dir())
                .arg(Arg::new("since").long("since").value_name("REF"))
                .arg(Arg::new("install-hook").long("install-hook").action(ArgAction::SetTrue))
                .arg(Arg::new("force").long("force").action(ArgAction::SetTrue)),
        )
        .subcommand(sub("mcp").arg(dir()))
        .subcommand(sub("lsp").arg(Arg::new("stdio").long("stdio").action(ArgAction::SetTrue)))
        .subcommand(Command::new("help").arg(Arg::new("topic").value_name("COMMANDE")))
        .subcommand(Command::new("version"))
}

/// Whether a command writes machine-readable output on stdout, which must
/// not be preceded by the banner.
fn machine_output(matches: &ArgMatches) -> bool {
    match matches.subcommand() {
        Some(("check" | "status", m)) => m.get_one::<String>("format").is_some_and(|f| f != "text"),
        Some(("graph", m)) => m.get_one::<PathBuf>("output").is_none(),
        Some(("mcp" | "lsp", _)) => true,
        _ => false,
    }
}

/// Runs the command line and returns the process exit code.
pub fn run<I, T>(args: I, out: &mut dyn Write) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    let stem = args
        .first()
        .and_then(|a| std::path::Path::new(a).file_stem())
        .and_then(|s| s.to_str());
    if stem == Some("cyano") {
        crate::i18n::set_program("cyano");
    }
    let cat = catalog(Lang::default());
    let p = Painter;
    if let Some(topic) = help_request(&args) {
        let _ = writeln!(out, "{}", banner(cat));
        return command_help(&topic, cat, out);
    }
    let parsed = command().try_get_matches_from(args);
    if !parsed.as_ref().is_ok_and(machine_output) {
        // Output errors (closed pipe…) are not worth a crash: ignore them.
        let _ = writeln!(out, "{}", banner(cat));
    }
    match parsed {
        Ok(matches) => dispatch(&matches, cat, out),
        Err(err) => {
            let _ = writeln!(out, "{}\n", p.red(&format!("  {}", argument_error(&err, cat))));
            let _ = writeln!(out, "{}", help(cat));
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
        Some(("mcp", m)) => mcp::run(m),
        Some(("lsp", _)) => lsp::run(),
        Some(("guard", m)) => guard::run(m, cat, out),
        Some(("status", m)) => status::run(m, cat, out),
        Some(("validate", m)) => validate::run(m, cat, out),
        Some(("version", _)) => 0,
        Some(("help", m)) => match m.get_one::<String>("topic") {
            Some(topic) => command_help(topic, cat, out),
            None => {
                let _ = writeln!(out, "{}", help(cat));
                0
            }
        },
        Some((other, _)) => {
            let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.unknown_command(other))));
            let _ = writeln!(out, "{}", help(cat));
            1
        }
        None if matches.get_flag("version") => 0,
        None => {
            let _ = writeln!(out, "{}", help(cat));
            0
        }
    }
}

/// The usage text, with the commands under the name the user typed.
fn help(cat: &dyn Catalog) -> String {
    let text = format!("{}\n{}", cat.help(), cat.help_more());
    with_program(&text)
}

/// Commands written `cyanoplan …` in a help text, under the name the user typed.
fn with_program(text: &str) -> String {
    let p = crate::i18n::program();
    text.replace("    cyanoplan ", &format!("    {p} "))
        .replace("  cyanoplan ", &format!("  {p} "))
        .replace("cyanoplan <commande>", &format!("{p} <commande>"))
        .replace("cyanoplan help <commande>", &format!("{p} help <commande>"))
}

/// `cyanoplan <commande> … --help`: the command whose help is asked, read
/// before parsing so that missing required arguments do not get in the way.
fn help_request(args: &[OsString]) -> Option<String> {
    let words: Vec<&str> = args
        .iter()
        .skip(1)
        .map_while(|a| a.to_str())
        .take_while(|a| *a != "--")
        .collect();
    let command = words.first()?;
    if command.starts_with('-') || *command == "help" {
        return None;
    }
    words[1..]
        .iter()
        .any(|w| *w == "--help" || *w == "-h")
        .then(|| (*command).to_string())
}

/// Prints the detailed help of a command; an unknown one gets the usage.
fn command_help(topic: &str, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    match cat.command_help(topic) {
        Some(text) => {
            let _ = writeln!(out, "{}", with_program(text));
            0
        }
        None => {
            let _ = writeln!(out, "{}\n", Painter.red(&format!("  {}", cat.unknown_command(topic))));
            let _ = writeln!(out, "{}", help(cat));
            1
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_a_detailed_help() {
        let cat = catalog(Lang::default());
        for sub in command().get_subcommands() {
            let name = sub.get_name();
            if name == "help" || name == "version" {
                continue;
            }
            let text = cat.command_help(name).unwrap_or_else(|| panic!("no help for {name}"));
            assert!(text.starts_with(&format!("  cyanoplan {name}")), "{name}");
            assert!(text.contains("Exemple"), "{name}");
        }
    }

    #[test]
    fn help_is_asked_before_parsing() {
        let args = |v: &[&str]| v.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(help_request(&args(&["cyano", "add", "--help"])).as_deref(), Some("add"));
        assert_eq!(
            help_request(&args(&["cyano", "validate", "02", "-h"])).as_deref(),
            Some("validate")
        );
        assert_eq!(help_request(&args(&["cyano", "--help"])), None);
        assert_eq!(help_request(&args(&["cyano", "check"])), None);
        assert_eq!(help_request(&args(&["cyano", "add", "rg", "--", "-h"])), None);
    }
}
