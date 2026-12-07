use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use core_engine::{
    assess_risk, assess_triage, is_consumer_microsoft_app, is_windows_system_task_path, storage,
    CleanupAdvice, ItemGroup, ScanMode, ScanSummary, StartupCategory, StartupItem,
};
use encoding_rs::{UTF_16BE, UTF_16LE};
use serde::Deserialize;
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

use crate::icon::{clean_executable_path, get_icon_data_url};
use crate::tray;

/// Builds the silent `autorunsc` CLI arguments for the selected scan mode.
///
/// Note: Sysinternals `autorunsc` expects concatenated category letters (`-a lts`),
/// NOT comma-separated letters (`-a l,t,s`).
pub fn build_autorunsc_args(mode: ScanMode) -> Vec<&'static str> {
    match mode {
        ScanMode::Fast => vec!["-accepteula", "-nobanner", "-c", "-s", "-a", "lts"],
        ScanMode::Deep => vec!["-accepteula", "-nobanner", "-c", "-s", "-a", "*"],
    }
}

/// Detects BOM (UTF-16 LE/BE or UTF-8) or UTF-16 LE heuristic and decodes raw bytes safely to UTF-8.
pub fn decode_autorunsc_bytes(raw: &[u8]) -> String {
    if raw.is_empty() {
        return String::new();
    }

    let decoded = if raw.starts_with(&[0xFF, 0xFE]) {
        UTF_16LE.decode_without_bom_handling(&raw[2..]).0.into_owned()
    } else if raw.starts_with(&[0xFE, 0xFF]) {
        UTF_16BE.decode_without_bom_handling(&raw[2..]).0.into_owned()
    } else if raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(&raw[3..]).into_owned()
    } else if looks_like_utf16_le(raw) {
        UTF_16LE.decode_without_bom_handling(raw).0.into_owned()
    } else {
        String::from_utf8_lossy(raw).into_owned()
    };

    decoded
        .trim_start_matches('\u{FEFF}')
        .trim_end_matches('\0')
        .to_string()
}

fn looks_like_utf16_le(raw: &[u8]) -> bool {
    let sample_len = raw.len().min(64);
    if sample_len < 4 {
        return false;
    }
    let pairs = sample_len / 2;
    let zero_odd = (0..pairs).filter(|&i| raw[i * 2 + 1] == 0).count();
    zero_odd * 10 > pairs * 3
}

#[derive(Debug, Deserialize)]
struct RawAutorunRow {
    #[serde(rename = "Entry Location", default)]
    entry_location: String,
    #[serde(rename = "Entry", default)]
    entry: String,
    #[serde(rename = "Enabled", default)]
    enabled: String,
    #[serde(rename = "Category", default)]
    category: String,
    #[serde(rename = "Description", default)]
    description: String,
    #[serde(rename = "Company", alias = "Publisher", default)]
    publisher: String,
    #[serde(rename = "Signer", default)]
    signer: String,
    #[serde(rename = "Image Path", default)]
    image_path: String,
    #[serde(rename = "Launch String", default)]
    launch_string: String,
}

fn clean_publisher(raw: &str) -> String {
    let trimmed = raw.trim();
    for prefix in ["(Verified) ", "(Not Verified) ", "(verified) ", "(not verified) "] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            return rest.trim().to_string();
        }
    }
    trimmed.to_string()
}

/// Parses `autorunsc -c` CSV text into strongly typed `StartupItem` records.
pub fn parse_autorunsc_csv(csv_text: &str) -> Result<Vec<StartupItem>, String> {
    let Some(header_offset) = find_csv_header_offset(csv_text) else {
        return Ok(Vec::new());
    };
    let slice = &csv_text[header_offset..];

    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(slice.as_bytes());

    let mut items = Vec::new();

    for result in reader.deserialize::<RawAutorunRow>() {
        let row = result.map_err(|e| format!("Failed to parse autorunsc CSV row: {e}"))?;

        let name = row.entry.trim().to_string();
        if name.is_empty() {
            // Skip Autorunsc section-header rows that only contain Entry Location
            continue;
        }

        let entry_location = row.entry_location.trim().to_string();
        let raw_category = row.category.trim().to_string();
        let category = StartupCategory::classify(&raw_category, &entry_location);
        let item_group = category.group();
        let enabled = !row.enabled.trim().eq_ignore_ascii_case("disabled");
        let signer = row.signer.trim().to_string();
        let signer_lower = signer.to_ascii_lowercase();
        let is_verified_microsoft =
            signer_lower.contains("(verified)") && signer_lower.contains("microsoft");

        let raw_image = row.image_path.trim();
        let file_missing = raw_image.to_ascii_lowercase().starts_with("file not found:");
        let cleaned_path = clean_executable_path(raw_image).unwrap_or_default();
        let is_os_microsoft_task =
            category == StartupCategory::ScheduledTask && is_windows_system_task_path(&name);
        let effective_microsoft = is_verified_microsoft || is_os_microsoft_task;
        let is_system_microsoft = effective_microsoft
            && !is_consumer_microsoft_app(&name, &entry_location, &cleaned_path);
        let publisher = clean_publisher(&row.publisher);
        let description = row.description.trim().to_string();
        let launch_string = row.launch_string.trim().to_string();

        let (risk_level, risk_reason, can_disable) =
            assess_risk(category, &entry_location, &name, effective_microsoft);
        let (advice, tags, advice_reason) = assess_triage(
            category,
            &entry_location,
            &name,
            &description,
            &publisher,
            &cleaned_path,
            &launch_string,
            effective_microsoft,
            file_missing,
            risk_level,
        );

        items.push(StartupItem {
            id: StartupItem::compute_id(&entry_location, &name),
            name,
            enabled,
            category,
            item_group,
            category_label: category.label_zh().to_string(),
            raw_category,
            entry_location,
            description,
            publisher,
            signer,
            is_verified_microsoft: effective_microsoft,
            is_system_microsoft,
            file_missing,
            image_path: cleaned_path,
            launch_string,
            icon_base64: None,
            risk_level,
            risk_reason,
            can_disable,
            in_blacklist: false,
            advice,
            advice_reason,
            tags,
        });
    }

    Ok(deduplicate_items(items))
}

fn item_priority(item: &StartupItem) -> (bool, bool, bool, bool) {
    (
        item.enabled,
        !item.file_missing,
        !item.image_path.is_empty(),
        !item.signer.is_empty(),
    )
}

/// Deduplicates startup entries by `id` (which is derived from normalized `entry_location` + `name`).
/// Keeps the highest-priority entry when `autorunsc` emits duplicates across active/disabled keys or multi-action tasks.
fn deduplicate_items(items: Vec<StartupItem>) -> Vec<StartupItem> {
    let mut index_by_id: HashMap<String, usize> = HashMap::with_capacity(items.len());
    let mut result: Vec<StartupItem> = Vec::with_capacity(items.len());

    for item in items {
        if let Some(&idx) = index_by_id.get(&item.id) {
            if item_priority(&item) > item_priority(&result[idx]) {
                result[idx] = item;
            }
        } else {
            let idx = result.len();
            index_by_id.insert(item.id.clone(), idx);
            result.push(item);
        }
    }

    result
}

fn find_csv_header_offset(text: &str) -> Option<usize> {
    let mut offset = 0usize;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("\"Time\"") || trimmed.starts_with("Time,") {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

fn extract_xml_tag_value(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    let val = xml[start..end].trim().trim_matches('"').trim();
    if val.is_empty() || val.to_ascii_lowercase().starts_with("ms-resource:") {
        None
    } else {
        Some(val.to_string())
    }
}

fn extract_xml_attr(xml: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = xml.find(&needle)? + needle.len();
    let end = xml[start..].find('"')? + start;
    let val = xml[start..end].trim();
    if val.is_empty() || val.to_ascii_lowercase().starts_with("ms-resource:") {
        None
    } else {
        Some(val.to_string())
    }
}

fn resolve_appx_logo_data_url(install_root: &Path, relative_logo: &str) -> Option<String> {
    let rel = relative_logo.trim().replace('/', "\\");
    let raw_target = install_root.join(&rel);
    let mut candidates: Vec<PathBuf> = vec![raw_target.clone()];

    if let (Some(parent), Some(stem), Some(ext)) = (
        raw_target.parent(),
        raw_target.file_stem().and_then(|s| s.to_str()),
        raw_target.extension().and_then(|s| s.to_str()),
    ) {
        for suffix in [
            "scale-200",
            "scale-150",
            "scale-125",
            "scale-100",
            "targetsize-48",
            "targetsize-32",
        ] {
            candidates.push(parent.join(format!("{stem}.{suffix}.{ext}")));
        }
        // Fallback: scan directory for scaled variants if named differently
        if let Ok(entries) = fs::read_dir(parent) {
            for ent in entries.flatten() {
                let p = ent.path();
                if let Some(fname) = p.file_name().and_then(|n| n.to_str()) {
                    if fname.starts_with(stem)
                        && fname.to_ascii_lowercase().ends_with(".png")
                    {
                        candidates.push(p);
                    }
                }
            }
        }
    }

    for cand in candidates {
        if cand.is_file() {
            if let Ok(bytes) = fs::read(&cand) {
                if bytes.starts_with(b"\x89PNG") {
                    return Some(format!("data:image/png;base64,{}", STANDARD.encode(&bytes)));
                }
            }
        }
    }
    None
}

fn read_appx_manifest_metadata(
    install_root: &str,
) -> (Option<String>, Option<String>, Option<String>) {
    if install_root.trim().is_empty() {
        return (None, None, None);
    }
    let root = Path::new(install_root);
    let manifest_path = root.join("AppxManifest.xml");
    let Ok(xml) = fs::read_to_string(&manifest_path) else {
        return (None, None, None);
    };

    let display_name = extract_xml_tag_value(&xml, "DisplayName")
        .or_else(|| extract_xml_attr(&xml, "DisplayName"));
    let logo_data_url = extract_xml_tag_value(&xml, "Logo")
        .or_else(|| extract_xml_attr(&xml, "Square150x150Logo"))
        .or_else(|| extract_xml_attr(&xml, "Square44x44Logo"))
        .and_then(|rel| resolve_appx_logo_data_url(root, &rel));
    let executable = extract_xml_attr(&xml, "Executable");

    (display_name, logo_data_url, executable)
}

/// Supplements `autorunsc` with UWP `StartupTask` entries stored under `SystemAppData`.
pub fn scan_uwp_startup_items() -> Vec<StartupItem> {
    let mut items = Vec::new();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let package_paths = read_uwp_package_paths(&hkcu);
    let system_app_data_path =
        r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";

    let Ok(app_data_key) = hkcu.open_subkey(system_app_data_path) else {
        return items;
    };

    for pkg_name in app_data_key.enum_keys().flatten() {
        let Ok(pkg_key) = app_data_key.open_subkey(&pkg_name) else {
            continue;
        };

        for task_id in pkg_key.enum_keys().flatten() {
            let Ok(task_key) = pkg_key.open_subkey(&task_id) else {
                continue;
            };

            let Ok(state) = task_key.get_value::<u32, _>("State") else {
                continue;
            };

            // State: 0/1 = Disabled, 2/3 = Enabled
            let enabled = state == 2 || state == 3;
            let entry_location = format!(r"HKCU\{system_app_data_path}\{pkg_name}\{task_id}");

            let short_pkg_name = pkg_name
                .split('_')
                .next()
                .unwrap_or(&pkg_name)
                .to_string();

            let pkg_prefix = pkg_name.split('_').next().unwrap_or(&pkg_name);
            let install_root = package_paths
                .get(&pkg_prefix.to_ascii_lowercase())
                .cloned()
                .unwrap_or_default();

            let (manifest_name, manifest_logo, manifest_exe) =
                read_appx_manifest_metadata(&install_root);

            let resolved_image_path = if !install_root.is_empty() {
                let root_p = Path::new(&install_root);
                if let Some(ref exe_rel) = manifest_exe {
                    let cand = root_p.join(exe_rel);
                    if cand.is_file() {
                        cand.to_string_lossy().to_string()
                    } else {
                        install_root.clone()
                    }
                } else {
                    let copilot_exe = root_p.join("copilotapp.exe");
                    if copilot_exe.is_file() {
                        copilot_exe.to_string_lossy().to_string()
                    } else {
                        install_root.clone()
                    }
                }
            } else {
                String::new()
            };

            let display_name = if let Some(pretty) = manifest_name {
                pretty
            } else if short_pkg_name.eq_ignore_ascii_case("Microsoft.MicrosoftOfficeHub")
                && resolved_image_path.to_ascii_lowercase().contains("copilot")
            {
                "Copilot".to_string()
            } else if task_id.eq_ignore_ascii_case("StartupTask")
                || task_id.eq_ignore_ascii_case(&short_pkg_name)
            {
                short_pkg_name.clone()
            } else {
                format!("{short_pkg_name} ({task_id})")
            };

            let is_verified_microsoft = pkg_name.starts_with("Microsoft.")
                || pkg_name.starts_with("MicrosoftWindows.")
                || pkg_name.starts_with("Windows.");
            let is_system_microsoft = is_verified_microsoft
                && !is_consumer_microsoft_app(
                    &display_name,
                    &entry_location,
                    &resolved_image_path,
                );

            let publisher = if is_verified_microsoft {
                "Microsoft Corporation".to_string()
            } else {
                String::new()
            };

            let description = format!("Microsoft Store 应用 · {short_pkg_name} ({task_id})");
            let launch_string = match manifest_exe {
                Some(exe) => format!("shell:AppsFolder\\{pkg_name}!{task_id} [{exe}]"),
                None => format!("shell:AppsFolder\\{pkg_name}!{task_id}"),
            };

            let (risk_level, risk_reason, can_disable) = assess_risk(
                StartupCategory::StoreApp,
                &entry_location,
                &display_name,
                is_verified_microsoft,
            );
            let (advice, tags, advice_reason) = assess_triage(
                StartupCategory::StoreApp,
                &entry_location,
                &display_name,
                &description,
                &publisher,
                &resolved_image_path,
                &launch_string,
                is_verified_microsoft,
                false,
                risk_level,
            );

            items.push(StartupItem {
                id: StartupItem::compute_id(&entry_location, &task_id),
                name: display_name,
                enabled,
                category: StartupCategory::StoreApp,
                item_group: ItemGroup::App,
                category_label: StartupCategory::StoreApp.label_zh().to_string(),
                raw_category: "StoreApp".to_string(),
                entry_location,
                description,
                publisher,
                signer: if is_verified_microsoft {
                    "(Verified) Microsoft Store".to_string()
                } else {
                    "Microsoft Store Package".to_string()
                },
                is_verified_microsoft,
                is_system_microsoft,
                file_missing: false,
                image_path: resolved_image_path,
                launch_string,
                icon_base64: manifest_logo,
                risk_level,
                risk_reason,
                can_disable,
                in_blacklist: false,
                advice,
                advice_reason,
                tags,
            });
        }
    }

    items
}

fn read_uwp_package_paths(hkcu: &RegKey) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let repo_path =
        r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
    let Ok(repo_key) = hkcu.open_subkey(repo_path) else {
        return map;
    };

    for full_name in repo_key.enum_keys().flatten() {
        let Ok(sub) = repo_key.open_subkey(&full_name) else {
            continue;
        };
        if let Ok(root_folder) = sub.get_value::<String, _>("PackageRootFolder") {
            let prefix = full_name.split('_').next().unwrap_or(&full_name);
            map.insert(prefix.to_ascii_lowercase(), root_folder);
        }
    }
    map
}

fn hydrate_icons_and_blacklist(items: &mut [StartupItem], blacklist_ids: &HashSet<String>) {
    for item in items.iter_mut() {
        item.in_blacklist = blacklist_ids.contains(&item.id);
        // Skip icon extraction for kernel drivers (.sys) and StoreApps that already loaded their AppxManifest PNG logo
        if item.category != StartupCategory::Driver
            && item.icon_base64.is_none()
            && !item.image_path.is_empty()
        {
            item.icon_base64 = get_icon_data_url(&item.image_path);
        }
    }
}

/// Runs the `autorunsc` sidecar silently, parses UTF-16 CSV, merges UWP items, and extracts icons.
pub async fn scan_with_sidecar(
    app: &tauri::AppHandle,
    mode: ScanMode,
) -> Result<ScanSummary, String> {
    let started = Instant::now();
    let args = build_autorunsc_args(mode);

    // Note: Do NOT use `.output().await` here! `tauri-plugin-shell`'s `output()` appends a
    // single `0x0A` byte after every 8KB `CommandEvent::Stdout` chunk even when `set_raw_out(true)`
    // is enabled, which breaks UTF-16 LE 2-byte alignment mid-stream. Collect raw chunks via `.spawn()`.
    let (mut rx, _child) = app
        .shell()
        .sidecar("autorunsc")
        .map_err(|e| format!("Failed to locate autorunsc sidecar: {e}"))?
        .args(args)
        .set_raw_out(true)
        .spawn()
        .map_err(|e| format!("Failed to spawn autorunsc sidecar: {e}"))?;

    let mut raw_stdout = Vec::new();
    let mut raw_stderr = Vec::new();
    let mut exit_code: Option<i32> = None;

    while let Some(event) = rx.recv().await {
        match event {
            CommandEvent::Stdout(chunk) => raw_stdout.extend_from_slice(&chunk),
            CommandEvent::Stderr(chunk) => raw_stderr.extend_from_slice(&chunk),
            CommandEvent::Terminated(payload) => {
                exit_code = payload.code;
            }
            CommandEvent::Error(err) => {
                return Err(format!("autorunsc pipe error: {err}"));
            }
            _ => {}
        }
    }

    if raw_stdout.is_empty() && exit_code != Some(0) {
        let stderr = decode_autorunsc_bytes(&raw_stderr);
        return Err(format!(
            "autorunsc exited with status {:?}: {}",
            exit_code,
            stderr.trim()
        ));
    }

    let (mut items, tray_apps) = tauri::async_runtime::spawn_blocking(
        move || -> Result<(Vec<StartupItem>, Vec<core_engine::TrayAppItem>), String> {
            let csv_text = decode_autorunsc_bytes(&raw_stdout);
            let mut parsed = parse_autorunsc_csv(&csv_text)?;
            parsed.extend(scan_uwp_startup_items());
            let mut parsed = deduplicate_items(parsed);

            let data_dir = storage::resolve_data_dir(None);
            let blacklist_ids: HashSet<String> = storage::load_blacklist(&data_dir)
                .into_iter()
                .map(|b| b.item_id)
                .collect();

            hydrate_icons_and_blacklist(&mut parsed, &blacklist_ids);
            let tray_apps = tray::scan_live_tray_apps(&parsed);
            Ok((parsed, tray_apps))
        },
    )
    .await
    .map_err(|e| format!("Background scan worker panicked: {e}"))??;

    // Sort: enabled items first, then non-driver items, then alphabetically by name
    items.sort_by(|a, b| {
        b.enabled
            .cmp(&a.enabled)
            .then_with(|| {
                (a.category == StartupCategory::Driver).cmp(&(b.category == StartupCategory::Driver))
            })
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });

    let total_count = items.len();
    let microsoft_count = items.iter().filter(|i| i.is_system_microsoft).count();
    let driver_count = items
        .iter()
        .filter(|i| i.category == StartupCategory::Driver)
        .count();
    let blacklist_count = items.iter().filter(|i| i.in_blacklist).count();
    let app_count = items
        .iter()
        .filter(|i| i.item_group == ItemGroup::App)
        .count();
    let process_count = items
        .iter()
        .filter(|i| i.item_group == ItemGroup::Process)
        .count();
    let orphaned_count = items.iter().filter(|i| i.file_missing && i.enabled).count();
    let recommended_disable_count = items
        .iter()
        .filter(|i| {
            i.enabled
                && matches!(
                    i.advice,
                    CleanupAdvice::DisableOrphaned | CleanupAdvice::DisableRecommended
                )
        })
        .count();
    let elapsed_ms = started.elapsed().as_millis() as u64;

    Ok(ScanSummary {
        items,
        tray_apps,
        elapsed_ms,
        scan_mode: mode,
        total_count,
        microsoft_count,
        driver_count,
        blacklist_count,
        app_count,
        process_count,
        orphaned_count,
        recommended_disable_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    fn encode_utf16_le(text: &str, with_bom: bool) -> Vec<u8> {
        let mut bytes = Vec::new();
        if with_bom {
            bytes.extend_from_slice(&[0xFF, 0xFE]);
        }
        for unit in text.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn build_args_uses_concatenated_lts_without_commas() {
        let fast = build_autorunsc_args(ScanMode::Fast);
        assert_eq!(
            fast,
            vec!["-accepteula", "-nobanner", "-c", "-s", "-a", "lts"]
        );
        let deep = build_autorunsc_args(ScanMode::Deep);
        assert_eq!(deep, vec!["-accepteula", "-nobanner", "-c", "-s", "-a", "*"]);
    }

    #[test]
    fn decode_handles_utf16_le_with_and_without_bom() {
        let sample = "\"Time\",\"Entry Location\",\"Entry\"\r\n\"2026\",\"HKCU\\Run\",\"TestApp\"\r\n";
        let with_bom = encode_utf16_le(sample, true);
        let without_bom = encode_utf16_le(sample, false);

        assert_eq!(decode_autorunsc_bytes(&with_bom), sample);
        assert_eq!(decode_autorunsc_bytes(&without_bom), sample);
    }

    #[test]
    fn decode_handles_utf8_bom() {
        let mut raw = vec![0xEF, 0xBB, 0xBF];
        raw.extend_from_slice(b"Time,Entry\n2026,Test\n");
        assert_eq!(decode_autorunsc_bytes(&raw), "Time,Entry\n2026,Test\n");
    }

    #[test]
    fn parse_csv_handles_sections_microsoft_signer_and_categories() {
        let csv = concat!(
            "\"Time\",\"Entry Location\",\"Entry\",\"Enabled\",\"Category\",\"Description\",\"Publisher\",\"Image Path\",\"Launch String\",\"Signer\"\n",
            "\"\",\"HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run\",\"\",\"\",\"Logon\",\"\",\"\",\"\",\"\",\"\"\n",
            "\"2026-01-01\",\"HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run\",\"SecurityHealth\",\"enabled\",\"Logon\",\"Windows Security notification icon\",\"Microsoft Corporation\",\"C:\\Windows\\System32\\SecurityHealthSystray.exe\",\"C:\\Windows\\System32\\SecurityHealthSystray.exe\",\"(Verified) Microsoft Windows\"\n",
            "\"2026-01-01\",\"Task Scheduler\",\"\\Custom\\MyUpdater\",\"disabled\",\"Scheduled Tasks\",\"Updater\",\"Example Inc\",\"C:\\Program Files\\Example\\upd.exe\",\"upd.exe --silent\",\"(Not Verified) Example Inc\"\n",
            "\"2026-01-01\",\"HKLM\\System\\CurrentControlSet\\Services\",\"1394ohci\",\"enabled\",\"Drivers\",\"1394 OHCI\",\"Microsoft\",\"C:\\Windows\\System32\\drivers\\1394ohci.sys\",\"\",\"(Verified) Microsoft Windows\"\n"
        );

        let items = parse_autorunsc_csv(csv).expect("CSV should parse");
        assert_eq!(items.len(), 3);

        assert_eq!(items[0].name, "SecurityHealth");
        assert!(items[0].enabled);
        assert!(items[0].is_verified_microsoft);
        assert_eq!(items[0].category, StartupCategory::BootLogon);
        assert_eq!(items[0].category_label, "开机自启");
        assert!(items[0].can_disable);

        assert_eq!(items[1].name, r"\Custom\MyUpdater");
        assert!(!items[1].enabled);
        assert!(!items[1].is_verified_microsoft);
        assert_eq!(items[1].category, StartupCategory::ScheduledTask);
        assert_eq!(items[1].category_label, "计划任务");
        assert!(items[1].can_disable);

        assert_eq!(items[2].name, "1394ohci");
        assert_eq!(items[2].category, StartupCategory::Driver);
        assert_eq!(items[2].category_label, "系统驱动");
        assert!(!items[2].can_disable);
    }

    #[test]
    fn chunked_utf16_le_reassembly_without_newline_injection_parses_cleanly() {
        let mut csv = String::from(
            "\"Time\",\"Entry Location\",\"Entry\",\"Enabled\",\"Category\",\"Description\",\"Publisher\",\"Image Path\",\"Launch String\",\"Signer\"\r\n",
        );
        for idx in 0..80 {
            csv.push_str(&format!(
                "\"2026-01-01\",\"HKCU\\\\Run\",\"App_{idx}_中文\",\"enabled\",\"Logon\",\"Desc\",\"Pub\",\"C:\\\\App\\\\app.exe\",\"app.exe\",\"(Verified) Pub\"\r\n"
            ));
        }

        let encoded = encode_utf16_le(&csv, true);
        assert!(encoded.len() > 16_384);

        // Simulate BufReader chunks split across odd boundaries (e.g., 4095 / 8191 bytes)
        let mut reassembled = Vec::with_capacity(encoded.len());
        for chunk in encoded.chunks(4095) {
            reassembled.extend_from_slice(chunk);
        }

        let decoded = decode_autorunsc_bytes(&reassembled);
        let parsed = parse_autorunsc_csv(&decoded).expect("Reassembled UTF-16 LE CSV should parse");
        assert_eq!(parsed.len(), 80);
    }

    #[test]
    fn real_autorunsc_binary_produces_valid_utf16_csv_items() {
        let bin_name = if cfg!(target_arch = "aarch64") {
            "autorunsc-aarch64-pc-windows-msvc.exe"
        } else {
            "autorunsc-x86_64-pc-windows-msvc.exe"
        };
        let sidecar_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("binaries")
            .join(bin_name);

        assert!(
            sidecar_path.exists(),
            "Sidecar missing at {}. Run scripts/fetch-sidecar.ps1 first.",
            sidecar_path.display()
        );

        for mode in [ScanMode::Fast, ScanMode::Deep] {
            let output = Command::new(&sidecar_path)
                .args(build_autorunsc_args(mode))
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .expect("Failed to launch autorunsc binary");

            assert!(
                !output.stdout.is_empty(),
                "autorunsc ({mode:?}) returned empty stdout; stderr={}",
                decode_autorunsc_bytes(&output.stderr)
            );

            let decoded = decode_autorunsc_bytes(&output.stdout);
            let items = parse_autorunsc_csv(&decoded)
                .unwrap_or_else(|e| panic!("Real autorunsc ({mode:?}) CSV parsing failed: {e}"));
            println!(
                "[real_autorunsc_test:{mode:?}] decoded {} chars, parsed {} startup items, uwp_items={}",
                decoded.len(),
                items.len(),
                scan_uwp_startup_items().len()
            );
            assert!(
                !items.is_empty(),
                "Expected at least 1 startup item from real autorunsc ({mode:?}) scan"
            );
        }
    }

    #[test]
    fn uwp_copilot_resolves_display_name_and_exempts_system_filter() {
        let mut uwp = scan_uwp_startup_items();
        hydrate_icons_and_blacklist(&mut uwp, &HashSet::new());
        for item in &uwp {
            println!(
                "[uwp_test] name='{}' sys_ms={} logo={} img={}",
                item.name,
                item.is_system_microsoft,
                item.icon_base64.is_some(),
                item.image_path
            );
        }
        if let Some(copilot) = uwp
            .iter()
            .find(|i| i.entry_location.to_ascii_lowercase().contains("microsoftofficehub"))
        {
            assert_eq!(copilot.name, "Copilot");
            assert!(!copilot.is_system_microsoft);
            assert!(
                copilot
                    .icon_base64
                    .as_deref()
                    .is_some_and(|s| s.starts_with("data:image/png;base64,")),
                "Expected PNG icon data URL for Copilot"
            );
        }
    }

    #[test]
    fn parse_csv_deduplicates_duplicate_ids_and_protects_uso_task() {
        let csv = concat!(
            "\"Time\",\"Entry Location\",\"Entry\",\"Enabled\",\"Category\",\"Description\",\"Publisher\",\"Image Path\",\"Launch String\",\"Signer\"\n",
            "\"2026-01-01\",\"HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run\",\"Gemini\",\"disabled\",\"Logon\",\"Gemini Launcher\",\"Google LLC\",\"C:\\Users\\Test\\AppData\\Local\\Google\\Gemini\\GeminiAppLauncher.exe\",\"GeminiAppLauncher.exe\",\"(Verified) Google LLC\"\n",
            "\"2026-01-02\",\"HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run\",\"Gemini\",\"enabled\",\"Logon\",\"Gemini Launcher\",\"Google LLC\",\"C:\\Users\\Test\\AppData\\Local\\Google\\Gemini\\GeminiAppLauncher.exe\",\"GeminiAppLauncher.exe\",\"(Verified) Google LLC\"\n",
            "\"2026-01-01\",\"Task Scheduler\",\"\\Microsoft\\Windows\\UpdateOrchestrator\\USO_UxBroker\",\"enabled\",\"Scheduled Tasks\",\"USO\",\"\",\"File not found: C:\\Windows\\system32\\usoclient.exe\",\"\",\"\"\n"
        );

        let items = parse_autorunsc_csv(csv).expect("CSV should parse");
        assert_eq!(items.len(), 2);

        let gemini = items.iter().find(|i| i.name == "Gemini").unwrap();
        assert!(gemini.enabled);

        let uso = items
            .iter()
            .find(|i| i.name == r"\Microsoft\Windows\UpdateOrchestrator\USO_UxBroker")
            .unwrap();
        assert!(uso.is_system_microsoft);
        assert_eq!(uso.risk_level, core_engine::RiskLevel::SystemProtected);
        assert!(!uso.can_disable);
    }
}
