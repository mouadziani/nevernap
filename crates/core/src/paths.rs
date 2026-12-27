use std::path::PathBuf;

/// Data directory. `NEVERSNAP_HOME` overrides it, which isolates tests from a real installation.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("NEVERSNAP_HOME") {
        return dir.into();
    }
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/NeverSnap")
    } else if cfg!(windows) {
        PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("NeverSnap")
    } else {
        std::env::var_os("XDG_DATA_HOME").map_or_else(|| home.join(".local/share"), PathBuf::from).join("neversnap")
    }
}

pub fn database() -> PathBuf {
    data_dir().join("neversnap.db")
}

/// Unix socket path, or named pipe path on Windows.
pub fn endpoint() -> PathBuf {
    #[cfg(windows)]
    {
        // The data directory is per user, so its FNV-1a hash gives a per-user pipe name.
        let hash = data_dir().to_string_lossy().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
        PathBuf::from(format!(r"\\.\pipe\neversnap-{hash:016x}"))
    }
    #[cfg(unix)]
    {
        if cfg!(target_os = "linux")
            && std::env::var_os("NEVERSNAP_HOME").is_none()
            && let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR")
        {
            return PathBuf::from(dir).join("neversnap/daemon.sock");
        }
        data_dir().join("daemon.sock")
    }
}

/// Creates a directory only the current user can enter.
pub fn create_private_dir(dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}
