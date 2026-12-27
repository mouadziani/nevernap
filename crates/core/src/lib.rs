//! Platform-independent NeverSnap logic: the wire protocol, the session engine,
//! persistence and the client used by the CLI, the MCP server and the desktop app.

pub mod client;
pub mod engine;
pub mod paths;
pub mod protocol;
pub mod store;

pub use protocol::*;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
