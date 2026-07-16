// 窗口几何信息持久化：记住用户调整后的窗口大小，下次启动恢复
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// 窗口 label → 创建时间（用于跳过初始 content-based 自动 resize）
fn created_map() -> &'static Mutex<HashMap<String, Instant>> {
    static MAP: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 窗口 label → 上次保存时间（节流用）
fn throttle_map() -> &'static Mutex<HashMap<String, Instant>> {
    static MAP: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 创建后等待时间（跳过前端 resetWindowToContent 的 setTimeout 2s）
const COOLDOWN_SECS: u64 = 5;
/// 两次保存最小间隔
const THROTTLE_MS: u64 = 400;

/// 标记窗口已创建，冷却期结束后才允许保存几何信息
pub fn mark_created(label: &str) {
    let mut map = created_map().lock().unwrap();
    map.insert(label.to_string(), Instant::now());
}

/// 检查是否应该保存此窗口的几何信息（冷却期已过 + 节流未触发）
pub fn should_save(label: &str) -> bool {
    {
        let map = created_map().lock().unwrap();
        match map.get(label) {
            Some(created) if created.elapsed() >= Duration::from_secs(COOLDOWN_SECS) => {}
            _ => return false,
        }
    }
    {
        let mut map = throttle_map().lock().unwrap();
        let now = Instant::now();
        if let Some(last) = map.get(label) {
            if now.duration_since(*last) < Duration::from_millis(THROTTLE_MS) {
                return false;
            }
        }
        map.insert(label.to_string(), now);
    }
    true
}

/// 保存窗口几何信息到 local_storage
pub fn save_geometry(label: &str, width: f64, height: f64) {
    let value = format!("{:.0}x{:.0}", width, height);
    let _ = web_local_storage_api::set_item(&format!("win_geom_{label}"), &value);
}

/// 加载窗口几何信息，返回 (width, height)，非法值返回 None
pub fn load_geometry(label: &str) -> Option<(f64, f64)> {
    let raw = web_local_storage_api::get_item(&format!("win_geom_{label}"))
        .ok()
        .flatten()?;
    let (w_str, h_str) = raw.split_once('x')?;
    let w: f64 = w_str.parse().ok()?;
    let h: f64 = h_str.parse().ok()?;
    // 最小尺寸门槛，防止脏数据
    if w >= 300.0 && h >= 200.0 {
        Some((w, h))
    } else {
        None
    }
}

/// 清除所有窗口几何信息（reset 时调用）
pub fn clear_all() {
    let labels = [
        "main", "custom-fan", "fan-curves", "fan-data", "fan-profiles",
        "keyboard-extra", "keyboard-remap", "rgb-keyboard",
        "battery", "diagnostics", "settings",
    ];
    for label in labels {
        let _ = web_local_storage_api::remove_item(&format!("win_geom_{label}"));
    }
}
