//! `cyanoplan mcp [dossier]`: MCP server on stdin and stdout.

use clap::ArgMatches;

use super::target_dir;
use crate::i18n::{Lang, catalog};
use crate::mcp::{Server, serve};

/// Serves until stdin ends. Writes only to stdout (JSON-RPC) and, on a
/// failure, one line to stderr.
pub fn run(m: &ArgMatches) -> u8 {
    let mut server = Server::new(&target_dir(m), catalog(Lang::default()));
    let stdin = std::io::stdin().lock();
    let stdout = std::io::stdout().lock();
    match serve(&mut server, stdin, stdout) {
        Ok(()) => 0,
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => 0,
        Err(e) => {
            eprintln!("cyanoplan mcp: {e}");
            1
        }
    }
}
