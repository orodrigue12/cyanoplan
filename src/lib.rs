//! Cyanoplan — The Software Design Blueprint Framework.
//!
//! The library holds everything the `cyanoplan` binary does, so that other
//! front ends (MCP server, editor extension) can reuse it.

pub mod add;
pub mod checks;
pub mod cli;
pub mod core;
pub mod export;
pub mod extract;
pub mod guard;
pub mod i18n;
pub mod lsp;
pub mod mcp;
pub mod model;
pub mod site;
pub mod status;
pub mod templates;
pub mod trace;

/// Version of the crate, shown in the banner.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
