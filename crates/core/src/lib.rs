pub mod client;
pub mod engine;
pub mod paths;
pub mod protocol;
pub mod store;

pub use protocol::*;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn now() -> chrono::DateTime<chrono::Utc> {
    chrono::Utc::now()
}
