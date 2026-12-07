pub mod icon;
pub mod privilege;
pub mod scanner;
pub mod tray;

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

use core_engine::disabler::CREATE_NO_WINDOW;
use core_engine::{
    disabler, guard_task, storage, BackupRecord, BlacklistEntry, GuardRunReport, GuardStatus,
    ScanMode, ScanSummary, StartupItem, TrayAppItem,
};

fn resolve_guard_exe_path() -> Option<PathBuf> {
    if let Ok(current) = std::env::current_exe() {
        if let Some(dir) = current.parent() {
            let candidates = [
                dir.join("CleanerGuard.exe"),
                dir.join("binaries").join("CleanerGuard.exe"),
                dir.join("CleanerGuard-x86_64-pc-windows-msvc.exe"),
                dir.join("CleanerGuard-aarch64-pc-windows-msvc.exe"),
            ];
            for cand in candidates {
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target_triple_bin = if cfg!(target_arch = "aarch64") {
        "CleanerGuard-aarch64-pc-windows-msvc.exe"
    } else {
        "CleanerGuard-x86_64-pc-windows-msvc.exe"
    };

    let dev_candidates = [
        manifest_dir
            .join("..")
            .join("target")
            .join("release")
            .join("CleanerGuard.exe"),
        manifest_dir
            .join("..")
            .join("target")
            .join("debug")
            .join("CleanerGuard.exe"),
        manifest_dir.join("binaries").join(target_triple_bin),
    ];

    dev_candidates.into_iter().find(|p| p.is_file())
}

#[tauri::command]
async fn scan_startup_items(
    app: tauri::AppHandle,
    mode: Option<ScanMode>,
) -> Result<ScanSummary, String> {
    scanner::scan_with_sidecar(&app, mode.unwrap_or(ScanMode::Fast)).await
}

#[tauri::command]
async fn toggle_startup_item(item: StartupItem, enable: bool) -> Result<BackupRecord, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_dir = storage::resolve_data_dir(None);
        if enable {
            disabler::restore_item(&item, &data_dir).map_err(|e| e.to_string())
        } else {
            disabler::disable_item(&item, &data_dir, "手动禁用").map_err(|e| e.to_string())
        }
    })
    .await
    .map_err(|e| format!("后台任务异常: {e}"))?
}

#[tauri::command]
async fn get_undo_history() -> Vec<BackupRecord> {
    let data_dir = storage::resolve_data_dir(None);
    storage::load_undo_history(&data_dir)
}

#[tauri::command]
async fn undo_backup_record(record_id: String) -> Result<Vec<BackupRecord>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_dir = storage::resolve_data_dir(None);
        disabler::undo_record(&record_id, &data_dir).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("后台任务异常: {e}"))?
}

#[tauri::command]
async fn clear_undo_history() -> Result<(), String> {
    let data_dir = storage::resolve_data_dir(None);
    storage::clear_undo_history(&data_dir).map_err(|e| e.to_string())
}

#[tauri::command]
async fn toggle_blacklist_item(
    item: StartupItem,
    pinned: bool,
) -> Result<Vec<BlacklistEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_dir = storage::resolve_data_dir(None);
        if pinned {
            let entry = BlacklistEntry {
                item_id: item.id.clone(),
                name: item.name.clone(),
                category: item.category,
                entry_location: item.entry_location.clone(),
                image_path: item.image_path.clone(),
                publisher: item.publisher.clone(),
                added_at_unix: storage::now_unix_secs(),
            };
            storage::add_to_blacklist(&data_dir, entry).map_err(|e| e.to_string())
        } else {
            storage::remove_from_blacklist(&data_dir, &item.id).map_err(|e| e.to_string())
        }
    })
    .await
    .map_err(|e| format!("后台任务异常: {e}"))?
}

#[tauri::command]
async fn get_blacklist() -> Vec<BlacklistEntry> {
    let data_dir = storage::resolve_data_dir(None);
    storage::load_blacklist(&data_dir)
}

#[tauri::command]
async fn get_guard_status() -> GuardStatus {
    tauri::async_runtime::spawn_blocking(|| {
        let data_dir = storage::resolve_data_dir(None);
        let guard_exe = resolve_guard_exe_path().map(|p| p.to_string_lossy().to_string());
        guard_task::get_guard_status(&data_dir, guard_exe)
    })
    .await
    .unwrap_or_else(|_| GuardStatus {
        task_registered: false,
        blacklist_count: 0,
        last_run: None,
        guard_exe_path: None,
        data_dir: storage::resolve_data_dir(None)
            .to_string_lossy()
            .to_string(),
    })
}

#[tauri::command]
async fn set_guard_enabled(enabled: bool) -> Result<GuardStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_dir = storage::resolve_data_dir(None);
        let guard_exe = resolve_guard_exe_path();
        if enabled {
            let exe_path = guard_exe
                .as_deref()
                .ok_or_else(|| "未找到 CleanerGuard.exe，请先完成构建".to_string())?;
            guard_task::register_guard_task(exe_path, &data_dir).map_err(|e| e.to_string())?;
        } else {
            guard_task::unregister_guard_task().map_err(|e| e.to_string())?;
        }
        Ok(guard_task::get_guard_status(
            &data_dir,
            guard_exe.map(|p| p.to_string_lossy().to_string()),
        ))
    })
    .await
    .map_err(|e| format!("后台任务异常: {e}"))?
}

#[tauri::command]
async fn run_guard_now() -> Result<GuardRunReport, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let data_dir = storage::resolve_data_dir(None);
        if let Some(exe_path) = resolve_guard_exe_path() {
            let dir_arg = data_dir.to_string_lossy().to_string();
            let output = Command::new(&exe_path)
                .args(["--data-dir", &dir_arg])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| format!("启动 CleanerGuard.exe 失败: {e}"))?;
            if !output.status.success() {
                return Err(format!(
                    "CleanerGuard.exe 异常退出: {:?}",
                    output.status.code()
                ));
            }
            if let Some(report) = storage::load_guard_log(&data_dir) {
                return Ok(report);
            }
        }
        Ok(guard_task::run_guard_cycle(&data_dir))
    })
    .await
    .map_err(|e| format!("后台任务异常: {e}"))?
}

#[tauri::command]
fn get_privilege_status() -> bool {
    privilege::is_elevated()
}

#[tauri::command]
fn relaunch_as_admin() -> Result<(), String> {
    privilege::relaunch_as_admin()
}

#[tauri::command]
fn reveal_in_explorer(path: String) -> Result<(), String> {
    privilege::reveal_in_explorer(&path)
}

#[tauri::command]
async fn get_live_tray_apps(
    startup_items: Option<Vec<StartupItem>>,
) -> Result<Vec<TrayAppItem>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let items = startup_items.unwrap_or_else(scanner::scan_uwp_startup_items);
        tray::scan_live_tray_apps(&items)
    })
    .await
    .map_err(|e| format!("后台任务异常: {e}"))
}

#[tauri::command]
async fn terminate_tray_process(exe_path: String) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || tray::terminate_process_by_path(&exe_path))
        .await
        .map_err(|e| format!("后台任务异常: {e}"))?
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            scan_startup_items,
            toggle_startup_item,
            get_undo_history,
            undo_backup_record,
            clear_undo_history,
            toggle_blacklist_item,
            get_blacklist,
            get_guard_status,
            set_guard_enabled,
            run_guard_now,
            get_privilege_status,
            relaunch_as_admin,
            reveal_in_explorer,
            get_live_tray_apps,
            terminate_tray_process,
        ])
        .run(tauri::generate_context!())
        .expect("error while running StartupCleaner");
}
