use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::Serialize;
use thiserror::Error;

use crate::models::{BackupRecord, BlacklistEntry, GuardRunReport};

const UNDO_HISTORY_FILE: &str = "undo_history.json";
const BLACKLIST_FILE: &str = "blacklist.json";
const GUARD_LOG_FILE: &str = "guard_log.json";
const MAX_UNDO_HISTORY: usize = 500;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Resolves `%LOCALAPPDATA%\StartupCleaner` unless an explicit `--data-dir` override is provided.
pub fn resolve_data_dir(override_dir: Option<&Path>) -> PathBuf {
    if let Some(dir) = override_dir {
        return dir.to_path_buf();
    }
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        if !local_app_data.trim().is_empty() {
            return PathBuf::from(local_app_data).join("StartupCleaner");
        }
    }
    std::env::temp_dir().join("StartupCleaner")
}

fn read_json_or_default<T: DeserializeOwned + Default>(path: &Path) -> T {
    let Ok(bytes) = fs::read(path) else {
        return T::default();
    };
    serde_json::from_slice(&bytes).unwrap_or_default()
}

fn write_json_atomic<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), StorageError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let payload = serde_json::to_vec_pretty(value)?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, &payload)?;
    if fs::rename(&tmp_path, path).is_err() {
        if path.exists() {
            let _ = fs::remove_file(path);
        }
        if fs::rename(&tmp_path, path).is_err() {
            fs::write(path, &payload)?;
            let _ = fs::remove_file(&tmp_path);
        }
    }
    Ok(())
}

pub fn load_undo_history(dir: &Path) -> Vec<BackupRecord> {
    read_json_or_default(&dir.join(UNDO_HISTORY_FILE))
}

pub fn save_undo_history(dir: &Path, records: &[BackupRecord]) -> Result<(), StorageError> {
    write_json_atomic(&dir.join(UNDO_HISTORY_FILE), records)
}

pub fn append_undo_record(
    dir: &Path,
    record: BackupRecord,
) -> Result<Vec<BackupRecord>, StorageError> {
    let mut records = load_undo_history(dir);
    records.insert(0, record);
    if records.len() > MAX_UNDO_HISTORY {
        records.truncate(MAX_UNDO_HISTORY);
    }
    save_undo_history(dir, &records)?;
    Ok(records)
}

pub fn mark_record_reverted(
    dir: &Path,
    record_id: &str,
) -> Result<Vec<BackupRecord>, StorageError> {
    let mut records = load_undo_history(dir);
    for rec in &mut records {
        if rec.record_id == record_id {
            rec.reverted = true;
        }
    }
    save_undo_history(dir, &records)?;
    Ok(records)
}

pub fn clear_undo_history(dir: &Path) -> Result<(), StorageError> {
    save_undo_history(dir, &[])
}

pub fn load_blacklist(dir: &Path) -> Vec<BlacklistEntry> {
    read_json_or_default(&dir.join(BLACKLIST_FILE))
}

pub fn save_blacklist(dir: &Path, entries: &[BlacklistEntry]) -> Result<(), StorageError> {
    write_json_atomic(&dir.join(BLACKLIST_FILE), entries)
}

pub fn add_to_blacklist(
    dir: &Path,
    entry: BlacklistEntry,
) -> Result<Vec<BlacklistEntry>, StorageError> {
    let mut entries = load_blacklist(dir);
    if !entries.iter().any(|e| e.item_id == entry.item_id) {
        entries.insert(0, entry);
        save_blacklist(dir, &entries)?;
    }
    Ok(entries)
}

pub fn remove_from_blacklist(
    dir: &Path,
    item_id: &str,
) -> Result<Vec<BlacklistEntry>, StorageError> {
    let mut entries = load_blacklist(dir);
    entries.retain(|e| e.item_id != item_id);
    save_blacklist(dir, &entries)?;
    Ok(entries)
}

pub fn load_guard_log(dir: &Path) -> Option<GuardRunReport> {
    let bytes = fs::read(dir.join(GUARD_LOG_FILE)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn save_guard_log(dir: &Path, report: &GuardRunReport) -> Result<(), StorageError> {
    write_json_atomic(&dir.join(GUARD_LOG_FILE), report)
}
