use crate::win32;

pub const REPO_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/mengziBB/ROG_ProcessFreezer/releases/latest";
pub const REPO_LATEST_RELEASE_PAGE: &str =
    "https://github.com/mengziBB/ROG_ProcessFreezer/releases/latest";
pub const REPO_RELEASE_TAG_BASE: &str =
    "https://github.com/mengziBB/ROG_ProcessFreezer/releases/tag/";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    /// 远端 release 的 tag，例如 v3.4.0
    pub version: String,
    /// GitHub release 页面地址
    pub url: String,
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
    let url = extract_json_string(&body, "html_url").unwrap_or_else(|| format!("{}{}", REPO_RELEASE_TAG_BASE, tag));
    let newer = is_version_newer(&tag, current_version).ok_or_else(|| "无法解析版本号".to_string())?;
    if newer {
        Ok(Some(UpdateInfo { version: tag, url }))
    } else {
        Ok(None)
    }
}

fn check_via_latest_page(agent: &str, current_version: &str) -> Result<Option<UpdateInfo>, String> {
    let body = win32::http_get(REPO_LATEST_RELEASE_PAGE, agent, "text/html", 8000)?;
    let tag = extract_release_tag_from_html(&body).ok_or_else(|| "页面中缺少版本信息".to_string())?;
    let newer = is_version_newer(&tag, current_version).ok_or_else(|| "无法解析版本号".to_string())?;
    if newer {
        Ok(Some(UpdateInfo { version: tag.clone(), url: format!("{}{}", REPO_RELEASE_TAG_BASE, tag) }))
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

/// 从 JSON 文本中提取指定 key 的字符串值（只解析首个匹配，够用于 GitHub Release 顶层字段）
fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let mut from = 0usize;
    while let Some(rel) = json[from..].find(&needle) {
        let pos = from + rel + needle.len();
        let rest = json[pos..].trim_start();
        if let Some(after_colon) = rest.strip_prefix(':') {
            if let Some(after_quote) = after_colon.trim_start().strip_prefix('"') {
                let mut out = String::new();
                let mut escaped = false;
                for ch in after_quote.chars() {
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
                        return Some(out);
                    } else {
                        out.push(ch);
                    }
                }
                return None;
            }
        }
        from = pos;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert_eq!(is_version_newer("v3.4.0", "3.3.0"), Some(true));
        assert_eq!(is_version_newer("v3.3.0", "3.3.0"), Some(false));
        assert_eq!(is_version_newer("v3.2.9", "3.3.0"), Some(false));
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
          "assets": [ { "name": "a.zip", "browser_download_url": "https://example.com/a.zip" } ]
        }"#;
        assert_eq!(extract_json_string(json, "tag_name").as_deref(), Some("v3.4.0"));
        assert_eq!(
            extract_json_string(json, "html_url").as_deref(),
            Some("https://github.com/x/y/releases/tag/v3.4.0")
        );
    }

    #[test]
    fn parses_release_tag_from_html() {
        let html = r#"<html><head><meta property="og:url" content="https://github.com/x/y/releases/tag/*name"></head>
        <body><a href="/x/y/releases/tag/v3.4.0">v3.4.0</a></body></html>"#;
        assert_eq!(extract_release_tag_from_html(html).as_deref(), Some("v3.4.0"));
        assert_eq!(extract_release_tag_from_html("<html>no tag here</html>"), None);
    }
}
