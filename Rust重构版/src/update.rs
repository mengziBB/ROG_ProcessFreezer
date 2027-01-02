use crate::win32;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const REPO_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/mengziBB/ROG_ProcessFreezer/releases/latest";
pub const REPO_WEB_BASE: &str = "https://github.com/mengziBB/ROG_ProcessFreezer";
pub const REPO_LATEST_RELEASE_PAGE: &str =
    "https://github.com/mengziBB/ROG_ProcessFreezer/releases/latest";
pub const REPO_RELEASES_ATOM: &str =
    "https://github.com/mengziBB/ROG_ProcessFreezer/releases.atom";
pub const REPO_RELEASE_TAG_BASE: &str =
    "https://github.com/mengziBB/ROG_ProcessFreezer/releases/tag/";
pub const REPO_RELEASE_DOWNLOAD_BASE: &str =
    "https://github.com/mengziBB/ROG_ProcessFreezer/releases/download/";
pub const EXE_ASSET_NAME: &str = "ROG_ProcessFreezer-rs.exe";
pub const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36";

pub const MAX_UPDATE_BYTES: u64 = 64 * 1024 * 1024;
const NOTES_MAX_CHARS: usize = 4000;
const CHECK_COOLDOWN_MS: u64 = 24 * 60 * 60 * 1000;
const RETRY_BACKOFF_MS: u64 = 5 * 60 * 1000;
const API_DEFAULT_BLOCK_MS: u64 = 30 * 60 * 1000;
const API_MIN_BLOCK_MS: u64 = 5 * 60 * 1000;
const PROGRESS_INTERVAL_MS: u64 = 100;

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    /// 远端 release 的 tag，例如 v3.4.0
    pub version: String,
    /// GitHub release 页面地址
    pub url: String,
    /// 可直接下载的新版 exe 地址（HTTPS，用于应用内自动更新）
    pub download_url: String,
    /// 更新说明（已截断到安全长度）
    pub notes: String,
    pub published_at: String,
    /// 附件大小（0 表示未知）
    pub size: u64,
    /// 小写 64 位十六进制 SHA-256（为空表示发布信息里缺失，将拒绝安装）
    pub sha256: String,
}

#[derive(Clone, Debug, Default)]
pub struct UpdatePrefs {
    pub last_check_ms: u64,
    pub api_blocked_until_ms: u64,
    pub skipped_version: String,
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn prefs_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("update.cfg");
        }
    }
    PathBuf::from("update.cfg")
}

pub fn load_prefs() -> UpdatePrefs {
    let mut prefs = UpdatePrefs::default();
    let content = match std::fs::read_to_string(prefs_path()) {
        Ok(c) => c,
        Err(_) => return prefs,
    };
    for line in content.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("last_check_ms=") {
            prefs.last_check_ms = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("api_blocked_until_ms=") {
            prefs.api_blocked_until_ms = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("skipped_version=") {
            prefs.skipped_version = v.trim().to_string();
        }
    }
    prefs
}

pub fn save_prefs(prefs: &UpdatePrefs) {
    let content = format!(
        "last_check_ms={}\r\napi_blocked_until_ms={}\r\nskipped_version={}\r\n",
        prefs.last_check_ms, prefs.api_blocked_until_ms, prefs.skipped_version
    );
    let path = prefs_path();
    let tmp = path.with_extension("cfg.tmp");
    if std::fs::write(&tmp, content.as_bytes()).is_ok() {
        if std::fs::rename(&tmp, &path).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

/// 自动检查是否到时间（24 小时冷却；失败时 last_check_ms 会被回拨到约 5 分钟后可重试）
pub fn auto_check_due(prefs: &UpdatePrefs) -> bool {
    let now = now_ms();
    prefs.last_check_ms == 0 || now >= prefs.last_check_ms.saturating_add(CHECK_COOLDOWN_MS)
}

pub fn mark_check_success(prefs: &mut UpdatePrefs) {
    prefs.last_check_ms = now_ms();
    save_prefs(prefs);
}

pub fn mark_check_failed(prefs: &mut UpdatePrefs) {
    // 失败不锁死 24 小时：回拨使约 5 分钟后可重试
    let now = now_ms();
    prefs.last_check_ms = now.saturating_sub(CHECK_COOLDOWN_MS.saturating_sub(RETRY_BACKOFF_MS));
    save_prefs(prefs);
}

pub fn skip_version(prefs: &mut UpdatePrefs, version: &str) {
    prefs.skipped_version = version.to_string();
    save_prefs(prefs);
}

/// 查询最新版本；`Ok(Some(_))` 表示有比当前更新的版本。
/// 先走 GitHub Releases API（冷却期内跳过）；403/429 记录限流冷却，随后自动降级解析 releases 网页（不消耗 API 配额）。
pub fn check_for_update(
    current_version: &str,
    prefs: &mut UpdatePrefs,
) -> Result<Option<UpdateInfo>, String> {
    let now = now_ms();
    let mut api_err: Option<String> = None;
    if now >= prefs.api_blocked_until_ms {
        match check_via_api(current_version) {
            Ok(v) => return Ok(v),
            Err(ApiError::RateLimited { reset_ms, msg }) => {
                let default_until = now + API_DEFAULT_BLOCK_MS;
                let mut until = reset_ms.unwrap_or(default_until).max(now + API_MIN_BLOCK_MS);
                if until > now + 24 * 60 * 60 * 1000 {
                    until = default_until;
                }
                prefs.api_blocked_until_ms = until;
                save_prefs(prefs);
                api_err = Some(msg);
            }
            Err(ApiError::Other(msg)) => {
                api_err = Some(msg);
            }
        }
    } else {
        api_err = Some("API 限流冷却中".to_string());
    }
    match check_via_web(current_version) {
        Ok(v) => Ok(v),
        Err(web_err) => Err(format!(
            "{}；网页回退失败：{}",
            api_err.unwrap_or_else(|| "更新检查失败".to_string()),
            web_err
        )),
    }
}

enum ApiError {
    RateLimited { reset_ms: Option<u64>, msg: String },
    Other(String),
}

fn check_via_api(current_version: &str) -> Result<Option<UpdateInfo>, ApiError> {
    let agent = format!("ROG-ProcessFreezer/{}", current_version);
    let resp = win32::http_get_response(
        REPO_LATEST_RELEASE_API,
        &agent,
        "application/vnd.github+json",
        8000,
    )
    .map_err(ApiError::Other)?;
    if resp.status == 403 || resp.status == 429 {
        let now = now_ms();
        let reset_ms = resp
            .rate_limit_reset
            .map(|s| s.saturating_mul(1000))
            .or_else(|| resp.retry_after.map(|s| now.saturating_add(s.saturating_mul(1000))));
        return Err(ApiError::RateLimited {
            reset_ms,
            msg: format!("GitHub API 返回 HTTP {}", resp.status),
        });
    }
    if resp.status < 200 || resp.status >= 300 {
        return Err(ApiError::Other(format!("GitHub API 返回 HTTP {}", resp.status)));
    }
    parse_api_release(&resp.body, current_version).map_err(ApiError::Other)
}

fn parse_api_release(body: &str, current_version: &str) -> Result<Option<UpdateInfo>, String> {
    let tag = extract_json_string(body, "tag_name")
        .ok_or_else(|| "更新响应缺少版本信息".to_string())?;
    let tag = tag.trim().to_string();
    if tag.is_empty() {
        return Err("更新响应版本为空".to_string());
    }
    let newer = is_version_newer(&tag, current_version).ok_or_else(|| "无法解析版本号".to_string())?;
    if !newer {
        return Ok(None);
    }
    let url = extract_json_string(body, "html_url")
        .unwrap_or_else(|| format!("{}{}", REPO_RELEASE_TAG_BASE, tag));
    let notes = truncate_chars(&extract_json_string(body, "body").unwrap_or_default(), NOTES_MAX_CHARS);
    let published_at = extract_json_string(body, "published_at").unwrap_or_default();
    let assets = parse_api_assets(body);
    let mut download_url = direct_download_url(&tag);
    let mut sha256 = String::new();
    let mut size = 0u64;
    if let Some(best) = pick_best_asset(&assets) {
        download_url = best.url.clone();
        sha256 = normalize_sha256(&best.sha256).unwrap_or_default();
        size = best.size;
    }
    if sha256.is_empty() {
        if let Some(found) = parse_sha256(&notes) {
            sha256 = found;
        }
    }
    Ok(Some(UpdateInfo { version: tag, url, download_url, notes, published_at, size, sha256 }))
}

#[derive(Clone, Debug, Default)]
struct ReleaseAsset {
    name: String,
    url: String,
    size: u64,
    sha256: String,
}

fn pick_best_asset(assets: &[ReleaseAsset]) -> Option<&ReleaseAsset> {
    assets
        .iter()
        .filter(|a| a.url.to_ascii_lowercase().starts_with("https://"))
        .max_by_key(|a| score_exe_name(&a.name))
        .filter(|a| score_exe_name(&a.name) > 0)
}

fn score_exe_name(name: &str) -> i32 {
    let lower = name.to_ascii_lowercase();
    if !lower.ends_with(".exe") {
        return -1;
    }
    let mut score = 1;
    if lower.contains("release") {
        score += 1;
    }
    if lower == EXE_ASSET_NAME.to_ascii_lowercase() {
        score += 6;
    } else if lower.contains("rog_processfreezer") || lower.contains("rog-process-freezer") {
        score += 4;
    }
    score
}

fn normalize_sha256(raw: &str) -> Option<String> {
    let s = raw.trim();
    let s = s.strip_prefix("sha256:").or_else(|| s.strip_prefix("SHA256:")).unwrap_or(s);
    let s = s.trim();
    if s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(s.to_ascii_lowercase())
    } else {
        None
    }
}

/// 从文本中提取 "SHA-256: <64hex>" 或 "sha256:<64hex>"
fn parse_sha256(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    for key in ["sha-256", "sha256"] {
        let mut from = 0usize;
        while let Some(rel) = lower[from..].find(key) {
            let idx = from + rel + key.len();
            if idx >= text.len() {
                break;
            }
            let after = text[idx..].trim_start_matches(|c: char| !c.is_ascii_hexdigit());
            let hex: String = after.chars().take_while(|c| c.is_ascii_hexdigit()).take(64).collect();
            if hex.len() == 64 {
                return Some(hex.to_ascii_lowercase());
            }
            from = idx;
        }
    }
    None
}

fn check_via_web(current_version: &str) -> Result<Option<UpdateInfo>, String> {
    let resp = win32::http_get_response(
        REPO_LATEST_RELEASE_PAGE,
        BROWSER_UA,
        "text/html",
        8000,
    )?;
    if resp.status < 200 || resp.status >= 300 {
        return Err(format!("Releases 页面返回 HTTP {}", resp.status));
    }
    let tag = extract_tag_from_final_url(&resp.final_url)
        .or_else(|| extract_release_tag_from_html(&resp.body))
        .ok_or_else(|| "Releases 页面中缺少版本信息".to_string())?;
    let newer = is_version_newer(&tag, current_version).ok_or_else(|| "无法解析版本号".to_string())?;
    if !newer {
        return Ok(None);
    }
    let url = format!("{}{}", REPO_RELEASE_TAG_BASE, tag);
    let (mut download_url, mut sha256, mut size) = (direct_download_url(&tag), String::new(), 0u64);
    if let Ok(assets_resp) = win32::http_get_response(
        &format!("{}/releases/expanded_assets/{}", REPO_WEB_BASE, tag),
        BROWSER_UA,
        "text/html",
        8000,
    ) {
        if assets_resp.status >= 200 && assets_resp.status < 300 {
            if let Some((u, sha, sz)) = parse_expanded_assets(&assets_resp.body, &tag) {
                download_url = u;
                sha256 = sha;
                size = sz;
            }
        }
    }
    let mut notes = String::new();
    let mut published_at = String::new();
    if let Ok(atom_resp) = win32::http_get_response(REPO_RELEASES_ATOM, BROWSER_UA, "application/atom+xml", 8000) {
        if atom_resp.status >= 200 && atom_resp.status < 300 {
            if let Some((n, p, sha_in_notes)) = parse_atom_entry(&atom_resp.body, &tag) {
                notes = truncate_chars(&n, NOTES_MAX_CHARS);
                published_at = p;
                if sha256.is_empty() {
                    if let Some(s) = sha_in_notes {
                        sha256 = s;
                    }
                }
            }
        }
    }
    if notes.is_empty() {
        notes = "（未能获取更新说明）".to_string();
    }
    if sha256.is_empty() {
        if let Some(s) = parse_sha256(&notes) {
            sha256 = s;
        }
    }
    Ok(Some(UpdateInfo { version: tag, url, download_url, notes, published_at, size, sha256 }))
}

fn extract_tag_from_final_url(final_url: &str) -> Option<String> {
    let marker = "/releases/tag/";
    let idx = final_url.find(marker)?;
    let rest = &final_url[idx + marker.len()..];
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-'))
        .unwrap_or(rest.len());
    let tag = &rest[..end];
    if !tag.is_empty() && parse_version(tag).is_some() {
        Some(tag.to_string())
    } else {
        None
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

/// 解析 expanded_assets 页面中的附件链接与同片段内的 sha256
fn parse_expanded_assets(html: &str, tag: &str) -> Option<(String, String, u64)> {
    let needle = format!("/releases/download/{}/", tag);
    let mut best: Option<(i32, String, String, u64)> = None;
    let mut from = 0usize;
    while let Some(rel) = html[from..].find(&needle) {
        let start = from + rel;
        let rest = &html[start + needle.len()..];
        let end = rest.find(|c: char| c == '"' || c == '\'' || c == '<' || c == '&').unwrap_or(rest.len());
        let raw_name = &rest[..end];
        let decoded_name = percent_decode(&raw_name.replace("&amp;", "&"));
        let score = score_exe_name(&decoded_name);
        if score > 0 {
            let frag_start = start.saturating_sub(400);
            let frag_end = (start + 3500).min(html.len());
            let fragment = &html[frag_start..frag_end];
            let sha = parse_sha256(fragment).unwrap_or_default();
            let href_start = html[..start]
                .rfind(|c: char| c == '"' || c == '\'')
                .map(|p| p + 1)
                .unwrap_or(start);
            let href_end = html[start..]
                .find(|c: char| c == '"' || c == '\'')
                .map(|p| start + p)
                .unwrap_or(end + start);
            let href = html[href_start..href_end].replace("&amp;", "&");
            let url = if href.to_ascii_lowercase().starts_with("https://") {
                href
            } else if href.starts_with('/') {
                format!("https://github.com{}", href)
            } else {
                format!("https://github.com/{}", href)
            };
            if url.to_ascii_lowercase().starts_with("https://") && best.as_ref().map(|b| score > b.0).unwrap_or(true) {
                best = Some((score, url, sha, 0));
            }
        }
        from = start + needle.len();
        if from >= html.len() {
            break;
        }
    }
    best.map(|(_, u, sha, sz)| (u, sha, sz))
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = (bytes[i + 1] as char).to_digit(16);
            let lo = (bytes[i + 2] as char).to_digit(16);
            if let (Some(h), Some(l)) = (hi, lo) {
                out.push(((h << 4) | l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn decode_entities(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&mdash;", "-")
        .replace("&ndash;", "-")
        .replace("&amp;", "&")
}

/// 粗略把 HTML 转纯文本：去标签、保留换行、解码常见实体、压缩空白
fn html_to_text(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in html.chars() {
        if ch == '<' {
            in_tag = true;
            if out.ends_with(|c: char| c.is_alphanumeric()) {
                // keep words separated when tags break them
            }
            continue;
        }
        if ch == '>' {
            in_tag = false;
            continue;
        }
        if !in_tag {
            out.push(ch);
        }
    }
    let decoded = decode_entities(&out);
    let mut lines: Vec<String> = Vec::new();
    for line in decoded.lines() {
        let collapsed = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if !collapsed.is_empty() {
            lines.push(collapsed);
        }
    }
    lines.join("\n")
}

fn xml_unescape(s: &str) -> String {
    let trimmed = s.trim();
    let inner = if let Some(rest) = trimmed.strip_prefix("<![CDATA[") {
        rest.strip_suffix("]]>").unwrap_or(rest)
    } else {
        trimmed
    };
    decode_entities(inner)
}

fn xml_field(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{}", tag);
    let open_pos = block.find(&open)?;
    let after_open = &block[open_pos + open.len()..];
    let gt = after_open.find('>')?;
    let content_start = open_pos + open.len() + gt + 1;
    let close = format!("</{}>", tag);
    let close_rel = block[content_start..].find(&close)?;
    Some(block[content_start..content_start + close_rel].to_string())
}

/// 从 releases.atom 中找到对应 tag 的 <entry>，提取更新说明、发布时间与其中的 SHA-256
fn parse_atom_entry(xml: &str, tag: &str) -> Option<(String, String, Option<String>)> {
    let tag_url = format!("releases/tag/{}", tag);
    let mut from = 0usize;
    while let Some(rel) = xml[from..].find("<entry>") {
        let start = from + rel;
        let end_rel = xml[start..].find("</entry>")?;
        let end = start + end_rel + "</entry>".len();
        let block = &xml[start..end];
        if block.contains(&tag_url) {
            let title = xml_field(block, "title").map(|t| xml_unescape(&t)).unwrap_or_default();
            let updated = xml_field(block, "updated").map(|t| xml_unescape(&t)).unwrap_or_default();
            let content_html = xml_field(block, "content").map(|c| xml_unescape(&c)).unwrap_or_default();
            let content_text = html_to_text(&content_html);
            let sha = parse_sha256(&content_text).or_else(|| parse_sha256(&content_html));
            let notes = if content_text.trim().is_empty() {
                format!("v{} 更新说明暂缺，可前往发布页查看。", tag.trim_start_matches('v'))
            } else {
                let _ = title;
                content_text
            };
            return Some((notes, updated, sha));
        }
        from = end;
        if from >= xml.len() {
            break;
        }
    }
    None
}

fn extract_json_u64_at(json: &str, key: &str, from: usize) -> Option<u64> {
    let needle = format!("\"{}\"", key);
    let rel = json[from..].find(&needle)?;
    let pos = from + rel + needle.len();
    let rest = json[pos..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    rest[..end].parse::<u64>().ok()
}

/// 扫描 GitHub Release JSON 的 assets 数组，提取每个附件的 name/size/digest/browser_download_url
fn parse_api_assets(body: &str) -> Vec<ReleaseAsset> {
    let mut out: Vec<ReleaseAsset> = Vec::new();
    let assets_pos = match body.find("\"assets\"") {
        Some(p) => p,
        None => return out,
    };
    let keys = [
        "\"name\"",
        "\"size\"",
        "\"digest\"",
        "\"browser_download_url\"",
    ];
    let mut pos = assets_pos;
    let mut cur = ReleaseAsset::default();
    while pos < body.len() {
        let mut best: Option<(usize, usize)> = None;
        for (ki, k) in keys.iter().enumerate() {
            if let Some(rel) = body[pos..].find(k) {
                let p = pos + rel;
                if best.map(|(_, bp)| p < bp).unwrap_or(true) {
                    best = Some((ki, p));
                }
            }
        }
        let (ki, p) = match best {
            Some(v) => v,
            None => break,
        };
        match ki {
            0 => {
                if let Some((v, n)) = extract_json_string_from(body, "name", p) {
                    cur.name = v;
                    pos = n.max(p + 1);
                } else {
                    pos = p + 6;
                }
            }
            1 => {
                if let Some(v) = extract_json_u64_at(body, "size", p) {
                    cur.size = v;
                }
                pos = p + 6;
            }
            2 => {
                if let Some((v, n)) = extract_json_string_from(body, "digest", p) {
                    cur.sha256 = v;
                    pos = n.max(p + 1);
                } else {
                    pos = p + 8;
                }
            }
            _ => {
                if let Some((v, n)) = extract_json_string_from(body, "browser_download_url", p) {
                    cur.url = v;
                    pos = n.max(p + 1);
                    if !cur.name.is_empty() && !cur.url.is_empty() {
                        out.push(std::mem::take(&mut cur));
                    }
                } else {
                    pos = p + 22;
                }
            }
        }
        if pos >= body.len() {
            break;
        }
    }
    out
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

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars).collect();
        out.push('…');
        out
    }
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
    let value_start = after_quote.as_ptr() as usize - json.as_ptr() as usize;
    let mut out = String::new();
    let mut chars = after_quote.char_indices().peekable();
    let mut escaped = false;
    while let Some((idx, ch)) = chars.next() {
        if escaped {
            match ch {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000C}'),
                'u' => {
                    let mut hex = String::new();
                    for _ in 0..4 {
                        if let Some((_, h)) = chars.next() {
                            hex.push(h);
                        }
                    }
                    if let Ok(code) = u32::from_str_radix(&hex, 16) {
                        if let Some(c) = char::from_u32(code) {
                            out.push(c);
                        }
                    }
                }
                other => out.push(other),
            }
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            let end = value_start + idx + 1;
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

fn direct_download_url(tag: &str) -> String {
    format!("{}{}/{}", REPO_RELEASE_DOWNLOAD_BASE, tag, EXE_ASSET_NAME)
}

// ===================== SHA-256 =====================

fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).saturating_mul(8);
    let mut msg: Vec<u8> = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

pub fn sha256_hex(data: &[u8]) -> String {
    sha256_bytes(data).iter().map(|b| format!("{:02x}", b)).collect()
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|_| "无法打开下载的更新文件".to_string())?;
    let mut data = Vec::new();
    f.read_to_end(&mut data).map_err(|_| "读取更新文件失败".to_string())?;
    Ok(sha256_hex(&data))
}

// ===================== Download & apply =====================

fn sanitize_name_part(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

/// 下载新版 exe 并完成安全校验：
/// 只允许 HTTPS；体积上限 64MB；必须提供 SHA-256 且下载后校验一致；支持取消；先写 .part 再重命名
pub fn download_update(
    info: &UpdateInfo,
    current_version: &str,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<PathBuf, String> {
    if !info.download_url.to_ascii_lowercase().starts_with("https://") {
        return Err("更新地址不是 HTTPS，已拒绝下载".to_string());
    }
    let expected_sha = match normalize_sha256(&info.sha256) {
        Some(s) => s,
        None => return Err("发布信息缺少 SHA-256 校验值，已拒绝更新".to_string()),
    };
    if info.size > MAX_UPDATE_BYTES {
        return Err("更新包体积超出限制，已拒绝下载".to_string());
    }
    let dir = std::env::temp_dir().join("ROG_ProcessFreezer_updates");
    let _ = std::fs::create_dir_all(&dir);
    let safe_ver = sanitize_name_part(&info.version);
    let file_name = format!("ROG_ProcessFreezer-rs-{}-{}.exe", safe_ver, &expected_sha[..8]);
    let final_path = dir.join(&file_name);
    let part_path = dir.join(format!("{}.part", file_name));
    let _ = std::fs::remove_file(&part_path);
    cancel.store(false, Ordering::Relaxed);
    let agent = format!("ROG-ProcessFreezer/{}", current_version);
    let part_str = part_path.to_string_lossy().to_string();
    let total_hint = info.size;
    let mut last_emit = Instant::now() - Duration::from_millis(PROGRESS_INTERVAL_MS);
    on_progress(0, total_hint);
    let result = win32::http_download(
        &info.download_url,
        &agent,
        &part_str,
        30000,
        MAX_UPDATE_BYTES as usize,
        |n| {
            if cancel.load(Ordering::Relaxed) {
                return false;
            }
            let now = Instant::now();
            if now.duration_since(last_emit).as_millis() as u64 >= PROGRESS_INTERVAL_MS {
                last_emit = now;
                on_progress(n, total_hint);
            }
            true
        },
    );
    let downloaded = match result {
        Ok(n) => n,
        Err(e) => {
            let _ = std::fs::remove_file(&part_path);
            return Err(e);
        }
    };
    if downloaded < 32 * 1024 {
        let _ = std::fs::remove_file(&part_path);
        return Err("下载的更新文件不完整".to_string());
    }
    let mut magic = [0u8; 2];
    match std::fs::File::open(&part_path).and_then(|mut f| f.read_exact(&mut magic)) {
        Ok(()) if &magic == b"MZ" => {}
        _ => {
            let _ = std::fs::remove_file(&part_path);
            return Err("下载内容不是有效的 Windows 可执行文件".to_string());
        }
    }
    on_progress(downloaded, total_hint);
    // SHA-256 校验
    let actual = match sha256_file(&part_path) {
        Ok(s) => s,
        Err(e) => {
            let _ = std::fs::remove_file(&part_path);
            return Err(e);
        }
    };
    if !actual.eq_ignore_ascii_case(&expected_sha) {
        let _ = std::fs::remove_file(&part_path);
        return Err("SHA-256 校验失败，更新包可能损坏或被篡改，已拒绝安装".to_string());
    }
    let _ = std::fs::remove_file(&final_path);
    if std::fs::rename(&part_path, &final_path).is_err() {
        if std::fs::copy(&part_path, &final_path).is_err() {
            let _ = std::fs::remove_file(&part_path);
            return Err("无法保存已校验的更新文件".to_string());
        }
        let _ = std::fs::remove_file(&part_path);
    }
    Ok(final_path)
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
    fn parses_release_json_with_assets_and_digest() {
        let json = r#"{
          "url": "https://api.github.com/repos/x/y/releases/1",
          "assets": [
            { "url": "https://api.github.com/a1", "id": 1, "name": "ROG_ProcessFreezer-rs-v3.4.0.zip", "size": 123, "digest": null, "browser_download_url": "https://example.com/a.zip" },
            { "url": "https://api.github.com/a2", "id": 2, "name": "ROG_ProcessFreezer-rs.exe", "size": 456, "digest": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "browser_download_url": "https://github.com/x/y/releases/download/v3.4.0/ROG_ProcessFreezer-rs.exe" }
          ],
          "tarball_url": "https://api.github.com/tarball",
          "tag_name": "v3.4.0",
          "name": "v3.4.0",
          "draft": false,
          "body": "更新说明\nSHA-256: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
          "html_url": "https://github.com/x/y/releases/tag/v3.4.0",
          "published_at": "2027-01-02T10:00:00Z"
        }"#;
        let assets = parse_api_assets(json);
        assert_eq!(assets.len(), 2);
        let best = pick_best_asset(&assets).unwrap();
        assert_eq!(best.name, "ROG_ProcessFreezer-rs.exe");
        assert_eq!(best.size, 456);
        assert_eq!(best.sha256.len(), 71);
        let parsed = parse_api_release(json, "3.3.1").unwrap().unwrap();
        assert_eq!(parsed.version, "v3.4.0");
        assert_eq!(parsed.size, 456);
        assert_eq!(parsed.published_at, "2027-01-02T10:00:00Z");
        assert_eq!(
            parsed.sha256,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        );
        assert!(parse_api_release(json, "3.4.0").unwrap().is_none());
    }

    #[test]
    fn parses_sha256_and_falls_back_to_notes() {
        let notes = "这是更新说明\nSHA-256: 0123456789abcdef0123456789ABCDEF0123456789abcdef0123456789abcdef\n";
        assert_eq!(
            parse_sha256(notes),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string())
        );
        assert_eq!(normalize_sha256("sha256:ABCDEF"), None);
        assert_eq!(parse_sha256("no hash here"), None);
    }

    #[test]
    fn parses_release_tag_from_html_and_final_url() {
        let html = r#"<html><head><meta property="og:url" content="https://github.com/x/y/releases/tag/*name"></head>
        <body><a href="/x/y/releases/tag/v3.4.0">v3.4.0</a></body></html>"#;
        assert_eq!(extract_release_tag_from_html(html).as_deref(), Some("v3.4.0"));
        assert_eq!(extract_release_tag_from_html("<html>no tag here</html>"), None);
        assert_eq!(
            extract_tag_from_final_url("https://github.com/x/y/releases/tag/v3.4.0").as_deref(),
            Some("v3.4.0")
        );
        assert_eq!(extract_tag_from_final_url("https://github.com/x/y/releases").as_deref(), None);
    }

    #[test]
    fn parses_expanded_assets_with_sha() {
        let sha = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let html = format!(
            r#"<li><a href="/mengziBB/ROG_ProcessFreezer/releases/download/v3.4.0/ROG_ProcessFreezer-rs-v3.4.0.zip">zip</a><span>sha256:{sha}</span></li>
               <li><a href="/mengziBB/ROG_ProcessFreezer/releases/download/v3.4.0/ROG_ProcessFreezer-rs.exe">exe</a>
               <span>SHA-256: {sha}</span></li>"#
        );
        let (url, got_sha, _) = parse_expanded_assets(&html, "v3.4.0").unwrap();
        assert_eq!(
            url,
            "https://github.com/mengziBB/ROG_ProcessFreezer/releases/download/v3.4.0/ROG_ProcessFreezer-rs.exe"
        );
        assert_eq!(got_sha, sha);
    }

    #[test]
    fn parses_atom_notes() {
        let atom = r#"<feed><entry><title>v3.4.0</title><updated>2027-01-02T10:00:00Z</updated>
        <content type="html">&lt;p&gt;修复若干问题&lt;/p&gt;&lt;p&gt;SHA-256: 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef&lt;/p&gt;</content>
        <link href="https://github.com/mengziBB/ROG_ProcessFreezer/releases/tag/v3.4.0"/></entry></feed>"#;
        let (notes, updated, sha) = parse_atom_entry(atom, "v3.4.0").unwrap();
        assert_eq!(updated, "2027-01-02T10:00:00Z");
        assert!(notes.contains("修复若干问题"));
        assert_eq!(
            sha.as_deref(),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
        assert!(parse_atom_entry(atom, "v9.9.9").is_none());
    }

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn builds_direct_download_url() {
        assert_eq!(
            direct_download_url("v3.4.0"),
            "https://github.com/mengziBB/ROG_ProcessFreezer/releases/download/v3.4.0/ROG_ProcessFreezer-rs.exe"
        );
    }

    #[test]
    fn decodes_html_and_entities() {
        assert_eq!(html_to_text("<p>Hello&nbsp;<b>World</b> &amp; more</p>\n<p>第二行</p>"), "Hello World & more\n第二行");
        assert_eq!(percent_decode("a%20b%2Bc"), "a b+c");
    }
}
