use nevernap_core::{ErrorCode, client::Connection};
use std::path::Path;

#[test]
fn a_missing_service_is_explained() {
    let home = std::env::temp_dir().join(format!("nevernap-missing-{}", std::process::id()));
    unsafe { std::env::set_var("NEVERNAP_HOME", &home) };
    let error = Connection::open_or_start(Path::new("/nowhere/nevernap")).err().unwrap();
    assert_eq!(error.code, ErrorCode::DaemonUnavailable);
    assert!(error.message.contains("install it again"));
}
