use crate::preset_manager::{get_presets, save_preset, load_preset, update_preset, delete_preset, rename_preset};
use serde_json::Value;

/// 获取预设列表
#[tauri::command]
pub async fn get_preset_list() -> Result<Value, String> {
    let presets = get_presets()?;
    Ok(serde_json::to_value(presets).map_err(|e| e.to_string())?)
}

/// 保存预设
#[tauri::command]
pub async fn save_preset_cmd(
    name: String,
    description: String,
    configs: Value,
) -> Result<String, String> {
    save_preset(name, description, configs)?;
    Ok("预设保存成功".to_string())
}

/// 加载预设
#[tauri::command]
pub async fn load_preset_cmd(name: String) -> Result<Value, String> {
    let preset = load_preset(name)?;
    Ok(serde_json::to_value(preset).map_err(|e| e.to_string())?)
}

/// 更新预设（覆盖 configs）
#[tauri::command]
pub async fn update_preset_cmd(
    name: String,
    configs: Value,
    new_description: Option<String>,
) -> Result<String, String> {
    update_preset(name, configs, new_description)?;
    Ok("预设已更新".to_string())
}

/// 删除预设
#[tauri::command]
pub async fn delete_preset_cmd(name: String) -> Result<String, String> {
    delete_preset(name)?;
    Ok("预设删除成功".to_string())
}

/// 重命名预设
#[tauri::command]
pub async fn rename_preset_cmd(
    old_name: String,
    new_name: String,
    new_description: Option<String>,
) -> Result<String, String> {
    rename_preset(old_name, new_name, new_description)?;
    Ok("预设重命名成功".to_string())
}

// ============================================================================
// LFM BOP 缓存相关功能
// ============================================================================

use std::fs;
use std::path::PathBuf;
use chrono::{Utc, Timelike, Datelike, TimeZone};

const LFM_API_URL: &str = "https://api3.lowfuelmotorsport.com/api/hotlaps/getAccBop";
const CACHE_FILENAME: &str = "lfm_bop_cache.json";

/// LFM 缓存数据结构
#[derive(serde::Serialize, serde::Deserialize, Debug)]
struct LfmBopCache {
    /// 数据
    data: serde_json::Value,
    /// 最后成功获取时间（UTC 毫秒时间戳）
    last_fetched_at: i64,
    /// 数据来源时间戳（可选，来自 LFM API 响应）
    source_timestamp: Option<i64>,
}

/// 缓存状态响应
#[derive(serde::Serialize)]
struct LfmBopCacheStatus {
    exists: bool,
    is_valid: bool,
    last_fetched_at: Option<i64>,
    next_update_at: Option<i64>,
    message: String,
}

/// 获取缓存文件路径
fn get_cache_file_path() -> Result<PathBuf, String> {
    let app_data = dirs::config_dir()
        .ok_or_else(|| "无法获取应用数据目录".to_string())?;
    let cache_dir = app_data.join("acc-config-generator").join("cache");
    fs::create_dir_all(&cache_dir)
        .map_err(|e| format!("创建缓存目录失败: {}", e))?;
    Ok(cache_dir.join(CACHE_FILENAME))
}

/// 判断是否需要按周更新
/// 规则：每周一 CE(S)T 00:30 后检查更新
/// 使用 UTC 计算：CE(S)T 00:30 = UTC 周日 22:30（冬令时）/ 周日 23:30（夏令时）
/// 简化：使用 UTC 周日 22:30 到周一 00:30 作为更新窗口
fn should_refresh_weekly(last_fetched_at: i64, now_utc: i64) -> bool {
    // 如果从未缓存或缓存时间无效，需要刷新
    if last_fetched_at <= 0 {
        return true;
    }
    
    // 计算本周一的更新时间点（UTC）
    // CE(S)T 00:30 周一 ≈ UTC 周日 22:30-23:30
    // 简化方案：使用 UTC 周日 23:00 作为更新触发点
    let now_utc_dt = if now_utc > 0 {
        Utc.timestamp_millis_opt(now_utc).unwrap()
    } else {
        Utc::now()
    };
    
    // 找到本周的周日（星期一前 6 天）
    let days_from_monday = now_utc_dt.weekday().num_days_from_monday() as i64;
    let days_to_sunday = (6 - days_from_monday % 7) as i64;
    let this_sunday = (now_utc_dt - chrono::Duration::days(days_to_sunday))
        .with_hour(23)
        .and_then(|d: chrono::DateTime<Utc>| d.with_minute(0))
        .and_then(|d: chrono::DateTime<Utc>| d.with_second(0))
        .and_then(|d: chrono::DateTime<Utc>| d.with_nanosecond(0));
    
    if let Some(sunday_23_utc) = this_sunday {
        let update_time: i64 = sunday_23_utc.timestamp_millis();
        
        // 如果当前时间已过本周更新点，且缓存时间早于更新点，则需要刷新
        if now_utc >= update_time && last_fetched_at < update_time {
            return true;
        }
    }
    
    false
}

/// 读取缓存文件
fn read_cache() -> Result<LfmBopCache, String> {
    let cache_path = get_cache_file_path()?;
    let content = fs::read_to_string(&cache_path)
        .map_err(|e| format!("读取缓存文件失败: {}", e))?;
    let cache: LfmBopCache = serde_json::from_str(&content)
        .map_err(|e| format!("解析缓存文件失败: {}", e))?;
    Ok(cache)
}

/// 写入缓存文件
fn write_cache(data: serde_json::Value, source_timestamp: Option<i64>) -> Result<(), String> {
    let cache_path = get_cache_file_path()?;
    let cache = LfmBopCache {
        data,
        last_fetched_at: Utc::now().timestamp_millis(),
        source_timestamp,
    };
    let json = serde_json::to_string_pretty(&cache)
        .map_err(|e| format!("序列化缓存失败: {}", e))?;
    fs::write(&cache_path, json)
        .map_err(|e| format!("写入缓存文件失败: {}", e))?;
    Ok(())
}

/// 从 LFM API 获取数据
async fn fetch_from_lfm_api() -> Result<serde_json::Value, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {}", e))?;
    
    let response = client
        .get(LFM_API_URL)
        .header("Accept", "application/json")
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .send()
        .await
        .map_err(|e| format!("请求 LFM API 失败: {}", e))?;
    
    if !response.status().is_success() {
        return Err(format!("LFM API 返回错误状态: {}", response.status()));
    }
    
    let text = response.text().await
        .map_err(|e| format!("读取响应内容失败: {}", e))?;
    
    let json: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("解析 JSON 响应失败: {}", e))?;
    
    Ok(json)
}

/// 获取 LFM BOP 缓存数据（带周更检查）
#[tauri::command]
pub async fn get_lfm_bop_cached(force_refresh: bool) -> Result<Value, String> {
    let now_utc = Utc::now().timestamp_millis();
    
    // 尝试读取缓存
    let cache_result = read_cache();
    
    match cache_result {
        Ok(cache) => {
            // 检查是否需要刷新
            let need_refresh = force_refresh || should_refresh_weekly(cache.last_fetched_at, now_utc);
            
            if !need_refresh {
                // 返回缓存数据
                return Ok(serde_json::json!({
                    "success": true,
                    "data": cache.data,
                    "from_cache": true,
                    "last_fetched_at": cache.last_fetched_at,
                    "source_timestamp": cache.source_timestamp,
                    "message": "使用缓存数据"
                }));
            }
            
            // 需要刷新，尝试从 API 获取
            match fetch_from_lfm_api().await {
                Ok(new_data) => {
                    // 写入新缓存
                    let source_ts = new_data
                        .get("timestamp")
                        .and_then(|v| v.as_i64())
                        .map(|v| if v < 1000000000000 { v * 1000 } else { v });
                    
                    if let Err(e) = write_cache(new_data.clone(), source_ts) {
                        return Ok(serde_json::json!({
                            "success": true,
                            "data": cache.data,
                            "from_cache": true,
                            "from_api": true,
                            "cache_write_failed": true,
                            "cache_error": e,
                            "last_fetched_at": cache.last_fetched_at,
                            "source_timestamp": source_ts,
                            "message": "成功获取新数据，但缓存写入失败，使用新数据"
                        }));
                    }
                    
                    return Ok(serde_json::json!({
                        "success": true,
                        "data": new_data,
                        "from_cache": false,
                        "from_api": true,
                        "last_fetched_at": Utc::now().timestamp_millis(),
                        "source_timestamp": source_ts,
                        "message": "成功更新缓存"
                    }));
                }
                Err(e) => {
                    // API 请求失败，回退到旧缓存
                    return Ok(serde_json::json!({
                        "success": true,
                        "data": cache.data,
                        "from_cache": true,
                        "from_api": false,
                        "api_error": e,
                        "last_fetched_at": cache.last_fetched_at,
                        "source_timestamp": cache.source_timestamp,
                        "message": format!("API 请求失败，使用缓存: {}", e)
                    }));
                }
            }
        }
        Err(_) => {
            // 无缓存，强制从 API 获取
            if force_refresh {
                match fetch_from_lfm_api().await {
                    Ok(new_data) => {
                        let source_ts = new_data
                            .get("timestamp")
                            .and_then(|v| v.as_i64())
                            .map(|v| if v < 1000000000000 { v * 1000 } else { v });
                        
                        if let Err(e) = write_cache(new_data.clone(), source_ts) {
                            return Ok(serde_json::json!({
                                "success": true,
                                "data": new_data,
                                "from_cache": false,
                                "from_api": true,
                                "cache_write_failed": true,
                                "cache_error": e,
                                "source_timestamp": source_ts,
                                "message": "成功获取新数据，但缓存写入失败"
                            }));
                        }
                        
                        return Ok(serde_json::json!({
                            "success": true,
                            "data": new_data,
                            "from_cache": false,
                            "from_api": true,
                            "last_fetched_at": Utc::now().timestamp_millis(),
                            "source_timestamp": source_ts,
                            "message": "成功获取并缓存数据"
                        }));
                    }
                    Err(e) => {
                        return Ok(serde_json::json!({
                            "success": false,
                            "data": serde_json::Value::Null,
                            "from_cache": false,
                            "from_api": false,
                            "error": e,
                            "message": "无法获取 LFM BOP 数据"
                        }));
                    }
                }
            } else {
                return Ok(serde_json::json!({
                    "success": false,
                    "data": serde_json::Value::Null,
                    "from_cache": false,
                    "from_api": false,
                    "error": "无缓存数据",
                    "message": "无本地缓存数据"
                }));
            }
        }
    }
}

/// 获取 LFM BOP 缓存状态
#[tauri::command]
pub async fn get_lfm_bop_cache_status() -> Result<Value, String> {
    let now_utc = Utc::now().timestamp_millis();
    
    match read_cache() {
        Ok(cache) => {
            let need_refresh = should_refresh_weekly(cache.last_fetched_at, now_utc);
            
            Ok(serde_json::to_value(LfmBopCacheStatus {
                exists: true,
                is_valid: !need_refresh,
                last_fetched_at: Some(cache.last_fetched_at),
                next_update_at: None,
                message: if need_refresh {
                    "缓存需要更新".to_string()
                } else {
                    "缓存有效".to_string()
                },
            }).map_err(|e| e.to_string())?)
        }
        Err(_) => {
            Ok(serde_json::to_value(LfmBopCacheStatus {
                exists: false,
                is_valid: false,
                last_fetched_at: None,
                next_update_at: None,
                message: "无缓存数据".to_string(),
            }).map_err(|e| e.to_string())?)
        }
    }
}

///() 清除 LFM BOP 缓存
#[tauri::command]
pub async fn clear_lfm_bop_cache() -> Result<Value, String> {
    let cache_path = get_cache_file_path()?;
    
    if cache_path.exists() {
        fs::remove_file(&cache_path)
            .map_err(|e| format!("删除缓存文件失败: {}", e))?;
        
        Ok(serde_json::json!({
            "success": true,
            "message": "缓存已清除"
        }))
    } else {
        Ok(serde_json::json!({
            "success": true,
            "message": "缓存文件不存在"
        }))
    }
}
