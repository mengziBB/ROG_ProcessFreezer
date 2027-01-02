use crate::win32::{
    self, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, MOD_ALT, MOD_CONTROL, MOD_SHIFT,
    REG_SZ, VK_F11,
};
use std::fs;
use std::path::{Path, PathBuf};

pub const AUTO_START_REG_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const AUTO_START_VALUE_NAME: &str = "ROG_ProcessFreezer-rs";

#[derive(Clone, Debug)]
pub struct HotkeyConfig {
    pub mods: u32,
    pub vk: u32,
    pub text: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            mods: MOD_CONTROL | MOD_SHIFT,
            vk: VK_F11,
            text: "Ctrl+Shift+F11".to_string(),
        }
    }
}

pub fn hotkey_config_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("hotkey.cfg");
        }
    }
    PathBuf::from("hotkey.cfg")
}

pub fn load_hotkey_config(path: &Path) -> HotkeyConfig {
    let default = HotkeyConfig::default();
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return default,
    };
    let lines: Vec<&str> = content.lines().map(|l| l.trim()).collect();
    if lines.len() >= 3 {
        if let (Ok(mods), Ok(vk)) = (lines[0].parse::<u32>(), lines[1].parse::<u32>()) {
            if vk > 0 && vk <= 0xFF {
                let mods = mods & (MOD_CONTROL | MOD_SHIFT | MOD_ALT);
                let text = if lines[2].is_empty() {
                    default.text.clone()
                } else {
                    lines[2].to_string()
                };
                return HotkeyConfig { mods, vk, text };
            }
        }
    }
    default
}

pub fn save_hotkey_config(path: &Path, cfg: &HotkeyConfig) {
    let content = format!("{}\r\n{}\r\n{}", cfg.mods, cfg.vk, cfg.text);
    // 先写临时文件再原子替换，避免断电/崩溃留下半截 hotkey.cfg
    let tmp = path.with_extension("cfg.tmp");
    if fs::write(&tmp, content.as_bytes()).is_ok() {
        if fs::rename(&tmp, path).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    }
}

pub fn format_hotkey_text(mods: u32, vk: u32) -> String {
    let mut parts: Vec<String> = Vec::new();
    if mods & MOD_CONTROL != 0 {
        parts.push("Ctrl".to_string());
    }
    if mods & MOD_SHIFT != 0 {
        parts.push("Shift".to_string());
    }
    if mods & MOD_ALT != 0 {
        parts.push("Alt".to_string());
    }
    parts.push(format_key_name(vk));
    parts.join("+")
}

pub fn format_key_name(vk: u32) -> String {
    match vk {
        0x08 => "Back".to_string(),
        0x09 => "Tab".to_string(),
        0x0D => "Enter".to_string(),
        0x14 => "CapsLock".to_string(),
        0x1B => "Esc".to_string(),
        0x20 => "Space".to_string(),
        0x21 => "PageUp".to_string(),
        0x22 => "PageDown".to_string(),
        0x23 => "End".to_string(),
        0x24 => "Home".to_string(),
        0x25 => "Left".to_string(),
        0x26 => "Up".to_string(),
        0x27 => "Right".to_string(),
        0x28 => "Down".to_string(),
        0x2D => "Insert".to_string(),
        0x2E => "Delete".to_string(),
        0x30..=0x39 => ((vk as u8) as char).to_string(),
        0x41..=0x5A => ((vk as u8) as char).to_string(),
        0x60..=0x69 => format!("NumPad{}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        _ => format!("VK_{:02X}", vk),
    }
}

fn auto_start_command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\" --minimized", exe.display()))
}

pub fn is_auto_start_enabled() -> bool {
    let expected = match auto_start_command() {
        Some(c) => c,
        None => return false,
    };
    unsafe {
        let mut hkey: HKEY = std::ptr::null_mut();
        let subkey = win32::to_wide(AUTO_START_REG_PATH);
        if win32::RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return false;
        }
        let val_name = win32::to_wide(AUTO_START_VALUE_NAME);
        let mut buf = vec![0u16; 1024];
        let mut size_bytes = (buf.len() * 2) as u32;
        let mut val_type: u32 = 0;
        let status = win32::RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null_mut(),
            &mut val_type,
            buf.as_mut_ptr() as *mut u8,
            &mut size_bytes,
        );
        win32::RegCloseKey(hkey);
        if status != 0 || val_type != REG_SZ {
            return false;
        }
        let len_u16 = (size_bytes as usize) / 2;
        let actual = win32::from_wide_slice(&buf[..len_u16]);
        actual.trim().eq_ignore_ascii_case(&expected)
    }
}

pub fn set_auto_start(enabled: bool) -> bool {
    unsafe {
        let mut hkey: HKEY = std::ptr::null_mut();
        let subkey = win32::to_wide(AUTO_START_REG_PATH);
        if win32::RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_WRITE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        ) != 0
        {
            return false;
        }
        let val_name = win32::to_wide(AUTO_START_VALUE_NAME);
        let ok = if enabled {
            if let Some(cmd) = auto_start_command() {
                let wide = win32::to_wide(&cmd);
                let byte_len = (wide.len() * 2) as u32;
                win32::RegSetValueExW(
                    hkey,
                    val_name.as_ptr(),
                    0,
                    REG_SZ,
                    wide.as_ptr() as *const u8,
                    byte_len,
                ) == 0
            } else {
                false
            }
        } else {
            let status = win32::RegDeleteValueW(hkey, val_name.as_ptr());
            status == 0 || status == 2 // ERROR_FILE_NOT_FOUND
        };
        win32::RegCloseKey(hkey);
        ok
    }
}
