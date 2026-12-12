//! `cyanoplan lsp`: language server on stdin and stdout.

use crate::i18n::{Lang, catalog};
use crate::lsp::{Server, run as serve};

/// Serves until the editor sends `exit` or closes stdin.
pub fn run() -> u8 {
    let mut server = Server::new(catalog(Lang::default()));
    match serve(&mut server, std::io::stdin().lock(), std::io::stdout().lock()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("cyanoplan lsp: {e}");
            1
        }
    }
}
