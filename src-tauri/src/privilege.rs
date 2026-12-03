use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use core_engine::disabler::CREATE_NO_WINDOW;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Returns `true` if the current process is running with UAC administrator elevation.
pub fn is_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }

        let mut elevation = TOKEN_ELEVATION::default();
        let mut return_length = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut _),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut return_length,
        )
        .is_ok();

        let _ = CloseHandle(token);
        ok && elevation.TokenIsElevated != 0
    }
}

/// Triggers a UAC elevation prompt to relaunch the current executable as Administrator.
pub fn relaunch_as_admin() -> Result<(), String> {
    let exe_path = std::env::current_exe()
        .map_err(|e| format!("无法获取当前程序路径: {e}"))?;
    let exe_wide: Vec<u16> = exe_path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    let result = unsafe {
        ShellExecuteW(
            None,
            w!("runas"),
            PCWSTR(exe_wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };

    if (result.0 as isize) <= 32 {
        return Err("未能获取管理员授权（用户取消或被系统策略阻止）".to_string());
    }

    std::process::exit(0);
}

/// Opens Windows File Explorer and highlights the target file or directory.
pub fn reveal_in_explorer(raw_path: &str) -> Result<(), String> {
    let trimmed = raw_path.trim().trim_matches('"');
    if trimmed.is_empty() {
        return Err("路径为空".to_string());
    }

    let p = Path::new(trimmed);
    if !p.exists() {
        if let Some(parent) = p.parent() {
            if parent.exists() {
                Command::new("explorer.exe")
                    .arg(parent)
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()
                    .map_err(|e| format!("打开资源管理器失败: {e}"))?;
                return Ok(());
            }
        }
        return Err(format!("文件或目录不存在: {trimmed}"));
    }

    if p.is_file() {
        Command::new("explorer.exe")
            .arg(format!("/select,\"{trimmed}\""))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("打开资源管理器失败: {e}"))?;
    } else {
        Command::new("explorer.exe")
            .arg(trimmed)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("打开资源管理器失败: {e}"))?;
    }

    Ok(())
}
