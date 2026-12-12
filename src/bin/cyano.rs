//! `cyano`: the short form of `cyanoplan`, with the same commands.

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut out = anstream::stdout().lock();
    let code = cyanoplan::cli::run(std::env::args_os(), &mut out);
    ExitCode::from(code)
}
