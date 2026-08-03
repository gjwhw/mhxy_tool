use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme: String,
    pub window_x: i32,
    pub window_y: i32,
    pub window_width: i32,
    pub window_height: i32,
    #[serde(rename = "always_on_top")]
    pub always_on_top: bool,
    // 云 OCR 密钥：开源版默认为空，用户在「设置」页填写后落盘。
    // #[serde(default)] 保证旧 config.json（无这些字段）能正常反序列化。
    #[serde(default)]
    pub baidu_api_key: String,
    #[serde(default)]
    pub baidu_secret_key: String,
    #[serde(default)]
    pub tencent_secret_id: String,
    #[serde(default)]
    pub tencent_secret_key: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            window_x: 100,
            window_y: 100,
            window_width: 420,
            window_height: 700,
            always_on_top: false,
            baidu_api_key: String::new(),
            baidu_secret_key: String::new(),
            tencent_secret_id: String::new(),
            tencent_secret_key: String::new(),
        }
    }
}

fn config_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join("config.json");
            if p.exists() {
                return p;
            }
        }
    }
    PathBuf::from("config.json")
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(config: &AppConfig) {
    let path = config_path();
    if let Ok(content) = serde_json::to_string_pretty(config) {
        let _ = fs::write(path, content);
    }
}

pub fn get_theme() -> String {
    load_config().theme
}

/// 一次性读出全部云 OCR 密钥，供 OCR 模块使用。
/// 返回 (baidu_api_key, baidu_secret_key, tencent_secret_id, tencent_secret_key)。
pub fn get_ocr_keys() -> (String, String, String, String) {
    let c = load_config();
    (
        c.baidu_api_key,
        c.baidu_secret_key,
        c.tencent_secret_id,
        c.tencent_secret_key,
    )
}

/// 是否配置了至少一组云 OCR 密钥（用于决定截图时是报错还是走降级链）。
pub fn has_any_cloud_ocr() -> bool {
    let (bk, bs, tk, ts) = get_ocr_keys();
    (!bk.is_empty() && !bs.is_empty()) || (!tk.is_empty() && !ts.is_empty())
}

pub fn set_theme(theme: &str) {
    let mut config = load_config();
    config.theme = theme.to_string();
    save_config(&config);
}
