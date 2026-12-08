//! Cyanoplan — The Software Design Blueprint Framework.
//!
//! The library holds everything the `cyanoplan` binary does, so that other
//! front ends (MCP server, editor extension) can reuse it.

pub mod checks;
pub mod cli;
pub mod core;
pub mod i18n;
pub mod templates;

/// Version of the crate, shown in the banner.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
