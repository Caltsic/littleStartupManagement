use std::fs;
use std::io::ErrorKind;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use thiserror::Error;
use windows::core::PCWSTR;
use windows::Win32::Globalization::{
    MultiByteToWideChar, CP_ACP, CP_OEMCP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS,
};
use windows::Win32::Storage::FileSystem::{SetFileAttributesW, FILE_ATTRIBUTE_HIDDEN};
use winreg::enums::{RegType, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
use winreg::{RegKey, RegValue};

use crate::models::{
    BackupRecord, BlacklistEntry, CleanupAdvice, DisableAction, RestorePayload, RiskLevel,
    StartupCategory, StartupItem,
};
use crate::storage::{self, now_unix_secs, StorageError};

pub const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Error)]
pub enum DisablerError {
    #[error("ACCESS_DENIED: 需要管理员权限才能修改此系统级启动项 ({0})")]
    AccessDenied(String),
    #[error("安全保护：禁止禁用系统关键组件 ({0})")]
    ProtectedItem(String),
    #[error("暂不支持修改该位置 ({0})")]
    UnsupportedLocation(String),
    #[error("未找到目标启动项或备份记录 ({0})")]
    NotFound(String),
    #[error("系统命令执行失败: {0}")]
    CommandFailed(String),
    #[error("持久化存储失败: {0}")]
    Storage(#[from] StorageError),
    #[error("I/O 错误: {0}")]
    Io(#[from] std::io::Error),
}

fn map_io_error(err: std::io::Error, context: &str) -> DisablerError {
    if err.kind() == ErrorKind::PermissionDenied || err.raw_os_error() == Some(5) {
        DisablerError::AccessDenied(format!("{context}: {err}"))
    } else if err.kind() == ErrorKind::NotFound || err.raw_os_error() == Some(2) {
        DisablerError::NotFound(format!("{context}: {err}"))
    } else {
        DisablerError::Io(err)
    }
}

fn reg_type_to_u32(rt: RegType) -> u32 {
    match rt {
        RegType::REG_NONE => 0,
        RegType::REG_SZ => 1,
        RegType::REG_EXPAND_SZ => 2,
        RegType::REG_BINARY => 3,
        RegType::REG_DWORD => 4,
        RegType::REG_DWORD_BIG_ENDIAN => 5,
        RegType::REG_LINK => 6,
        RegType::REG_MULTI_SZ => 7,
        RegType::REG_RESOURCE_LIST => 8,
        RegType::REG_FULL_RESOURCE_DESCRIPTOR => 9,
        RegType::REG_RESOURCE_REQUIREMENTS_LIST => 10,
        RegType::REG_QWORD => 11,
    }
}

fn u32_to_reg_type(code: u32) -> RegType {
    match code {
        0 => RegType::REG_NONE,
        1 => RegType::REG_SZ,
        2 => RegType::REG_EXPAND_SZ,
        3 => RegType::REG_BINARY,
        4 => RegType::REG_DWORD,
        5 => RegType::REG_DWORD_BIG_ENDIAN,
        6 => RegType::REG_LINK,
        7 => RegType::REG_MULTI_SZ,
        8 => RegType::REG_RESOURCE_LIST,
        9 => RegType::REG_FULL_RESOURCE_DESCRIPTOR,
        10 => RegType::REG_RESOURCE_REQUIREMENTS_LIST,
        11 => RegType::REG_QWORD,
        _ => RegType::REG_SZ,
    }
}

fn generate_record_id(item_id: &str) -> String {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{item_id}-{ts:x}")
}

fn open_hive_predef(hive: &str) -> Option<RegKey> {
    if hive.eq_ignore_ascii_case("HKCU") || hive.eq_ignore_ascii_case("HKEY_CURRENT_USER") {
        Some(RegKey::predef(HKEY_CURRENT_USER))
    } else if hive.eq_ignore_ascii_case("HKLM") || hive.eq_ignore_ascii_case("HKEY_LOCAL_MACHINE")
    {
        Some(RegKey::predef(HKEY_LOCAL_MACHINE))
    } else {
        None
    }
}

fn parse_registry_location(location: &str) -> Option<(String, String)> {
    let trimmed = location.trim();
    let (hive_raw, rest) = trimmed.split_once('\\')?;
    let hive = if hive_raw.eq_ignore_ascii_case("HKCU")
        || hive_raw.eq_ignore_ascii_case("HKEY_CURRENT_USER")
    {
        "HKCU".to_string()
    } else if hive_raw.eq_ignore_ascii_case("HKLM")
        || hive_raw.eq_ignore_ascii_case("HKEY_LOCAL_MACHINE")
    {
        "HKLM".to_string()
    } else {
        return None;
    };

    let subkey = rest.trim_end_matches('\\');
    let subkey = strip_suffix_ignore_ascii_case(subkey, r"\AutorunsDisabled")
        .unwrap_or(subkey)
        .to_string();

    if subkey.is_empty() {
        return None;
    }
    Some((hive, subkey))
}

fn strip_suffix_ignore_ascii_case<'a>(input: &'a str, suffix: &str) -> Option<&'a str> {
    if input.len() >= suffix.len() && input.is_char_boundary(input.len() - suffix.len()) {
        let split_at = input.len() - suffix.len();
        if input[split_at..].eq_ignore_ascii_case(suffix) {
            return Some(&input[..split_at]);
        }
    }
    None
}

fn clean_startup_folder_location(location: &str) -> PathBuf {
    let trimmed = location.trim().trim_end_matches(['\\', '/']);
    let base = strip_suffix_ignore_ascii_case(trimmed, r"\AutorunsDisabled").unwrap_or(trimmed);
    PathBuf::from(base)
}

fn set_hidden_attribute(path: &Path) {
    let wide: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let _ = SetFileAttributesW(PCWSTR(wide.as_ptr()), FILE_ATTRIBUTE_HIDDEN);
    }
}

fn find_startup_folder_file(dir: &Path, item_name: &str, image_path: &str) -> Option<PathBuf> {
    if !dir.is_dir() {
        return None;
    }

    let direct = dir.join(item_name);
    if direct.is_file() {
        return Some(direct);
    }

    let with_lnk = dir.join(format!("{item_name}.lnk"));
    if with_lnk.is_file() {
        return Some(with_lnk);
    }

    if !image_path.trim().is_empty() {
        let img = Path::new(image_path.trim());
        if img.is_file() {
            if let Some(parent) = img.parent() {
                if parent
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&dir.to_string_lossy())
                {
                    return Some(img.to_path_buf());
                }
            }
        }
    }

    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let file_name = p
            .file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default();
        let file_stem = p
            .file_stem()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default();
        if file_name.eq_ignore_ascii_case(item_name) || file_stem.eq_ignore_ascii_case(item_name) {
            return Some(p);
        }
    }

    None
}

fn startup_approved_location(hive: &str, subkey: &str) -> Option<(&'static str, &'static str)> {
    let lower = subkey.to_ascii_lowercase();
    if hive.eq_ignore_ascii_case("HKCU") && lower.ends_with(r"\currentversion\run") {
        Some((
            "HKCU",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        ))
    } else if hive.eq_ignore_ascii_case("HKLM") && lower.contains(r"wow6432node") && lower.ends_with(r"\run") {
        Some((
            "HKLM",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
        ))
    } else if hive.eq_ignore_ascii_case("HKLM") && lower.ends_with(r"\currentversion\run") {
        Some((
            "HKLM",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        ))
    } else {
        None
    }
}

fn startup_approved_folder_location(folder_path: &Path) -> Option<(&'static str, &'static str)> {
    let lower = folder_path.to_string_lossy().to_ascii_lowercase();
    if lower.contains(r"\programdata\") {
        Some((
            "HKLM",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
        ))
    } else {
        Some((
            "HKCU",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
        ))
    }
}

fn resolve_registry_value(key: &RegKey, expected_name: &str) -> Option<(String, RegValue)> {
    if let Ok(val) = key.get_raw_value(expected_name) {
        return Some((expected_name.to_string(), val));
    }
    let expected_trimmed = expected_name.trim();
    key.enum_values().flatten().find(|(actual_name, _)| {
        actual_name.trim().eq_ignore_ascii_case(expected_trimmed)
    })
}

fn is_startup_approved_disabled(hive: &str, subkey: &str, value_name: &str) -> bool {
    let Some(root) = open_hive_predef(hive) else {
        return false;
    };
    let Ok(key) = root.open_subkey_with_flags(subkey, KEY_READ) else {
        return false;
    };
    let Some((_, raw)) = resolve_registry_value(&key, value_name) else {
        return false;
    };
    raw.bytes.first().copied().is_some_and(|b| b != 0x02 && b != 0x06)
}

fn normalize_startup_approved(hive: &str, subkey: &str, value_name: &str) {
    let Some(root) = open_hive_predef(hive) else {
        return;
    };
    let Ok(key) = root.open_subkey_with_flags(subkey, KEY_READ | KEY_WRITE) else {
        return;
    };
    let Some((actual_name, mut raw)) = resolve_registry_value(&key, value_name) else {
        return;
    };
    if raw.bytes.is_empty() {
        return;
    }
    raw.bytes[0] = 0x02;
    for byte in raw.bytes.iter_mut().skip(4).take(8) {
        *byte = 0;
    }
    let _ = key.set_raw_value(&actual_name, &raw);
}

fn run_hidden_command(program: &str, args: &[&str]) -> Result<std::process::Output, DisablerError> {
    Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| map_io_error(e, program))
}

fn decode_codepage(bytes: &[u8], codepage: u32) -> Option<String> {
    if bytes.is_empty() {
        return Some(String::new());
    }
    let flags = MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0);
    let required = unsafe { MultiByteToWideChar(codepage, flags, bytes, None) };
    if required <= 0 {
        return None;
    }
    let mut wide = vec![0u16; required as usize];
    let written = unsafe { MultiByteToWideChar(codepage, flags, bytes, Some(&mut wide)) };
    if written <= 0 {
        return None;
    }
    Some(String::from_utf16_lossy(&wide[..written as usize]))
}

pub(crate) fn decode_console_bytes(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    if bytes.starts_with(&[0xFF, 0xFE]) && bytes.len() >= 2 {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    decode_codepage(bytes, CP_OEMCP)
        .or_else(|| decode_codepage(bytes, CP_ACP))
        .unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned())
}

fn command_error_from_output(program: &str, output: &std::process::Output) -> DisablerError {
    let stdout = decode_console_bytes(&output.stdout);
    let stderr = decode_console_bytes(&output.stderr);
    let combined = format!("{} {}", stdout.trim(), stderr.trim())
        .trim()
        .to_string();
    let lower = combined.to_ascii_lowercase();

    if lower.contains("access is denied")
        || lower.contains("拒绝访问")
        || output.status.code() == Some(5)
    {
        DisablerError::AccessDenied(format!("{program}: {combined}"))
    } else {
        DisablerError::CommandFailed(format!(
            "{program} exited ({:?}): {}",
            output.status.code(),
            combined
        ))
    }
}

/// Losslessly disables a startup item (Autoruns-compatible) and records backup state to `undo_history.json`.
pub fn disable_item(
    item: &StartupItem,
    data_dir: &Path,
    source: &str,
) -> Result<BackupRecord, DisablerError> {
    if !item.can_disable || item.risk_level == RiskLevel::SystemProtected {
        return Err(DisablerError::ProtectedItem(item.name.clone()));
    }

    let (original_state_label, restore_payload) = match item.category {
        StartupCategory::BootLogon => {
            if let Some((hive, subkey)) = parse_registry_location(&item.entry_location) {
                disable_registry_run(&hive, &subkey, &item.name)?
            } else {
                let dir = clean_startup_folder_location(&item.entry_location);
                if dir.is_dir() {
                    disable_startup_folder(&dir, &item.name, &item.image_path)?
                } else {
                    return Err(DisablerError::UnsupportedLocation(
                        item.entry_location.clone(),
                    ));
                }
            }
        }
        StartupCategory::ScheduledTask => disable_scheduled_task(&item.name)?,
        StartupCategory::Service => disable_windows_service(&item.name)?,
        StartupCategory::StoreApp => disable_store_app(&item.entry_location)?,
        StartupCategory::Driver | StartupCategory::Other => {
            return Err(DisablerError::ProtectedItem(item.name.clone()));
        }
    };

    let record = BackupRecord {
        record_id: generate_record_id(&item.id),
        item_id: item.id.clone(),
        name: item.name.clone(),
        category: item.category,
        category_label: item.category_label.clone(),
        entry_location: item.entry_location.clone(),
        action: DisableAction::Disable,
        original_state_label,
        restore_payload,
        timestamp_unix: now_unix_secs(),
        source: source.to_string(),
        reverted: false,
    };

    storage::append_undo_record(data_dir, record.clone())?;
    Ok(record)
}

fn disable_registry_run(
    hive: &str,
    subkey: &str,
    value_name: &str,
) -> Result<(String, RestorePayload), DisablerError> {
    let root = open_hive_predef(hive)
        .ok_or_else(|| DisablerError::UnsupportedLocation(format!(r"{hive}\{subkey}")))?;

    let parent = root
        .open_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
        .map_err(|e| map_io_error(e, &format!(r"{hive}\{subkey}")))?;

    let (actual_name, raw_val) = resolve_registry_value(&parent, value_name)
        .ok_or_else(|| DisablerError::NotFound(format!("{value_name}: 注册表键值不存在")))?;

    let disabled_subkey = format!(r"{subkey}\AutorunsDisabled");
    let (disabled_key, _) = root
        .create_subkey(&disabled_subkey)
        .map_err(|e| map_io_error(e, &disabled_subkey))?;

    disabled_key
        .set_raw_value(&actual_name, &raw_val)
        .map_err(|e| map_io_error(e, &disabled_subkey))?;

    parent
        .delete_value(&actual_name)
        .map_err(|e| map_io_error(e, &actual_name))?;

    let payload = RestorePayload::RegistryRun {
        hive: hive.to_string(),
        subkey: subkey.to_string(),
        value_name: actual_name,
        reg_type: reg_type_to_u32(raw_val.vtype),
        raw_bytes_b64: STANDARD.encode(&raw_val.bytes),
    };

    Ok(("已启用 (注册表 Run 键)".to_string(), payload))
}

fn disable_startup_folder(
    dir: &Path,
    item_name: &str,
    image_path: &str,
) -> Result<(String, RestorePayload), DisablerError> {
    let source_file = find_startup_folder_file(dir, item_name, image_path)
        .ok_or_else(|| DisablerError::NotFound(format!("{} in {}", item_name, dir.display())))?;

    let file_name = source_file
        .file_name()
        .ok_or_else(|| DisablerError::NotFound(item_name.to_string()))?
        .to_string_lossy()
        .to_string();

    let disabled_dir = dir.join("AutorunsDisabled");
    fs::create_dir_all(&disabled_dir).map_err(|e| map_io_error(e, "AutorunsDisabled"))?;
    set_hidden_attribute(&disabled_dir);

    let dest_file = disabled_dir.join(&file_name);
    if dest_file.exists() {
        let _ = fs::remove_file(&dest_file);
    }
    fs::rename(&source_file, &dest_file)
        .map_err(|e| map_io_error(e, &dest_file.to_string_lossy()))?;

    let payload = RestorePayload::StartupFolder {
        folder_path: dir.to_string_lossy().to_string(),
        file_name,
    };

    Ok(("已启用 (启动文件夹)".to_string(), payload))
}

fn disable_scheduled_task(task_name: &str) -> Result<(String, RestorePayload), DisablerError> {
    let output = run_hidden_command("schtasks.exe", &["/Change", "/TN", task_name, "/DISABLE"])?;
    if !output.status.success() {
        return Err(command_error_from_output("schtasks.exe", &output));
    }
    Ok((
        "已启用 (计划任务)".to_string(),
        RestorePayload::ScheduledTask {
            task_name: task_name.to_string(),
        },
    ))
}

fn disable_windows_service(service_name: &str) -> Result<(String, RestorePayload), DisablerError> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let svc_subkey = format!(r"SYSTEM\CurrentControlSet\Services\{service_name}");
    let (original_start, original_delayed) = if let Ok(key) = hklm.open_subkey(&svc_subkey) {
        (
            key.get_value::<u32, _>("Start").unwrap_or(2),
            key.get_value::<u32, _>("DelayedAutostart").unwrap_or(0),
        )
    } else {
        (2, 0)
    };

    let output = run_hidden_command("sc.exe", &["config", service_name, "start=", "demand"])?;
    if !output.status.success() {
        return Err(command_error_from_output("sc.exe", &output));
    }

    let orig_label = match (original_start, original_delayed) {
        (2, 1) => "自动 (延迟启动)".to_string(),
        (2, _) => "自动启动".to_string(),
        (3, _) => "手动启动".to_string(),
        _ => format!("Start={original_start}"),
    };

    Ok((
        orig_label,
        RestorePayload::WindowsService {
            service_name: service_name.to_string(),
            original_start,
            original_delayed,
        },
    ))
}

fn parse_hkcu_subkey(location: &str) -> Option<String> {
    let (hive, subkey) = location.trim().split_once('\\')?;
    if hive.eq_ignore_ascii_case("HKCU") || hive.eq_ignore_ascii_case("HKEY_CURRENT_USER") {
        Some(subkey.to_string())
    } else {
        None
    }
}

fn disable_store_app(entry_location: &str) -> Result<(String, RestorePayload), DisablerError> {
    let subkey = parse_hkcu_subkey(entry_location)
        .ok_or_else(|| DisablerError::UnsupportedLocation(entry_location.to_string()))?;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(&subkey, KEY_READ | KEY_WRITE)
        .map_err(|e| map_io_error(e, &subkey))?;

    let original_state: u32 = key.get_value("State").unwrap_or(2);
    key.set_value("State", &1u32)
        .map_err(|e| map_io_error(e, "State"))?;

    Ok((
        format!("已启用 (商店应用 State={original_state})"),
        RestorePayload::StoreApp {
            subkey,
            original_state,
        },
    ))
}

/// Restores a disabled startup item back to active state (reusing original backup state when available).
pub fn restore_item(item: &StartupItem, data_dir: &Path) -> Result<BackupRecord, DisablerError> {
    // Prefer exact original RestorePayload from an un-reverted disable record
    let history = storage::load_undo_history(data_dir);
    if let Some(prev) = history
        .iter()
        .find(|r| r.item_id == item.id && !r.reverted && r.action == DisableAction::Disable)
    {
        execute_restore_payload(&prev.restore_payload)?;
        let _ = storage::mark_record_reverted(data_dir, &prev.record_id);

        let record = BackupRecord {
            record_id: generate_record_id(&item.id),
            item_id: item.id.clone(),
            name: item.name.clone(),
            category: item.category,
            category_label: item.category_label.clone(),
            entry_location: item.entry_location.clone(),
            action: DisableAction::Restore,
            original_state_label: "已禁用".to_string(),
            restore_payload: prev.restore_payload.clone(),
            timestamp_unix: now_unix_secs(),
            source: "手动恢复".to_string(),
            reverted: false,
        };
        storage::append_undo_record(data_dir, record.clone())?;
        return Ok(record);
    }

    let payload = match item.category {
        StartupCategory::BootLogon => {
            if let Some((hive, subkey)) = parse_registry_location(&item.entry_location) {
                restore_registry_run_direct(&hive, &subkey, &item.name)?
            } else {
                let dir = clean_startup_folder_location(&item.entry_location);
                if dir.is_dir() {
                    restore_startup_folder_direct(&dir, &item.name, &item.image_path)?
                } else {
                    return Err(DisablerError::UnsupportedLocation(
                        item.entry_location.clone(),
                    ));
                }
            }
        }
        StartupCategory::ScheduledTask => {
            let p = RestorePayload::ScheduledTask {
                task_name: item.name.clone(),
            };
            execute_restore_payload(&p)?;
            p
        }
        StartupCategory::Service => {
            let p = RestorePayload::WindowsService {
                service_name: item.name.clone(),
                original_start: 2,
                original_delayed: 0,
            };
            execute_restore_payload(&p)?;
            p
        }
        StartupCategory::StoreApp => {
            let subkey = parse_hkcu_subkey(&item.entry_location)
                .ok_or_else(|| DisablerError::UnsupportedLocation(item.entry_location.clone()))?;
            let p = RestorePayload::StoreApp {
                subkey,
                original_state: 2,
            };
            execute_restore_payload(&p)?;
            p
        }
        StartupCategory::Driver | StartupCategory::Other => {
            return Err(DisablerError::ProtectedItem(item.name.clone()));
        }
    };

    let record = BackupRecord {
        record_id: generate_record_id(&item.id),
        item_id: item.id.clone(),
        name: item.name.clone(),
        category: item.category,
        category_label: item.category_label.clone(),
        entry_location: item.entry_location.clone(),
        action: DisableAction::Restore,
        original_state_label: "已禁用".to_string(),
        restore_payload: payload,
        timestamp_unix: now_unix_secs(),
        source: "手动恢复".to_string(),
        reverted: false,
    };
    storage::append_undo_record(data_dir, record.clone())?;
    Ok(record)
}

fn restore_registry_run_direct(
    hive: &str,
    subkey: &str,
    value_name: &str,
) -> Result<RestorePayload, DisablerError> {
    let root = open_hive_predef(hive)
        .ok_or_else(|| DisablerError::UnsupportedLocation(format!(r"{hive}\{subkey}")))?;

    let disabled_subkey = format!(r"{subkey}\AutorunsDisabled");
    let mut restored_bytes = Vec::new();
    let mut restored_type = 1u32;
    let mut restored_name = value_name.to_string();

    if let Ok(disabled_key) = root.open_subkey_with_flags(&disabled_subkey, KEY_READ | KEY_WRITE) {
        if let Some((actual_name, raw_val)) = resolve_registry_value(&disabled_key, value_name) {
            let parent = root
                .open_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
                .map_err(|e| map_io_error(e, subkey))?;
            parent
                .set_raw_value(&actual_name, &raw_val)
                .map_err(|e| map_io_error(e, &actual_name))?;
            let _ = disabled_key.delete_value(&actual_name);
            restored_bytes = raw_val.bytes;
            restored_type = reg_type_to_u32(raw_val.vtype);
            restored_name = actual_name;
        }
        // Clean up empty AutorunsDisabled subkey if no values remain
        if disabled_key.enum_values().next().is_none() {
            let _ = root.delete_subkey(&disabled_subkey);
        }
    }

    if let Some((sa_hive, sa_subkey)) = startup_approved_location(hive, subkey) {
        normalize_startup_approved(sa_hive, sa_subkey, &restored_name);
    }

    Ok(RestorePayload::RegistryRun {
        hive: hive.to_string(),
        subkey: subkey.to_string(),
        value_name: restored_name,
        reg_type: restored_type,
        raw_bytes_b64: STANDARD.encode(restored_bytes),
    })
}

fn restore_startup_folder_direct(
    dir: &Path,
    item_name: &str,
    image_path: &str,
) -> Result<RestorePayload, DisablerError> {
    let disabled_dir = dir.join("AutorunsDisabled");
    let mut restored_name = item_name.to_string();

    if let Some(src) = find_startup_folder_file(&disabled_dir, item_name, image_path) {
        let file_name = src
            .file_name()
            .ok_or_else(|| DisablerError::NotFound(item_name.to_string()))?
            .to_string_lossy()
            .to_string();
        let dest = dir.join(&file_name);
        fs::rename(&src, &dest).map_err(|e| map_io_error(e, &dest.to_string_lossy()))?;
        restored_name = file_name;
    }

    if let Some((sa_hive, sa_subkey)) = startup_approved_folder_location(dir) {
        normalize_startup_approved(sa_hive, sa_subkey, &restored_name);
    }

    Ok(RestorePayload::StartupFolder {
        folder_path: dir.to_string_lossy().to_string(),
        file_name: restored_name,
    })
}

fn execute_restore_payload(payload: &RestorePayload) -> Result<(), DisablerError> {
    match payload {
        RestorePayload::RegistryRun {
            hive,
            subkey,
            value_name,
            reg_type,
            raw_bytes_b64,
        } => {
            let root = open_hive_predef(hive)
                .ok_or_else(|| DisablerError::UnsupportedLocation(format!(r"{hive}\{subkey}")))?;
            let parent = root
                .open_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
                .map_err(|e| map_io_error(e, subkey))?;

            let disabled_subkey = format!(r"{subkey}\AutorunsDisabled");
            let mut moved = false;
            let mut restored_name = value_name.to_string();

            if let Ok(disabled_key) =
                root.open_subkey_with_flags(&disabled_subkey, KEY_READ | KEY_WRITE)
            {
                if let Some((actual_name, raw_val)) =
                    resolve_registry_value(&disabled_key, value_name)
                {
                    parent
                        .set_raw_value(&actual_name, &raw_val)
                        .map_err(|e| map_io_error(e, &actual_name))?;
                    let _ = disabled_key.delete_value(&actual_name);
                    restored_name = actual_name;
                    moved = true;
                }
                if disabled_key.enum_values().next().is_none() {
                    let _ = root.delete_subkey(&disabled_subkey);
                }
            }

            if !moved {
                let bytes = STANDARD.decode(raw_bytes_b64).unwrap_or_default();
                let reg_val = RegValue {
                    bytes,
                    vtype: u32_to_reg_type(*reg_type),
                };
                parent
                    .set_raw_value(&restored_name, &reg_val)
                    .map_err(|e| map_io_error(e, &restored_name))?;
            }

            if let Some((sa_hive, sa_subkey)) = startup_approved_location(hive, subkey) {
                normalize_startup_approved(sa_hive, sa_subkey, &restored_name);
            }
            Ok(())
        }
        RestorePayload::StartupFolder {
            folder_path,
            file_name,
        } => {
            let dir = Path::new(folder_path);
            let src = dir.join("AutorunsDisabled").join(file_name);
            let dest = dir.join(file_name);
            if src.exists() {
                fs::rename(&src, &dest).map_err(|e| map_io_error(e, &dest.to_string_lossy()))?;
            } else if !dest.exists() {
                return Err(DisablerError::NotFound(src.to_string_lossy().to_string()));
            }
            if let Some((sa_hive, sa_subkey)) = startup_approved_folder_location(dir) {
                normalize_startup_approved(sa_hive, sa_subkey, file_name);
            }
            Ok(())
        }
        RestorePayload::ScheduledTask { task_name } => {
            let output =
                run_hidden_command("schtasks.exe", &["/Change", "/TN", task_name, "/ENABLE"])?;
            if !output.status.success() {
                return Err(command_error_from_output("schtasks.exe", &output));
            }
            Ok(())
        }
        RestorePayload::WindowsService {
            service_name,
            original_start,
            original_delayed,
        } => {
            let start_mode = match (*original_start, *original_delayed) {
                (2, 1) => "delayed-auto",
                (2, _) => "auto",
                (3, _) => "demand",
                (4, _) => "disabled",
                _ => "auto",
            };
            let output =
                run_hidden_command("sc.exe", &["config", service_name, "start=", start_mode])?;
            if !output.status.success() {
                return Err(command_error_from_output("sc.exe", &output));
            }
            Ok(())
        }
        RestorePayload::StoreApp {
            subkey,
            original_state,
        } => {
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let key = hkcu
                .open_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
                .map_err(|e| map_io_error(e, subkey))?;
            let target_state = if *original_state == 0 || *original_state == 1 {
                2
            } else {
                *original_state
            };
            key.set_value("State", &target_state)
                .map_err(|e| map_io_error(e, "State"))?;
            Ok(())
        }
    }
}

/// Reverts a specific backup history entry (restores a disabled entry or re-disables a restored one).
pub fn undo_record(record_id: &str, data_dir: &Path) -> Result<Vec<BackupRecord>, DisablerError> {
    let history = storage::load_undo_history(data_dir);
    let record = history
        .iter()
        .find(|r| r.record_id == record_id)
        .cloned()
        .ok_or_else(|| DisablerError::NotFound(record_id.to_string()))?;

    if record.reverted {
        return Ok(history);
    }

    match record.action {
        DisableAction::Disable => execute_restore_payload(&record.restore_payload)?,
        DisableAction::Restore => {
            let temp_item = StartupItem {
                id: record.item_id.clone(),
                name: record.name.clone(),
                enabled: true,
                category: record.category,
                item_group: record.category.group(),
                category_label: record.category_label.clone(),
                raw_category: String::new(),
                entry_location: record.entry_location.clone(),
                description: String::new(),
                publisher: String::new(),
                signer: String::new(),
                is_verified_microsoft: false,
                is_system_microsoft: false,
                file_missing: false,
                image_path: String::new(),
                launch_string: String::new(),
                icon_base64: None,
                risk_level: RiskLevel::Safe,
                risk_reason: None,
                can_disable: true,
                in_blacklist: false,
                advice: CleanupAdvice::Optional,
                advice_reason: None,
                tags: Vec::new(),
            };
            let _ = disable_item(&temp_item, data_dir, "撤销恢复")?;
        }
    }

    Ok(storage::mark_record_reverted(data_dir, record_id)?)
}

/// Fast resurrection check (< 50ms per batch, no `autorunsc` invocation) used by `CleanerGuard.exe`.
pub fn is_item_resurrected(entry: &BlacklistEntry) -> bool {
    match entry.category {
        StartupCategory::BootLogon => {
            if let Some((hive, subkey)) = parse_registry_location(&entry.entry_location) {
                let Some(root) = open_hive_predef(&hive) else {
                    return false;
                };
                let Ok(key) = root.open_subkey_with_flags(&subkey, KEY_READ) else {
                    return false;
                };
                let Some((actual_name, _)) = resolve_registry_value(&key, &entry.name) else {
                    return false;
                };
                if let Some((sa_hive, sa_subkey)) = startup_approved_location(&hive, &subkey) {
                    if is_startup_approved_disabled(sa_hive, sa_subkey, &actual_name) {
                        return false;
                    }
                }
                true
            } else {
                let dir = clean_startup_folder_location(&entry.entry_location);
                find_startup_folder_file(&dir, &entry.name, &entry.image_path).is_some()
            }
        }
        StartupCategory::ScheduledTask => {
            let Ok(output) = run_hidden_command(
                "schtasks.exe",
                &["/Query", "/TN", &entry.name, "/FO", "CSV", "/NH"],
            ) else {
                return false;
            };
            if !output.status.success() {
                return false;
            }
            let stdout = decode_console_bytes(&output.stdout).to_ascii_lowercase();
            !(stdout.contains("disabled") || stdout.contains("已禁用"))
        }
        StartupCategory::Service => {
            let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
            let svc_subkey = format!(r"SYSTEM\CurrentControlSet\Services\{}", entry.name);
            let Ok(key) = hklm.open_subkey(&svc_subkey) else {
                return false;
            };
            matches!(key.get_value::<u32, _>("Start"), Ok(0..=2))
        }
        StartupCategory::StoreApp => {
            let Some(subkey) = parse_hkcu_subkey(&entry.entry_location) else {
                return false;
            };
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let Ok(key) = hkcu.open_subkey(&subkey) else {
                return false;
            };
            matches!(key.get_value::<u32, _>("State"), Ok(2 | 3))
        }
        StartupCategory::Driver | StartupCategory::Other => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_data_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "StartupCleaner_Test_{tag}_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn registry_run_lossless_disable_restore_and_undo() {
        let test_subkey = format!(r"Software\StartupCleanerTest_{}", std::process::id());
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu.create_subkey(&test_subkey).unwrap();
        key.set_value("MockLauncher", &r#""C:\Mock\app.exe" --tray"#)
            .unwrap();

        let data_dir = temp_data_dir("reg");
        let entry_location = format!(r"HKCU\{test_subkey}");
        let item = StartupItem {
            id: StartupItem::compute_id(&entry_location, "MockLauncher"),
            name: "MockLauncher".to_string(),
            enabled: true,
            category: StartupCategory::BootLogon,
            item_group: StartupCategory::BootLogon.group(),
            category_label: "开机自启".to_string(),
            raw_category: "Logon".to_string(),
            entry_location: entry_location.clone(),
            description: String::new(),
            publisher: String::new(),
            signer: String::new(),
            is_verified_microsoft: false,
            is_system_microsoft: false,
            file_missing: false,
            image_path: r"C:\Mock\app.exe".to_string(),
            launch_string: String::new(),
            icon_base64: None,
            risk_level: RiskLevel::Safe,
            risk_reason: None,
            can_disable: true,
            in_blacklist: false,
            advice: CleanupAdvice::Optional,
            advice_reason: None,
            tags: Vec::new(),
        };

        // 1. Disable moves value into AutorunsDisabled
        let rec = disable_item(&item, &data_dir, "test").expect("disable should succeed");
        let reopened = hkcu.open_subkey(&test_subkey).unwrap();
        assert!(reopened.get_raw_value("MockLauncher").is_err());
        let disabled_sub = hkcu
            .open_subkey(format!(r"{test_subkey}\AutorunsDisabled"))
            .unwrap();
        assert!(disabled_sub.get_raw_value("MockLauncher").is_ok());

        // 2. Undo brings value back and cleans up AutorunsDisabled
        let history = undo_record(&rec.record_id, &data_dir).expect("undo should succeed");
        assert!(history[0].reverted);
        let restored: String = reopened.get_value("MockLauncher").unwrap();
        assert_eq!(restored, r#""C:\Mock\app.exe" --tray"#);

        // Cleanup
        let _ = hkcu.delete_subkey_all(&test_subkey);
        let _ = fs::remove_dir_all(&data_dir);
    }

    #[test]
    fn startup_folder_disable_creates_hidden_autoruns_disabled_and_guard_detects_resurrection() {
        let root = temp_data_dir("folder");
        let startup_dir = root.join("Startup");
        let data_dir = root.join("Data");
        fs::create_dir_all(&startup_dir).unwrap();
        fs::create_dir_all(&data_dir).unwrap();

        let shortcut = startup_dir.join("DemoApp.lnk");
        fs::write(&shortcut, b"dummy lnk bytes").unwrap();

        let entry_loc = startup_dir.to_string_lossy().to_string();
        let item = StartupItem {
            id: StartupItem::compute_id(&entry_loc, "DemoApp"),
            name: "DemoApp".to_string(),
            enabled: true,
            category: StartupCategory::BootLogon,
            item_group: StartupCategory::BootLogon.group(),
            category_label: "开机自启".to_string(),
            raw_category: "Logon".to_string(),
            entry_location: entry_loc.clone(),
            description: String::new(),
            publisher: String::new(),
            signer: String::new(),
            is_verified_microsoft: false,
            is_system_microsoft: false,
            file_missing: false,
            image_path: shortcut.to_string_lossy().to_string(),
            launch_string: String::new(),
            icon_base64: None,
            risk_level: RiskLevel::Safe,
            risk_reason: None,
            can_disable: true,
            in_blacklist: true,
            advice: CleanupAdvice::Optional,
            advice_reason: None,
            tags: Vec::new(),
        };

        let bl_entry = BlacklistEntry {
            item_id: item.id.clone(),
            name: item.name.clone(),
            category: item.category,
            entry_location: entry_loc.clone(),
            image_path: item.image_path.clone(),
            publisher: String::new(),
            added_at_unix: now_unix_secs(),
        };

        assert!(is_item_resurrected(&bl_entry));
        disable_item(&item, &data_dir, "test").expect("folder disable should succeed");
        assert!(!shortcut.exists());
        assert!(startup_dir.join("AutorunsDisabled").join("DemoApp.lnk").exists());
        assert!(!is_item_resurrected(&bl_entry));

        // Simulate app update recreating shortcut -> guard detects resurrection
        fs::write(&shortcut, b"resurrected").unwrap();
        assert!(is_item_resurrected(&bl_entry));

        // Restore moves it back
        let mut disabled_item = item.clone();
        disabled_item.enabled = false;
        // Remove recreated file first so restore brings original cleanly
        let _ = fs::remove_file(&shortcut);
        restore_item(&disabled_item, &data_dir).expect("restore should succeed");
        assert!(shortcut.exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn protected_items_are_rejected() {
        let data_dir = temp_data_dir("protected");
        let driver = StartupItem {
            id: "0001".to_string(),
            name: "1394ohci".to_string(),
            enabled: true,
            category: StartupCategory::Driver,
            item_group: StartupCategory::Driver.group(),
            category_label: "系统驱动".to_string(),
            raw_category: "Drivers".to_string(),
            entry_location: r"HKLM\System\CurrentControlSet\Services".to_string(),
            description: String::new(),
            publisher: String::new(),
            signer: String::new(),
            is_verified_microsoft: true,
            is_system_microsoft: true,
            file_missing: false,
            image_path: String::new(),
            launch_string: String::new(),
            icon_base64: None,
            risk_level: RiskLevel::SystemProtected,
            risk_reason: Some("Protected".to_string()),
            can_disable: false,
            in_blacklist: false,
            advice: CleanupAdvice::KeepRecommended,
            advice_reason: None,
            tags: Vec::new(),
        };

        let err = disable_item(&driver, &data_dir, "test").unwrap_err();
        assert!(matches!(err, DisablerError::ProtectedItem(_)));
        let _ = fs::remove_dir_all(&data_dir);
    }

    #[test]
    fn registry_run_trailing_space_value_name_disable_restore_and_guard() {
        let test_subkey = format!(
            r"Software\StartupCleanerTestTrailing_{}",
            std::process::id()
        );
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu.create_subkey(&test_subkey).unwrap();
        key.set_value(
            "Autodesk Genuine Service ",
            &r"C:\Program Files\Autodesk\GenuineService.exe",
        )
        .unwrap();

        let data_dir = temp_data_dir("reg_trailing");
        let entry_location = format!(r"HKCU\{test_subkey}");
        let item = StartupItem {
            id: StartupItem::compute_id(&entry_location, "Autodesk Genuine Service"),
            name: "Autodesk Genuine Service".to_string(),
            enabled: true,
            category: StartupCategory::BootLogon,
            item_group: StartupCategory::BootLogon.group(),
            category_label: "开机自启".to_string(),
            raw_category: "Logon".to_string(),
            entry_location: entry_location.clone(),
            description: String::new(),
            publisher: "Autodesk".to_string(),
            signer: String::new(),
            is_verified_microsoft: false,
            is_system_microsoft: false,
            file_missing: false,
            image_path: r"C:\Program Files\Autodesk\GenuineService.exe".to_string(),
            launch_string: String::new(),
            icon_base64: None,
            risk_level: RiskLevel::Safe,
            risk_reason: None,
            can_disable: true,
            in_blacklist: true,
            advice: CleanupAdvice::Optional,
            advice_reason: None,
            tags: Vec::new(),
        };

        let bl_entry = BlacklistEntry {
            item_id: item.id.clone(),
            name: item.name.clone(),
            category: item.category,
            entry_location: entry_location.clone(),
            image_path: item.image_path.clone(),
            publisher: item.publisher.clone(),
            added_at_unix: now_unix_secs(),
        };

        // Guard detects trailing-space value in Run
        assert!(is_item_resurrected(&bl_entry));

        // Disable finds "Autodesk Genuine Service " and preserves exact key name
        let rec = disable_item(&item, &data_dir, "test")
            .expect("disable with trimmed name should match trailing-space registry value");
        let reopened = hkcu.open_subkey(&test_subkey).unwrap();
        assert!(reopened.get_raw_value("Autodesk Genuine Service ").is_err());
        let disabled_sub = hkcu
            .open_subkey(format!(r"{test_subkey}\AutorunsDisabled"))
            .unwrap();
        assert!(disabled_sub.get_raw_value("Autodesk Genuine Service ").is_ok());
        assert!(!is_item_resurrected(&bl_entry));

        // Undo restores exact "Autodesk Genuine Service " value
        let history = undo_record(&rec.record_id, &data_dir).expect("undo should succeed");
        assert!(history[0].reverted);
        let restored: String = reopened.get_value("Autodesk Genuine Service ").unwrap();
        assert_eq!(restored, r"C:\Program Files\Autodesk\GenuineService.exe");

        let _ = hkcu.delete_subkey_all(&test_subkey);
        let _ = fs::remove_dir_all(&data_dir);
    }

    #[test]
    fn decode_console_bytes_decodes_cp936_and_detects_access_denied() {
        // GBK bytes for "错误: 拒绝访问。"
        let gbk = [
            0xB4, 0xED, 0xCE, 0xF3, 0x3A, 0x20, 0xBE, 0xDC, 0xBE, 0xF8, 0xB7, 0xC3, 0xCE, 0xCA,
            0xA1, 0xA3,
        ];
        assert_eq!(decode_codepage(&gbk, 936).as_deref(), Some("错误: 拒绝访问。"));

        // UTF-8 & UTF-16 LE remain intact
        assert_eq!(
            decode_console_bytes("错误: 拒绝访问。".as_bytes()),
            "错误: 拒绝访问。"
        );
        let mut utf16 = vec![0xFF, 0xFE];
        for unit in "Access Denied".encode_utf16() {
            utf16.extend_from_slice(&unit.to_le_bytes());
        }
        assert_eq!(decode_console_bytes(&utf16), "Access Denied");
    }
}
