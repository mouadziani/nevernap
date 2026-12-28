use crate::protocol::{Error, Settings};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;

pub struct Store {
    db: Connection,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    pub id: String,
    pub original: String,
}

type Result<T> = std::result::Result<T, Error>;

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            crate::paths::create_private_dir(dir).map_err(Error::internal)?;
        }
        match Self::init(path) {
            Ok(store) => Ok(store),
            Err(rusqlite::Error::SqliteFailure(e, _)) if matches!(e.code, rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt) => {
                std::fs::rename(path, path.with_extension("db.damaged")).map_err(Error::internal)?;
                Self::init(path).map_err(Error::internal)
            }
            Err(e) => Err(Error::internal(e)),
        }
    }

    fn init(path: &Path) -> rusqlite::Result<Self> {
        let db = Connection::open(path)?;
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        db.execute_batch(
            "PRAGMA synchronous = FULL;
             CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS sessions (id TEXT PRIMARY KEY, boot_id TEXT NOT NULL, data TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS recovery_operations (
               id TEXT PRIMARY KEY, platform TEXT NOT NULL, operation_type TEXT NOT NULL, original_value TEXT NOT NULL,
               applied_value TEXT NOT NULL, status TEXT NOT NULL, boot_id TEXT NOT NULL, created_at TEXT NOT NULL, restored_at TEXT);",
        )?;
        let health: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
        if health != "ok" {
            return Err(rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CORRUPT), Some(health)));
        }
        Ok(Self { db })
    }

    pub fn settings(&self) -> Result<Settings> {
        let mut query = self.db.prepare("SELECT key, value FROM settings").map_err(Error::internal)?;
        let rows = query.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map_err(Error::internal)?;
        let mut values = serde_json::to_value(Settings::default()).map_err(Error::internal)?;
        for row in rows {
            let (key, value) = row.map_err(Error::internal)?;
            if let (Some(slot), Ok(value)) = (values.get_mut(&key), serde_json::from_str(&value)) {
                let previous = std::mem::replace(slot, value);
                if serde_json::from_value::<Settings>(values.clone()).is_err() {
                    values[&key] = previous;
                }
            }
        }
        serde_json::from_value(values).map_err(Error::internal)
    }

    pub fn save_settings(&mut self, settings: &Settings) -> Result<()> {
        let values = serde_json::to_value(settings).map_err(Error::internal)?;
        let tx = self.db.transaction().map_err(Error::internal)?;
        for (key, value) in values.as_object().into_iter().flatten() {
            tx.execute(
                "INSERT INTO settings VALUES (?1, ?2, ?3) ON CONFLICT(key) DO UPDATE SET value = ?2, updated_at = ?3 WHERE value <> ?2",
                params![key, value.to_string(), Utc::now().to_rfc3339()],
            )
            .map_err(Error::internal)?;
        }
        tx.commit().map_err(Error::internal)
    }

    pub fn fact(&self, key: &str) -> Result<Option<String>> {
        self.db.query_row("SELECT value FROM settings WHERE key = ?1", [format!("fact.{key}")], |r| r.get(0)).optional().map_err(Error::internal)
    }

    pub fn set_fact(&self, key: &str, value: &str) -> Result<()> {
        self.db
            .execute("INSERT OR REPLACE INTO settings VALUES (?1, ?2, ?3)", params![format!("fact.{key}"), value, Utc::now().to_rfc3339()])
            .map(drop)
            .map_err(Error::internal)
    }

    pub fn save_sessions<'a>(&mut self, boot_id: &str, sessions: impl Iterator<Item = (&'a str, String)>) -> Result<()> {
        let tx = self.db.transaction().map_err(Error::internal)?;
        tx.execute("DELETE FROM sessions", []).map_err(Error::internal)?;
        for (id, data) in sessions {
            tx.execute("INSERT INTO sessions VALUES (?1, ?2, ?3)", params![id, boot_id, data]).map_err(Error::internal)?;
        }
        tx.commit().map_err(Error::internal)
    }

    pub fn sessions(&self, boot_id: &str) -> Result<Vec<String>> {
        let mut query = self.db.prepare("SELECT data FROM sessions WHERE boot_id = ?1").map_err(Error::internal)?;
        let rows = query.query_map([boot_id], |r| r.get(0)).map_err(Error::internal)?;
        rows.collect::<rusqlite::Result<_>>().map_err(Error::internal)
    }

    pub fn begin_operation(&self, platform: &str, boot_id: &str, original: &str, applied: &str) -> Result<()> {
        self.db
            .execute(
                "INSERT INTO recovery_operations VALUES (?1, ?2, 'lid_close_action', ?3, ?4, 'applied', ?5, ?6, NULL)",
                params![uuid::Uuid::new_v4().to_string(), platform, original, applied, boot_id, Utc::now().to_rfc3339()],
            )
            .map(drop)
            .map_err(Error::internal)
    }

    pub fn pending_operations(&self) -> Result<Vec<Operation>> {
        let mut query =
            self.db.prepare("SELECT id, original_value FROM recovery_operations WHERE status <> 'restored' ORDER BY rowid DESC").map_err(Error::internal)?;
        let rows = query.query_map([], |r| Ok(Operation { id: r.get(0)?, original: r.get(1)? })).map_err(Error::internal)?;
        rows.collect::<rusqlite::Result<_>>().map_err(Error::internal)
    }

    pub fn finish_operation(&self, id: &str, restored: bool) -> Result<()> {
        let now = restored.then(|| Utc::now().to_rfc3339());
        self.db
            .execute(
                "UPDATE recovery_operations SET status = ?2, restored_at = ?3 WHERE id = ?1",
                params![id, if restored { "restored" } else { "failed" }, now],
            )
            .map_err(Error::internal)?;
        self.db
            .execute(
                "DELETE FROM recovery_operations WHERE status = 'restored' AND rowid NOT IN (SELECT rowid FROM recovery_operations ORDER BY rowid DESC LIMIT 50)",
                [],
            )
            .map(drop)
            .map_err(Error::internal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("ns-{}", uuid::Uuid::new_v4())).join("test.db")
    }

    #[test]
    fn settings_survive_reopening_and_unknown_or_bad_rows() {
        let path = temp();
        let mut store = Store::open(&path).unwrap();
        let settings = Settings { battery_threshold: 35, theme: "dark".into(), ..Default::default() };
        store.save_settings(&settings).unwrap();
        store.set_fact("lid", "yes").unwrap();
        store.db.execute("INSERT INTO settings VALUES ('future_key', '1', '')", []).unwrap();
        store.db.execute("UPDATE settings SET value = '\"broken\"' WHERE key = 'allow_battery'", []).unwrap();
        drop(store);
        let store = Store::open(&path).unwrap();
        assert_eq!(store.settings().unwrap(), settings);
        assert_eq!(store.fact("lid").unwrap().as_deref(), Some("yes"));
    }

    #[test]
    fn a_damaged_database_is_set_aside() {
        let path = temp();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, vec![b'x'; 4096]).unwrap();
        assert_eq!(Store::open(&path).unwrap().settings().unwrap(), Settings::default());
        assert!(path.with_extension("db.damaged").exists());
    }

    #[test]
    fn damage_behind_an_intact_header_is_noticed() {
        let path = temp();
        Store::open(&path).unwrap().save_settings(&Settings { battery_threshold: 40, ..Default::default() }).unwrap();
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[4096..].fill(b'x');
        std::fs::write(&path, bytes).unwrap();
        assert_eq!(Store::open(&path).unwrap().settings().unwrap(), Settings::default());
        assert!(path.with_extension("db.damaged").exists());
    }

    #[test]
    fn journal_unwinds_newest_first_and_keeps_failures() {
        let store = Store::open(&temp()).unwrap();
        store.begin_operation("test", "b", "1", "0").unwrap();
        store.begin_operation("test", "b", "2", "0").unwrap();
        let pending = store.pending_operations().unwrap();
        assert_eq!(pending.iter().map(|o| o.original.as_str()).collect::<Vec<_>>(), ["2", "1"]);
        store.finish_operation(&pending[0].id, true).unwrap();
        store.finish_operation(&pending[1].id, false).unwrap();
        assert_eq!(store.pending_operations().unwrap(), [pending[1].clone()]);
    }
}
