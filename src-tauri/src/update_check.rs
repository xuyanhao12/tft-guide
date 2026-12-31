// 数据更新检查：拉取官方 CDN 的 hex.js / equip.js，提取内嵌 version 与本地数据版本比对。
// 注意：本地数据（augments_db.rs / items_db.rs）是编译期静态表，检测到新版本后
// 需要重新跑生成器更新数据文件并重新构建，应用本身无法热更新数据。

use serde::Serialize;

/// 本地入库的数据版本（与 augments_db.rs / items_db.rs 生成时的官方 version 字段一致）
pub const LOCAL_DATA_VERSION: &str = "16.24";

const HEX_URL: &str = "https://game.gtimg.cn/images/lol/act/img/tft/js/hex.js";
const EQUIP_URL: &str = "https://game.gtimg.cn/images/lol/act/img/tft/js/equip.js";

#[derive(Serialize, Clone)]
pub struct UpdateInfo {
    pub local: String,
    pub online_hex: String,
    pub online_equip: String,
    pub up_to_date: bool,
    pub checked_at: String,
}

/// 从 JS 文本中提取 "version":"x.y.z"
fn extract_version(text: &str) -> Option<String> {
    // 尽量少解析：找 "version" : "..." （容忍空白）
    let mut rest = text;
    while let Some(i) = rest.find("\"version\"") {
        let tail = &rest[i + 9..];
        // 跳过空白和冒号
        let t = tail.trim_start().trim_start_matches(':').trim_start();
        if let Some(end) = t.find('"') {
            let start = end + 1;
            if let Some(e2) = t[start..].find('"') {
                return Some(t[start..start + e2].to_string());
            }
        }
        rest = tail;
    }
    None
}

fn fetch_version(url: &str) -> Result<String, String> {
    let resp = ureq::get(url)
        .timeout(std::time::Duration::from_secs(15))
        .call()
        .map_err(|e| format!("请求失败：{}", e))?;
    let text = resp.into_string().map_err(|e| format!("读取响应失败：{}", e))?;
    // 文件约 200KB，截断处理也行，但 version 在头部附近，取前 8KB 足够
    let head = &text[..text.len().min(8192)];
    extract_version(head).ok_or_else(|| "响应中未找到 version 字段".to_string())
}

#[tauri::command]
pub fn check_data_update() -> Result<UpdateInfo, String> {
    let hex_v = fetch_version(HEX_URL)?;
    let equip_v = fetch_version(EQUIP_URL)?;
    let up_to_date = hex_v == LOCAL_DATA_VERSION && equip_v == LOCAL_DATA_VERSION;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    Ok(UpdateInfo {
        local: LOCAL_DATA_VERSION.into(),
        online_hex: hex_v,
        online_equip: equip_v,
        up_to_date,
        checked_at: format_timestamp(now),
    })
}

fn format_timestamp(secs: u64) -> String {
    // 简易 UTC+8 时间戳格式化，避免引入 chrono
    let days = secs / 86400;
    let rem = secs % 86400;
    let (h, m, s) = ((rem / 3600 + 8) % 24, (rem % 3600) / 60, rem % 60);
    // 从 1970-01-01 推算日期（ civil 算法）
    let z = days as i64 + 719468;
    let era = z / 146097;
    let doe = z % 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mth = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mth <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, mth, d, h, m, s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_version() {
        let js = r#"var hex = {"season":"s19","version":"16.24","data":{...}};"#;
        assert_eq!(extract_version(js), Some("16.24".into()));
        assert_eq!(extract_version("no version here"), None);
        let js2 = r#"{"version":"16.25.1","data":{}}"#;
        assert_eq!(extract_version(js2), Some("16.25.1".into()));
    }

    #[test]
    fn test_format_timestamp() {
        // 2026-01-01 00:00:00 UTC = 1767225600
        let t = format_timestamp(1767225600);
        assert!(t.starts_with("2026-01-01 08:"), "UTC+8: {}", t);
    }

    #[test]
    fn test_local_version_set() {
        assert!(!LOCAL_DATA_VERSION.is_empty());
    }
}
