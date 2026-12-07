use std::fs;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use crate::disabler::{
    decode_console_bytes, disable_item, is_item_resurrected, DisablerError, CREATE_NO_WINDOW,
};
use crate::models::{GuardRunReport, GuardStatus, RiskLevel, StartupItem};
use crate::storage::{self, now_unix_secs};

pub const GUARD_TASK_NAME: &str = r"\StartupCleanerGuard";

fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn encode_utf16_le_with_bom(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 2 + 2);
    out.extend_from_slice(&[0xFF, 0xFE]);
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

/// Checks whether the `\StartupCleanerGuard` scheduled task exists.
pub fn is_guard_task_registered() -> bool {
    Command::new("schtasks.exe")
        .args(["/Query", "/TN", GUARD_TASK_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Builds current status summary for the anti-resurrection guard.
pub fn get_guard_status(data_dir: &Path, guard_exe_path: Option<String>) -> GuardStatus {
    let blacklist = storage::load_blacklist(data_dir);
    let last_run = storage::load_guard_log(data_dir);
    GuardStatus {
        task_registered: is_guard_task_registered(),
        blacklist_count: blacklist.len(),
        last_run,
        guard_exe_path,
        data_dir: data_dir.to_string_lossy().to_string(),
    }
}

/// Registers an AtLogOn + HighestAvailable Windows Scheduled Task running `CleanerGuard.exe`.
pub fn register_guard_task(guard_exe_path: &Path, data_dir: &Path) -> Result<(), DisablerError> {
    if !guard_exe_path.is_file() {
        return Err(DisablerError::NotFound(format!(
            "CleanerGuard.exe 未找到: {}",
            guard_exe_path.display()
        )));
    }

    let exe_escaped = xml_escape(&guard_exe_path.to_string_lossy());
    let dir_escaped = xml_escape(&data_dir.to_string_lossy());

    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>StartupCleaner</Author>
    <Description>Silent logon guard that prevents blacklisted startup entries from resurrecting after software updates.</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>true</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT1M</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{exe_escaped}</Command>
      <Arguments>--data-dir "{dir_escaped}"</Arguments>
    </Exec>
  </Actions>
</Task>
"#
    );

    let tmp_xml = std::env::temp_dir().join(format!(
        "StartupCleanerGuard_{}.xml",
        std::process::id()
    ));
    fs::write(&tmp_xml, encode_utf16_le_with_bom(&xml))?;

    let xml_arg = tmp_xml.to_string_lossy().to_string();
    let output = Command::new("schtasks.exe")
        .args(["/Create", "/TN", GUARD_TASK_NAME, "/XML", &xml_arg, "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let _ = fs::remove_file(&tmp_xml);
    let output = output?;

    if !output.status.success() {
        let msg = format!(
            "{} {}",
            decode_console_bytes(&output.stdout),
            decode_console_bytes(&output.stderr)
        );
        if msg.to_ascii_lowercase().contains("access is denied")
            || msg.contains("拒绝访问")
            || output.status.code() == Some(5)
        {
            return Err(DisablerError::AccessDenied(msg.trim().to_string()));
        }
        return Err(DisablerError::CommandFailed(msg.trim().to_string()));
    }

    Ok(())
}

/// Removes the `\StartupCleanerGuard` scheduled task if present.
pub fn unregister_guard_task() -> Result<(), DisablerError> {
    if !is_guard_task_registered() {
        return Ok(());
    }

    let output = Command::new("schtasks.exe")
        .args(["/Delete", "/TN", GUARD_TASK_NAME, "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;

    if !output.status.success() {
        let msg = format!(
            "{} {}",
            decode_console_bytes(&output.stdout),
            decode_console_bytes(&output.stderr)
        );
        if msg.to_ascii_lowercase().contains("access is denied")
            || msg.contains("拒绝访问")
            || output.status.code() == Some(5)
        {
            return Err(DisablerError::AccessDenied(msg.trim().to_string()));
        }
        return Err(DisablerError::CommandFailed(msg.trim().to_string()));
    }

    Ok(())
}

/// Executes one fast anti-resurrection sweep over `blacklist.json` and writes `guard_log.json`.
pub fn run_guard_cycle(data_dir: &Path) -> GuardRunReport {
    let started = Instant::now();
    let blacklist = storage::load_blacklist(data_dir);
    let checked_count = blacklist.len();
    let mut blocked_items = Vec::new();
    let mut errors = Vec::new();

    for entry in &blacklist {
        if !is_item_resurrected(entry) {
            continue;
        }

        let item = StartupItem {
            id: entry.item_id.clone(),
            name: entry.name.clone(),
            enabled: true,
            category: entry.category,
            item_group: entry.category.group(),
            category_label: entry.category.label_zh().to_string(),
            raw_category: String::new(),
            entry_location: entry.entry_location.clone(),
            description: String::new(),
            publisher: entry.publisher.clone(),
            signer: String::new(),
            is_verified_microsoft: false,
            is_system_microsoft: false,
            file_missing: false,
            image_path: entry.image_path.clone(),
            launch_string: String::new(),
            icon_base64: None,
            risk_level: RiskLevel::Safe,
            risk_reason: None,
            can_disable: true,
            in_blacklist: true,
            advice: crate::models::CleanupAdvice::DisableRecommended,
            advice_reason: None,
            tags: Vec::new(),
        };

        match disable_item(&item, data_dir, "CleanerGuard 自动拦截") {
            Ok(_) => blocked_items.push(entry.name.clone()),
            Err(err) => errors.push(format!("{}: {err}", entry.name)),
        }
    }

    let report = GuardRunReport {
        timestamp_unix: now_unix_secs(),
        elapsed_ms: started.elapsed().as_millis() as u64,
        checked_count,
        blocked_items,
        errors,
    };

    let _ = storage::save_guard_log(data_dir, &report);
    report
}
