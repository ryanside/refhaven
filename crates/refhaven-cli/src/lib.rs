//! `refhaven`, the command line and MCP server for a Refhaven library.

pub mod actions;
mod cli;
mod error;
pub mod mcp;
pub mod view;

pub use cli::run_cli;
pub use error::Error;
