use std::collections::{HashMap, HashSet};
use std::path::Path;

use core_engine::{StartupCategory, StartupItem, TrayAppItem};
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
};
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

use crate::icon::get_icon_data_url;

struct HandleGuard(HANDLE);
impl Drop for HandleGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

/// Expands Windows KnownFolder `{GUID}\...` prefixes used in `NotifyIconSettings`.
pub fn expand_known_folder_path(raw: &str) -> String {
    let s = raw.trim().trim_matches('"');
    if !s.starts_with('{') {
        return s.to_string();
    }

    let Some(end_brace) = s.find('}') else {
        return s.to_string();
    };
    let guid = &s[..=end_brace];
    let rest = &s[end_brace + 1..];

    let resolved_base = match guid.to_ascii_uppercase().as_str() {
        "{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}" => env_var("ProgramFiles(x86)"),
        "{6D809377-6AF0-444B-8957-A3773F02200E}"
        | "{905E63B6-C1BF-494E-B29C-65B732D3D21A}" => env_var("ProgramFiles"),
        "{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}" => {
            env_var("SystemRoot").map(|r| format!(r"{}\System32", r.trim_end_matches('\\')))
        }
        "{D65231B0-B2F1-4857-A4CE-A8E7C6EA7D27}" => {
            env_var("SystemRoot").map(|r| format!(r"{}\SysWOW64", r.trim_end_matches('\\')))
        }
        "{F38BF404-1D43-42F2-9305-67DE0B28FC23}" => env_var("SystemRoot"),
        "{F1B32785-6FBA-4FCF-9D55-7B8E7F157091}" => env_var("LOCALAPPDATA"),
        "{3EB685DB-65F9-4CF6-A03A-E3EF65729F3D}" => env_var("APPDATA"),
        _ => None,
    };

    if let Some(base) = resolved_base {
        format!("{}{}", base.trim_end_matches('\\'), rest)
    } else {
        s.to_string()
    }
}

fn env_var(name: &str) -> Option<String> {
    std::env::var(name).ok().or_else(|| {
        std::env::vars()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v)
    })
}

/// Enumerates live running user/system processes keyed by lowercase executable path -> (process_name, pids).
pub fn enumerate_running_processes() -> HashMap<String, (String, Vec<u32>)> {
    let mut map: HashMap<String, (String, Vec<u32>)> = HashMap::new();

    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return map;
        };
        let _snap_guard = HandleGuard(snapshot);

        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };

        if Process32FirstW(snapshot, &mut entry).is_err() {
            return map;
        }

        loop {
            let pid = entry.th32ProcessID;
            if pid > 4 {
                if let Ok(proc_handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                    let _proc_guard = HandleGuard(proc_handle);
                    let mut buf = [0u16; 1024];
                    let mut len = buf.len() as u32;
                    if QueryFullProcessImageNameW(
                        proc_handle,
                        PROCESS_NAME_WIN32,
                        PWSTR(buf.as_mut_ptr()),
                        &mut len,
                    )
                    .is_ok()
                        && len > 0
                    {
                        let exe_path = String::from_utf16_lossy(&buf[..len as usize]);
                        let proc_name = Path::new(&exe_path)
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        let key = exe_path.to_ascii_lowercase();
                        let slot = map.entry(key).or_insert_with(|| (proc_name, Vec::new()));
                        slot.1.push(pid);
                    }
                }
            }

            if Process32NextW(snapshot, &mut entry).is_err() {
                break;
            }
        }
    }

    map
}

fn friendly_tray_name(process_name: &str, exe_path: &str, tooltip: &str) -> String {
    let tip_line = tooltip
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    if !tip_line.is_empty() && tip_line.chars().count() <= 40 {
        return tip_line.to_string();
    }

    let lower_proc = process_name.to_ascii_lowercase();
    let lower_path = exe_path.to_ascii_lowercase();
    if lower_proc == "copilotapp.exe" || lower_path.contains(r"\microsoft\copilot\") {
        return "Copilot".to_string();
    }
    if lower_proc == "hipstray.exe" {
        return "火绒安全软件".to_string();
    }
    if lower_proc == "tailscale-ipn.exe" {
        return "Tailscale".to_string();
    }
    if lower_proc == "securityhealthsystray.exe" {
        return "Windows 安全中心".to_string();
    }
    if lower_proc == "msedge.exe" {
        return "Microsoft Edge".to_string();
    }
    if lower_proc == "geminiapplauncher.exe" {
        return "Gemini".to_string();
    }
    if lower_proc == "nvcontainer.exe" {
        return "NVIDIA Container".to_string();
    }

    Path::new(exe_path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| process_name.to_string())
}

fn is_protected_tray_process(process_name: &str) -> bool {
    matches!(
        process_name.to_ascii_lowercase().as_str(),
        "explorer.exe"
            | "securityhealthsystray.exe"
            | "csrss.exe"
            | "winlogon.exe"
            | "lsass.exe"
            | "svchost.exe"
            | "dwm.exe"
    )
}

fn is_generic_windows_dir(dir: &Path) -> bool {
    let lower = dir.to_string_lossy().to_ascii_lowercase();
    lower.ends_with(r":\windows")
        || lower.ends_with(r":\windows\system32")
        || lower.ends_with(r":\windows\syswow64")
        || lower.ends_with(r":\program files")
        || lower.ends_with(r":\program files (x86)")
}

fn normalize_token(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn correlate_startup_ids(
    exe_path: &str,
    process_name: &str,
    display_name: &str,
    startup_items: &[StartupItem],
) -> Vec<String> {
    let lower_exe = exe_path.to_ascii_lowercase();
    let exe_dir = Path::new(exe_path).parent();
    let stem = Path::new(process_name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let norm_stem = normalize_token(&stem);
    let norm_disp = normalize_token(display_name);
    let is_copilot = lower_exe.contains(r"\microsoft\copilot\") || stem.eq_ignore_ascii_case("copilotapp");

    let mut scored: Vec<(u8, &StartupItem)> = Vec::new();

    for item in startup_items {
        if item.category == StartupCategory::Driver {
            continue;
        }
        let item_img = item.image_path.trim().to_ascii_lowercase();
        let item_launch = item.launch_string.trim().to_ascii_lowercase();
        let item_name_norm = normalize_token(&item.name);
        let item_loc_lower = item.entry_location.to_ascii_lowercase();

        // Tier 1: Exact executable match or launch command contains exact exe path
        if !item_img.is_empty() && (item_img == lower_exe || item_launch.contains(&lower_exe)) {
            scored.push((0, item));
            continue;
        }

        // Tier 2: Special Copilot / UWP StoreApp package bridge
        if is_copilot
            && (item.name.eq_ignore_ascii_case("Copilot")
                || item_loc_lower.contains("microsoft.microsoftofficehub")
                || item_loc_lower.contains("microsoft.copilot")
                || item_name_norm.contains("copilot"))
        {
            let prio = if item.category == StartupCategory::StoreApp { 0 } else { 1 };
            scored.push((prio, item));
            continue;
        }

        // UWP PackageRootFolder containment
        if item.category == StartupCategory::StoreApp
            && !item_img.is_empty()
            && lower_exe.starts_with(&item_img)
        {
            scored.push((1, item));
            continue;
        }

        // Tier 3: Same dedicated app folder (skip generic OS/Program Files root dirs)
        if let (Some(ed), Some(id)) = (exe_dir, Path::new(&item.image_path).parent()) {
            if !item_img.is_empty()
                && !is_generic_windows_dir(ed)
                && ed.to_string_lossy().eq_ignore_ascii_case(&id.to_string_lossy())
            {
                scored.push((2, item));
                continue;
            }
        }

        // Tier 4: Fuzzy app stem / display name match (minimum length 4 to avoid false positives)
        if (norm_stem.len() >= 4
            && (item_name_norm == norm_stem
                || item_name_norm.contains(&norm_stem)
                || item_img.contains(&norm_stem)))
            || (norm_disp.len() >= 4 && item_name_norm == norm_disp)
        {
            scored.push((3, item));
        }
    }

    scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.enabled.cmp(&a.1.enabled)));
    let mut seen = HashSet::new();
    let mut ids = Vec::new();
    for (_, item) in scored {
        if seen.insert(item.id.clone()) {
            ids.push(item.id.clone());
        }
    }
    ids
}

/// Enumerates live taskbar/overflow tray icons from `NotifyIconSettings` intersected with running processes,
/// and correlates each tray icon to its startup entries.
pub fn scan_live_tray_apps(startup_items: &[StartupItem]) -> Vec<TrayAppItem> {
    let running = enumerate_running_processes();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(notify_root) = hkcu.open_subkey(r"Control Panel\NotifyIconSettings") else {
        return Vec::new();
    };

    struct RawTrayEntry {
        exe_path: String,
        process_name: String,
        pids: Vec<u32>,
        tooltip: String,
        is_pinned: bool,
    }

    let mut dedup: HashMap<String, RawTrayEntry> = HashMap::new();

    for sub_name in notify_root.enum_keys().flatten() {
        let Ok(sub_key) = notify_root.open_subkey(&sub_name) else {
            continue;
        };
        let Ok(raw_exe) = sub_key.get_value::<String, _>("ExecutablePath") else {
            continue;
        };
        let expanded = expand_known_folder_path(&raw_exe);
        let lower_exe = expanded.to_ascii_lowercase();

        let Some((proc_name, pids)) = running.get(&lower_exe) else {
            continue;
        };

        if proc_name.eq_ignore_ascii_case("explorer.exe") {
            continue;
        }

        let tooltip = sub_key
            .get_value::<String, _>("InitialTooltip")
            .unwrap_or_default();
        let is_pinned = sub_key.get_value::<u32, _>("IsPromoted").unwrap_or(0) == 1;

        match dedup.get_mut(&lower_exe) {
            Some(existing) => {
                if existing.tooltip.trim().is_empty() && !tooltip.trim().is_empty() {
                    existing.tooltip = tooltip;
                }
                if is_pinned {
                    existing.is_pinned = true;
                }
            }
            None => {
                dedup.insert(
                    lower_exe,
                    RawTrayEntry {
                        exe_path: expanded,
                        process_name: proc_name.clone(),
                        pids: pids.clone(),
                        tooltip,
                        is_pinned,
                    },
                );
            }
        }
    }

    let startup_map: HashMap<&str, &StartupItem> =
        startup_items.iter().map(|s| (s.id.as_str(), s)).collect();

    let mut result: Vec<TrayAppItem> = dedup
        .into_values()
        .map(|entry| {
            let display_name =
                friendly_tray_name(&entry.process_name, &entry.exe_path, &entry.tooltip);
            let matched_startup_ids = correlate_startup_ids(
                &entry.exe_path,
                &entry.process_name,
                &display_name,
                startup_items,
            );

            // Prefer icon from matched StoreApp Logo if native exe icon extraction fails
            let mut icon_base64 = get_icon_data_url(&entry.exe_path);
            if icon_base64.is_none() {
                for sid in &matched_startup_ids {
                    if let Some(st) = startup_map.get(sid.as_str()) {
                        if st.icon_base64.is_some() {
                            icon_base64 = st.icon_base64.clone();
                            break;
                        }
                    }
                }
            }

            let can_terminate = !is_protected_tray_process(&entry.process_name);
            let id = StartupItem::compute_id("tray", &entry.exe_path);

            TrayAppItem {
                id,
                display_name,
                tooltip: entry.tooltip,
                process_name: entry.process_name,
                exe_path: entry.exe_path,
                pids: entry.pids,
                is_pinned: entry.is_pinned,
                icon_base64,
                matched_startup_ids,
                can_terminate,
            }
        })
        .collect();

    // Sort: items with active startup triggers first, then pinned, then alphabetical
    result.sort_by(|a, b| {
        let a_active = a
            .matched_startup_ids
            .iter()
            .any(|id| startup_map.get(id.as_str()).is_some_and(|s| s.enabled));
        let b_active = b
            .matched_startup_ids
            .iter()
            .any(|id| startup_map.get(id.as_str()).is_some_and(|s| s.enabled));

        b_active
            .cmp(&a_active)
            .then_with(|| {
                (!a.matched_startup_ids.is_empty())
                    .cmp(&(!b.matched_startup_ids.is_empty()))
                    .reverse()
            })
            .then_with(|| b.is_pinned.cmp(&a.is_pinned))
            .then_with(|| {
                a.display_name
                    .to_ascii_lowercase()
                    .cmp(&b.display_name.to_ascii_lowercase())
            })
    });

    result
}

/// Terminates all live processes matching `exe_path` (excluding protected Windows OS processes).
pub fn terminate_process_by_path(exe_path: &str) -> Result<usize, String> {
    let target_lower = exe_path.trim().to_ascii_lowercase();
    if target_lower.is_empty() {
        return Err("进程路径为空".to_string());
    }

    let proc_name = Path::new(exe_path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    if is_protected_tray_process(&proc_name) {
        return Err(format!("安全保护：禁止结束系统核心托盘进程 ({proc_name})"));
    }

    let running = enumerate_running_processes();
    let Some((_, pids)) = running.get(&target_lower) else {
        return Ok(0);
    };

    let mut terminated = 0usize;
    unsafe {
        for &pid in pids {
            if let Ok(handle) = OpenProcess(PROCESS_TERMINATE, false, pid) {
                let _guard = HandleGuard(handle);
                if TerminateProcess(handle, 0).is_ok() {
                    terminated += 1;
                }
            }
        }
    }

    if terminated == 0 && !pids.is_empty() {
        return Err("ACCESS_DENIED: 无法结束该托盘进程，可能需要管理员权限".to_string());
    }

    Ok(terminated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::scan_uwp_startup_items;

    #[test]
    fn expand_known_folder_resolves_program_files_x86() {
        let raw = r"{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\Microsoft\Copilot\Application\copilotapp.exe";
        let expanded = expand_known_folder_path(raw);
        assert!(
            !expanded.starts_with('{'),
            "Expected KnownFolder GUID to expand, got {expanded}"
        );
        assert!(expanded.ends_with(r"\Microsoft\Copilot\Application\copilotapp.exe"));
    }

    #[test]
    fn live_tray_scan_runs_and_correlates_copilot_if_running() {
        let uwp = scan_uwp_startup_items();
        let tray = scan_live_tray_apps(&uwp);
        println!("[live_tray_test] found {} live tray apps", tray.len());
        for app in &tray {
            println!(
                "  - {} ({}) pids={:?} matched_startups={:?} icon={}",
                app.display_name,
                app.process_name,
                app.pids,
                app.matched_startup_ids,
                app.icon_base64.is_some()
            );
        }
        assert!(
            !tray.is_empty(),
            "Expected at least 1 live tray app on desktop Windows"
        );

        if let Some(copilot_tray) = tray
            .iter()
            .find(|t| t.process_name.eq_ignore_ascii_case("copilotapp.exe"))
        {
            assert_eq!(copilot_tray.display_name, "Copilot");
            assert!(
                !copilot_tray.matched_startup_ids.is_empty(),
                "Expected running copilotapp.exe to correlate to Microsoft.MicrosoftOfficeHub UWP startup entry"
            );
        }
    }
}
