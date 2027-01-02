use crate::win32;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const REPO_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/mengziBB/ROG_ProcessFreezer/releases/latest";
pub const REPO_LATEST_RELEASE_PAGE: &str =
    "https://github.com/mengziBB/ROG_ProcessFreezer/releases/latest";
pub const REPO_RELEASE_TAG_BASE: &str =
    "https://github.com/mengziBB/ROG_ProcessFreezer/releases/tag/";
pub const REPO_RELEASE_DOWNLOAD_BASE: &str =
    "https://github.com/mengziBB/ROG_ProcessFreezer/releases/download/";
pub const EXE_ASSET_NAME: &str = "ROG_ProcessFreezer-rs.exe";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    /// 远端 release 的 tag，例如 v3.4.0
    pub version: String,
    /// GitHub release 页面地址
    pub url: String,
    /// 可直接下载的新版 exe 地址（用于应用内自动更新）
    pub download_url: String,
}

/// 查询最新版本；`Ok(Some(_))` 表示有比当前更新的版本。
/// 先走 GitHub Releases API；若共享出口 IP 触发匿名 API 限流（403）等失败，则回退解析 releases/latest 页面。
pub fn check_for_update(current_version: &str) -> Result<Option<UpdateInfo>, String> {
    let agent = format!("ROG-ProcessFreezer/{}", current_version);
    match check_via_api(&agent, current_version) {
        Ok(v) => Ok(v),
        Err(_) => check_via_latest_page(&agent, current_version),
    }
}

fn direct_download_url(tag: &str) -> String {
    format!("{}{}/{}", REPO_RELEASE_DOWNLOAD_BASE, tag, EXE_ASSET_NAME)
}

fn check_via_api(agent: &str, current_version: &str) -> Result<Option<UpdateInfo>, String> {
    let body = win32::http_get(
        REPO_LATEST_RELEASE_API,
        agent,
        "application/vnd.github+json",
        8000,
    )?;
    let tag = extract_json_string(&body, "tag_name")
        .ok_or_else(|| "更新响应缺少版本信息".to_string())?;
    let tag = tag.trim().to_string();
    if tag.is_empty() {
        return Err("更新响应版本为空".to_string());
    }
    let url = extract_json_string(&body, "html_url")
        .unwrap_or_else(|| format!("{}{}", REPO_RELEASE_TAG_BASE, tag));
    let download_url = extract_asset_url(&body, EXE_ASSET_NAME)
        .unwrap_or_else(|| direct_download_url(&tag));
    let newer = is_version_newer(&tag, current_version).ok_or_else(|| "无法解析版本号".to_string())?;
    if newer {
        Ok(Some(UpdateInfo { version: tag, url, download_url }))
    } else {
        Ok(None)
    }
}

fn check_via_latest_page(agent: &str, current_version: &str) -> Result<Option<UpdateInfo>, String> {
    let body = win32::http_get(REPO_LATEST_RELEASE_PAGE, agent, "text/html", 8000)?;
    let tag = extract_release_tag_from_html(&body).ok_or_else(|| "页面中缺少版本信息".to_string())?;
    let newer = is_version_newer(&tag, current_version).ok_or_else(|| "无法解析版本号".to_string())?;
    if newer {
        Ok(Some(UpdateInfo {
            url: format!("{}{}", REPO_RELEASE_TAG_BASE, tag),
            download_url: direct_download_url(&tag),
            version: tag,
        }))
    } else {
        Ok(None)
    }
}

/// 从 releases/latest 页面 HTML 中扫描 `releases/tag/<tag>`，取首个可解析为版本号的 tag
fn extract_release_tag_from_html(html: &str) -> Option<String> {
    let needle = "releases/tag/";
    let mut from = 0usize;
    while let Some(rel) = html[from..].find(needle) {
        let start = from + rel + needle.len();
        let rest = &html[start..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-'))
            .unwrap_or(rest.len());
        let candidate = &rest[..end];
        if !candidate.is_empty() && parse_version(candidate).is_some() {
            return Some(candidate.to_string());
        }
        from = start.max(from + 1);
        if from >= html.len() {
            break;
        }
    }
    None
}

fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let s = v.trim();
    let s = s.strip_prefix('v').or_else(|| s.strip_prefix('V')).unwrap_or(s);
    let core = s.split(|c| c == '-' || c == '+').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_version_newer(remote: &str, current: &str) -> Option<bool> {
    let r = parse_version(remote)?;
    let c = parse_version(current)?;
    Some(r > c)
}

/// 从 `from` 位置起查找 `"key"` 字符串字段，返回 (值, 值结束后的位置)
fn extract_json_string_from(json: &str, key: &str, from: usize) -> Option<(String, usize)> {
    if from >= json.len() {
        return None;
    }
    let needle = format!("\"{}\"", key);
    let rel = json[from..].find(&needle)?;
    let pos = from + rel + needle.len();
    let rest = json[pos..].trim_start();
    let after_colon = rest.strip_prefix(':')?;
    let after_quote = after_colon.trim_start().strip_prefix('"')?;
    let value_start_in_rest = after_quote.as_ptr() as usize - json[pos..].as_ptr() as usize;
    let mut out = String::new();
    let mut escaped = false;
    for (idx, ch) in after_quote.char_indices() {
        if escaped {
            match ch {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            }
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            let end = pos + value_start_in_rest + idx + 1;
            return Some((out, end));
        } else {
            out.push(ch);
        }
    }
    None
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    extract_json_string_from(json, key, 0).map(|(v, _)| v)
}

/// 从 GitHub Release JSON 的 assets 数组中按文件名提取 browser_download_url
fn extract_asset_url(body: &str, asset_name: &str) -> Option<String> {
    let mut from = 0usize;
    loop {
        let (name, next) = extract_json_string_from(body, "name", from)?;
        if name == asset_name {
            let (url, _) = extract_json_string_from(body, "browser_download_url", next)?;
            if !url.is_empty() {
                return Some(url);
            }
            return None;
        }
        from = next;
        if from >= body.len() {
            return None;
        }
    }
}

fn sanitize_tag(tag: &str) -> String {
    tag.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

fn verify_exe_file(path: &Path) -> Result<(), String> {
    use std::io::Read;
    let meta = std::fs::metadata(path).map_err(|_| "无法读取下载的更新文件".to_string())?;
    if meta.len() < 64 * 1024 {
        return Err("下载的更新文件不完整".to_string());
    }
    let mut f = std::fs::File::open(path).map_err(|_| "无法打开更新文件".to_string())?;
    let mut magic = [0u8; 2];
    f.read_exact(&mut magic).map_err(|_| "更新文件格式错误".to_string())?;
    if &magic != b"MZ" {
        return Err("下载内容不是有效的 Windows 可执行文件".to_string());
    }
    Ok(())
}

/// 下载新版 exe 到临时目录并做基本有效性校验，返回临时文件路径
pub fn download_update(
    info: &UpdateInfo,
    current_version: &str,
    mut on_progress: impl FnMut(u64),
) -> Result<PathBuf, String> {
    let file_name = format!(
        "ROG_ProcessFreezer-rs-{}-update-{}.exe",
        sanitize_tag(&info.version),
        std::process::id()
    );
    let dest = std::env::temp_dir().join(file_name);
    let _ = std::fs::remove_file(&dest);
    let agent = format!("ROG-ProcessFreezer/{}", current_version);
    let dest_str = dest.to_string_lossy().to_string();
    win32::http_download(
        &info.download_url,
        &agent,
        &dest_str,
        30000,
        32 * 1024 * 1024,
        |n| on_progress(n),
    )?;
    if let Err(e) = verify_exe_file(&dest) {
        let _ = std::fs::remove_file(&dest);
        return Err(e);
    }
    Ok(dest)
}

/// 准备更新引导程序（复制当前 exe 到临时目录并以 `--apply-update` 启动），由它在主程序退出后替换文件并重启新版
pub fn spawn_apply_update(new_file: &Path) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|_| "无法获取当前程序路径".to_string())?;
    let helper = std::env::temp_dir().join(format!("ROG_ProcessFreezer_updater_{}.exe", std::process::id()));
    let _ = std::fs::remove_file(&helper);
    std::fs::copy(&current, &helper).map_err(|_| "无法准备更新引导程序".to_string())?;
    let backup = PathBuf::from(format!("{}.old", current.to_string_lossy()));
    let pid = std::process::id().to_string();
    std::process::Command::new(&helper)
        .arg("--apply-update")
        .arg(&pid)
        .arg(&current)
        .arg(new_file)
        .arg(&backup)
        .spawn()
        .map_err(|_| "无法启动更新引导程序".to_string())?;
    Ok(())
}

fn launch_exe(path: &Path, arg: &str) {
    unsafe {
        let verb = win32::to_wide("open");
        let file = win32::to_wide(&path.to_string_lossy());
        let params = win32::to_wide(arg);
        win32::ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            win32::SW_SHOWNORMAL,
        );
    }
}

/// 更新引导模式（`--apply-update <parent_pid> <target_exe> <new_exe> <backup_path>`）：
/// 等待旧进程退出 → 旧 exe 改名备份 → 新 exe 移动到目标路径 → 启动新版（携带 `--updated`）；失败则重启旧版并携带 `--update-failed`
pub fn run_apply_update(args: &[String]) {
    if args.len() < 4 {
        return;
    }
    let parent_pid: u32 = args[0].parse().unwrap_or(0);
    let target = PathBuf::from(&args[1]);
    let new_file = PathBuf::from(&args[2]);
    let backup = PathBuf::from(&args[3]);

    if parent_pid != 0 {
        unsafe {
            let h = win32::OpenProcess(win32::SYNCHRONIZE, 0, parent_pid);
            if !h.is_null() {
                win32::WaitForSingleObject(h, 15000);
                win32::CloseHandle(h);
            }
        }
    }
    std::thread::sleep(Duration::from_millis(250));

    let mut replaced = false;
    for _ in 0..40 {
        let _ = std::fs::remove_file(&backup);
        if std::fs::rename(&target, &backup).is_ok() {
            let moved = if std::fs::rename(&new_file, &target).is_ok() {
                true
            } else {
                match std::fs::copy(&new_file, &target) {
                    Ok(_) => {
                        let _ = std::fs::remove_file(&new_file);
                        true
                    }
                    Err(_) => false,
                }
            };
            if moved {
                replaced = true;
                break;
            }
            // 新文件替换失败：还原旧版本
            let _ = std::fs::rename(&backup, &target);
        }
        std::thread::sleep(Duration::from_millis(250));
    }

    if replaced {
        launch_exe(&target, "--updated");
        std::thread::sleep(Duration::from_millis(400));
        let _ = std::fs::remove_file(&backup);
    } else {
        let _ = std::fs::remove_file(&new_file);
        launch_exe(&target, "--update-failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert_eq!(is_version_newer("v3.4.0", "3.3.1"), Some(true));
        assert_eq!(is_version_newer("v3.3.1", "3.3.1"), Some(false));
        assert_eq!(is_version_newer("v3.2.9", "3.3.1"), Some(false));
        assert_eq!(is_version_newer("v3.10.0", "3.9.0"), Some(true));
        assert_eq!(is_version_newer("3.3", "3.3.0"), Some(false));
        assert_eq!(is_version_newer("bad", "3.3.0"), None);
    }

    #[test]
    fn parses_release_json() {
        let json = r#"{
          "url": "https://api.github.com/repos/x/y/releases/1",
          "tag_name": "v3.4.0",
          "name": "v3.4.0",
          "html_url": "https://github.com/x/y/releases/tag/v3.4.0",
          "assets": [
            { "name": "ROG_ProcessFreezer-rs-v3.4.0.zip", "browser_download_url": "https://example.com/a.zip" },
            { "name": "ROG_ProcessFreezer-rs.exe", "browser_download_url": "https://github.com/x/y/releases/download/v3.4.0/ROG_ProcessFreezer-rs.exe" }
          ]
        }"#;
        assert_eq!(extract_json_string(json, "tag_name").as_deref(), Some("v3.4.0"));
        assert_eq!(
            extract_json_string(json, "html_url").as_deref(),
            Some("https://github.com/x/y/releases/tag/v3.4.0")
        );
        assert_eq!(
            extract_asset_url(json, "ROG_ProcessFreezer-rs.exe").as_deref(),
            Some("https://github.com/x/y/releases/download/v3.4.0/ROG_ProcessFreezer-rs.exe")
        );
        assert_eq!(extract_asset_url(json, "missing.exe"), None);
    }

    #[test]
    fn parses_release_tag_from_html() {
        let html = r#"<html><head><meta property="og:url" content="https://github.com/x/y/releases/tag/*name"></head>
        <body><a href="/x/y/releases/tag/v3.4.0">v3.4.0</a></body></html>"#;
        assert_eq!(extract_release_tag_from_html(html).as_deref(), Some("v3.4.0"));
        assert_eq!(extract_release_tag_from_html("<html>no tag here</html>"), None);
    }

    #[test]
    fn builds_direct_download_url() {
        assert_eq!(
            direct_download_url("v3.4.0"),
            "https://github.com/mengziBB/ROG_ProcessFreezer/releases/download/v3.4.0/ROG_ProcessFreezer-rs.exe"
        );
    }
}
