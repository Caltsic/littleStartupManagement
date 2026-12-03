use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::{ImageFormat, RgbaImage};
use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::{OnceLock, RwLock};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{S_FALSE, S_OK};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, HBITMAP, HDC,
};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_NORMAL, FILE_FLAGS_AND_ATTRIBUTES};
use windows::Win32::System::Com::{
    CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
};
use windows::Win32::UI::Shell::{
    SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_USEFILEATTRIBUTES,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

static ICON_CACHE: OnceLock<RwLock<HashMap<String, Option<String>>>> = OnceLock::new();

fn icon_cache() -> &'static RwLock<HashMap<String, Option<String>>> {
    ICON_CACHE.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Cleans an `Image Path` string from `autorunsc` and expands common Windows environment variables.
pub fn clean_executable_path(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    if s.is_empty() {
        return None;
    }

    // Autorunsc prefixes missing binaries with "File not found: "
    if let Some(rest) = strip_prefix_ignore_ascii_case(s, "file not found:") {
        s = rest.trim();
    }

    // Strip surrounding quotes if present
    let s = s.trim_matches('"').trim();
    if s.is_empty() {
        return None;
    }

    let expanded = expand_windows_env_vars(s);
    if expanded.is_empty() {
        None
    } else {
        Some(expanded)
    }
}

fn strip_prefix_ignore_ascii_case<'a>(input: &'a str, prefix: &str) -> Option<&'a str> {
    let prefix_len = prefix.len();
    if input.len() >= prefix_len && input.is_char_boundary(prefix_len) {
        if input[..prefix_len].eq_ignore_ascii_case(prefix) {
            return Some(&input[prefix_len..]);
        }
    }
    None
}

fn expand_windows_env_vars(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after_start = &rest[start + 1..];
        if let Some(end) = after_start.find('%') {
            let var_name = &after_start[..end];
            if !var_name.is_empty() {
                if let Some(val) = lookup_env_case_insensitive(var_name) {
                    out.push_str(&val);
                    rest = &after_start[end + 1..];
                    continue;
                }
            }
            out.push('%');
            out.push_str(var_name);
            out.push('%');
            rest = &after_start[end + 1..];
        } else {
            out.push('%');
            out.push_str(after_start);
            rest = "";
            break;
        }
    }
    out.push_str(rest);

    // Handle kernel-style SystemRoot prefix sometimes emitted for drivers/services
    if let Some(tail) = strip_prefix_ignore_ascii_case(&out, r"\systemroot\") {
        if let Some(sys_root) = lookup_env_case_insensitive("SystemRoot") {
            return format!("{}\\{}", sys_root.trim_end_matches('\\'), tail);
        }
    }
    if let Some(tail) = strip_prefix_ignore_ascii_case(&out, r"system32\") {
        if let Some(sys_root) = lookup_env_case_insensitive("SystemRoot") {
            return format!("{}\\System32\\{}", sys_root.trim_end_matches('\\'), tail);
        }
    }

    out
}

fn lookup_env_case_insensitive(name: &str) -> Option<String> {
    std::env::var(name).ok().or_else(|| {
        std::env::vars()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v)
    })
}

/// Extracts and caches a `data:image/png;base64,...` icon URL for the given target path.
pub fn get_icon_data_url(raw_image_path: &str) -> Option<String> {
    let cleaned = clean_executable_path(raw_image_path)?;
    let cache_key = cleaned.to_ascii_lowercase();

    if let Ok(guard) = icon_cache().read() {
        if let Some(cached) = guard.get(&cache_key) {
            return cached.clone();
        }
    }

    let extracted = extract_file_icon_png_data_url(&cleaned);

    if let Ok(mut guard) = icon_cache().write() {
        guard.insert(cache_key, extracted.clone());
    }

    extracted
}

struct ComGuard {
    should_uninit: bool,
}

impl ComGuard {
    fn init() -> Self {
        let hr = unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)
        };
        Self {
            should_uninit: hr == S_OK || hr == S_FALSE,
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe { CoUninitialize() };
        }
    }
}

struct IconGuard(HICON);
impl Drop for IconGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = DestroyIcon(self.0);
            }
        }
    }
}

struct BitmapGuard(HBITMAP, HBITMAP);
impl Drop for BitmapGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_invalid() {
                let _ = DeleteObject(self.0);
            }
            if !self.1.is_invalid() {
                let _ = DeleteObject(self.1);
            }
        }
    }
}

struct DcGuard(HDC);
impl Drop for DcGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = DeleteDC(self.0);
            }
        }
    }
}

fn extract_file_icon_png_data_url(cleaned_path: &str) -> Option<String> {
    let _com = ComGuard::init();

    let exists = Path::new(cleaned_path).exists();
    let lower = cleaned_path.to_ascii_lowercase();
    let (flags, file_attrs) = if exists {
        (SHGFI_ICON | SHGFI_LARGEICON, FILE_FLAGS_AND_ATTRIBUTES(0))
    } else if lower.ends_with(".exe") || lower.ends_with(".dll") {
        (
            SHGFI_ICON | SHGFI_LARGEICON | SHGFI_USEFILEATTRIBUTES,
            FILE_ATTRIBUTE_NORMAL,
        )
    } else {
        return None;
    };

    let wide_path: Vec<u16> = cleaned_path
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut shfi = SHFILEINFOW::default();
        let res = SHGetFileInfoW(
            PCWSTR(wide_path.as_ptr()),
            file_attrs,
            Some(&mut shfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags,
        );

        if res == 0 || shfi.hIcon.is_invalid() {
            return None;
        }
        let _icon_guard = IconGuard(shfi.hIcon);

        let mut icon_info = ICONINFO::default();
        if GetIconInfo(shfi.hIcon, &mut icon_info).is_err() {
            return None;
        }
        let _bmp_guard = BitmapGuard(icon_info.hbmColor, icon_info.hbmMask);

        if icon_info.hbmColor.is_invalid() {
            return None;
        }

        let hdc = CreateCompatibleDC(None);
        if hdc.is_invalid() {
            return None;
        }
        let _dc_guard = DcGuard(hdc);

        let mut bmp_info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                ..Default::default()
            },
            ..Default::default()
        };

        if GetDIBits(
            hdc,
            icon_info.hbmColor,
            0,
            0,
            None,
            &mut bmp_info,
            DIB_RGB_COLORS,
        ) == 0
        {
            return None;
        }

        let width = bmp_info.bmiHeader.biWidth;
        let height = bmp_info.bmiHeader.biHeight.abs();
        if width <= 0 || height <= 0 || width > 512 || height > 512 {
            return None;
        }

        // Negative height requests top-down DIB scanlines
        bmp_info.bmiHeader.biWidth = width;
        bmp_info.bmiHeader.biHeight = -height;
        bmp_info.bmiHeader.biPlanes = 1;
        bmp_info.bmiHeader.biBitCount = 32;
        bmp_info.bmiHeader.biCompression = BI_RGB.0;
        bmp_info.bmiHeader.biSizeImage = 0;

        let buf_len = (width as usize) * (height as usize) * 4;
        let mut pixels = vec![0u8; buf_len];

        let rows = GetDIBits(
            hdc,
            icon_info.hbmColor,
            0,
            height as u32,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut bmp_info,
            DIB_RGB_COLORS,
        );
        if rows == 0 {
            return None;
        }

        // Convert BGRA -> RGBA
        for px in pixels.chunks_exact_mut(4) {
            px.swap(0, 2);
        }

        // Legacy 24-bit icons produce zeroed alpha bytes; reconstruct alpha from hbmMask when available
        if pixels.chunks_exact(4).all(|px| px[3] == 0) {
            let mut mask_applied = false;
            if !icon_info.hbmMask.is_invalid() {
                let mut mask_pixels = vec![0u8; buf_len];
                let mask_rows = GetDIBits(
                    hdc,
                    icon_info.hbmMask,
                    0,
                    height as u32,
                    Some(mask_pixels.as_mut_ptr() as *mut _),
                    &mut bmp_info,
                    DIB_RGB_COLORS,
                );
                if mask_rows > 0 {
                    for (px, mask_px) in pixels.chunks_exact_mut(4).zip(mask_pixels.chunks_exact(4))
                    {
                        // White (255) in AND mask denotes transparent background
                        px[3] = if mask_px[0] > 127 { 0 } else { 255 };
                    }
                    mask_applied = true;
                }
            }
            if !mask_applied {
                for px in pixels.chunks_exact_mut(4) {
                    px[3] = if px[0] == 0 && px[1] == 0 && px[2] == 0 {
                        0
                    } else {
                        255
                    };
                }
            }
        }

        let img = RgbaImage::from_raw(width as u32, height as u32, pixels)?;
        let mut png_bytes = Vec::new();
        img.write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
            .ok()?;

        let b64 = STANDARD.encode(&png_bytes);
        Some(format!("data:image/png;base64,{b64}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_executable_path_strips_quotes_and_expands_env() {
        let cleaned = clean_executable_path(r#"File not found: "%SystemRoot%\System32\notepad.exe""#);
        let expected = format!(
            "{}\\System32\\notepad.exe",
            std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string())
        );
        assert_eq!(cleaned.as_deref(), Some(expected.as_str()));
    }

    #[test]
    fn extract_notepad_icon_returns_valid_png_data_url() {
        let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
        let notepad = format!(r"{sys_root}\System32\notepad.exe");
        let icon = get_icon_data_url(&notepad);
        assert!(icon.is_some(), "Expected icon for {notepad}");
        let url = icon.unwrap();
        assert!(
            url.starts_with("data:image/png;base64,iVBOR"),
            "Unexpected icon prefix: {}",
            &url[..url.len().min(40)]
        );
    }
}
