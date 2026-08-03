use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use tauri::{AppHandle, Manager};

use crate::{config, ghost, ocr, screenshot, tencent_ocr, baidu_ocr};

/// OCR 密钥配置：前端「设置」页读写这 4 个字段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrConfig {
    pub baidu_api_key: String,
    pub baidu_secret_key: String,
    pub tencent_secret_id: String,
    pub tencent_secret_key: String,
}

/// 地图图片缓存：map_id → 已读取的原始字节。
/// 避免每次切地图都重新 fs::read + base64 编码（图片已 ~100KB）。
static MAP_IMAGE_CACHE: LazyLock<Mutex<HashMap<String, Vec<u8>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[tauri::command]
pub fn get_maps(ghost_type: String) -> Result<Vec<ghost::MapEntry>, String> {
    let maps = ghost::load_maps();
    maps.get(&ghost_type)
        .cloned()
        .ok_or_else(|| format!("未知的鬼类型: {}", ghost_type))
}

#[tauri::command]
pub fn calculate_range(
    map_id: String,
    x: i32,
    y: i32,
    ghost_type: String,
) -> Result<ghost::RangeResult, String> {
    ghost::calculate_range(&map_id, x, y, &ghost_type)
        .ok_or_else(|| format!("无法计算范围: map_id={}, x={}, y={}, ghost_type={}", map_id, x, y, ghost_type))
}

#[tauri::command]
pub fn ocr_from_clipboard() -> Result<Option<ocr::OcrResult>, String> {
    let img = screenshot::read_clipboard_image().ok_or("无法从剪贴板读取图片")?;
    Ok(ocr::ocr_image_full(&img))
}

#[tauri::command]
pub fn ocr_from_base64(b64_data: String) -> Result<Option<ocr::OcrResult>, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&b64_data)
        .map_err(|e| format!("Base64解码失败: {}", e))?;
    let img = image::load_from_memory(&bytes)
        .map_err(|e| format!("图片解析失败: {}", e))?;
    Ok(ocr::ocr_image_full(&img))
}

#[tauri::command]
pub async fn take_screenshot() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        // 必须找到游戏窗口，没开游戏不截图（避免误识别桌面文字）
        let mut img = match screenshot::capture_game_window() {
            Some(img) => {
                eprintln!("[OCR] 已截取游戏窗口 {}x{}", img.width(), img.height());
                img
            }
            None => {
                eprintln!("[OCR] 未找到游戏窗口，跳过截图");
                return Ok(json!(null));
            }
        };

        // 裁剪右侧面板区域（抓鬼任务面板在游戏窗口右侧约 1/4）
        // 避免识别到左上角的角色当前坐标干扰
        let panel_left = img.width() * 3 / 4;
        if panel_left < img.width() {
            eprintln!("[OCR] 裁剪右侧面板区域: left={}, width={}", panel_left, img.width() - panel_left);
            img = img.crop_imm(panel_left, 0, img.width() - panel_left, img.height());
        }

        // 未配置任何云 OCR 密钥时，直接报错提示去设置页填写，
        // 不再静默回退本地 WinRT OCR（开源版默认无密钥，需用户显式配置）。
        if !config::has_any_cloud_ocr() {
            return Ok(json!({
                "error": "未配置 OCR 密钥，请在「设置」页填写百度云或腾讯云 OCR 密钥"
            }));
        }

        // OCR引擎优先级：百度OCR → 腾讯云OCR
        // 每个 OCR 引擎内部会校验抓鬼关键词，非抓鬼文字直接返回 null
        let ocr_result = {
            // 1. 尝试百度OCR
            eprintln!("[OCR] 尝试百度OCR...");
            if let Some(result) = baidu_ocr::ocr_image_baidu(&img) {
                eprintln!("[OCR] 百度OCR成功: x={}, y={}, map_id={:?}, ghost_index={:?}",
                    result.x, result.y, result.map_id, result.ghost_index);
                Some(result)
            } else {
                // 2. 尝试腾讯云OCR
                eprintln!("[OCR] 百度OCR失败，尝试腾讯云OCR...");
                if let Some(result) = tencent_ocr::ocr_image_tencent(&img) {
                    eprintln!("[OCR] 腾讯云OCR成功: x={}, y={}, map_id={:?}, ghost_index={:?}",
                        result.x, result.y, result.map_id, result.ghost_index);
                    Some(result)
                } else {
                    None
                }
            }
        };

        if let Some(ocr_result) = ocr_result {
            return Ok(json!({
                "x": ocr_result.x,
                "y": ocr_result.y,
                "map_id": ocr_result.map_id,
                "ghost_index": ocr_result.ghost_index,
            }));
        }

        eprintln!("[OCR] 所有OCR引擎均未识别到坐标，返回 null");
        Ok(json!(null))
    })
    .await
    .map_err(|e| format!("任务执行失败: {}", e))?
}

/// 调试用：返回截图的 base64 图片
#[tauri::command]
pub fn debug_screenshot() -> Result<String, String> {

    use std::io::Cursor;
    // 优先截取游戏窗口，失败则截全屏
    let img = match screenshot::capture_game_window() {
        Some(img) => {
            eprintln!("[debug_screenshot] 截取游戏窗口 {}x{}", img.width(), img.height());
            img
        }
        None => {
            eprintln!("[debug_screenshot] 未找到游戏窗口，截取全屏");
            screenshot::capture_fullscreen().ok_or("截图失败")?
        }
    };
    eprintln!("[debug_screenshot] 最终截图尺寸: {}x{}", img.width(), img.height());
    let mut buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)
        .map_err(|e| format!("PNG编码失败: {}", e))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(&buf))
}

/// 编译时内嵌的地图图片：file_name → 字节。
/// 使单 exe（免安装版）无需外部 data/ 目录即可显示地图。
/// maps.json 引用的全部 20 张 jpg 都在此内嵌（总体积约 4MB）。
fn embedded_map_bytes(file_name: &str) -> Option<&'static [u8]> {
    Some(match file_name {
        "aolai.jpg" => include_bytes!("../../data/maps/aolai.jpg"),
        "baoxiang.jpg" => include_bytes!("../../data/maps/baoxiang.jpg"),
        "beiju.jpg" => include_bytes!("../../data/maps/beiju.jpg"),
        "boyue.jpg" => include_bytes!("../../data/maps/boyue.jpg"),
        "changshou.jpg" => include_bytes!("../../data/maps/changshou.jpg"),
        "datang.jpg" => include_bytes!("../../data/maps/datang.jpg"),
        "diyu3.jpg" => include_bytes!("../../data/maps/diyu3.jpg"),
        "haidi.jpg" => include_bytes!("../../data/maps/haidi.jpg"),
        "huaguo.jpg" => include_bytes!("../../data/maps/huaguo.jpg"),
        "jiangnan.jpg" => include_bytes!("../../data/maps/jiangnan.jpg"),
        "jianye.jpg" => include_bytes!("../../data/maps/jianye.jpg"),
        "nuwa.jpg" => include_bytes!("../../data/maps/nuwa.jpg"),
        "nvercun.jpg" => include_bytes!("../../data/maps/nvercun.jpg"),
        "putuoshan.jpg" => include_bytes!("../../data/maps/putuoshan.jpg"),
        "qilin.jpg" => include_bytes!("../../data/maps/qilin.jpg"),
        "tiangong.jpg" => include_bytes!("../../data/maps/tiangong.jpg"),
        "wanzi.jpg" => include_bytes!("../../data/maps/wanzi.jpg"),
        "wuzhuangguan.jpg" => include_bytes!("../../data/maps/wuzhuangguan.jpg"),
        "xiliang.jpg" => include_bytes!("../../data/maps/xiliang.jpg"),
        "zhuzi.jpg" => include_bytes!("../../data/maps/zhuzi.jpg"),
        _ => return None,
    })
}

/// 尝试多个候选根目录，定位 data/maps/{file} 的实际磁盘路径。
/// 找不到返回 Err 携带所有搜索过的路径。
fn locate_map_image(app: &AppHandle, file_name: &str) -> Result<PathBuf, String> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()));

    let candidates: [Option<PathBuf>; 5] = [
        // 1. exe 同目录的 data/（便携分发：exe + data 在同一目录）
        exe_dir.clone(),
        // 2. Tauri 安装包资源目录（MSI/NSIS 安装后 resource 落地点）
        app.path().resource_dir().ok(),
        // 3. 向上 4 级（dev 模式：src-tauri/target/debug/ → 项目根）
        exe_dir.as_ref().and_then(|_| {
            std::env::current_exe().ok().and_then(|exe| {
                exe.parent()
                    .and_then(|p| p.parent())
                    .and_then(|p| p.parent())
                    .and_then(|p| p.parent())
                    .map(|p| p.to_path_buf())
            })
        }),
        // 4. 当前工作目录
        std::env::current_dir().ok(),
        // 5. exe 向上 1 级（target/release/ → target/，兼容部分布局）
        exe_dir.as_ref().and_then(|p| p.parent().map(|x| x.to_path_buf())),
    ];

    for base in candidates.iter().flatten() {
        let p = base.join("data").join("maps").join(file_name);
        if p.exists() {
            return Ok(p);
        }
    }

    let searched: Vec<String> = candidates
        .iter()
        .filter_map(|c| c.as_ref().map(|p| p.join("data/maps").display().to_string()))
        .collect();
    Err(format!(
        "找不到地图图片: {}, 搜索路径: {}",
        file_name,
        searched.join("; ")
    ))
}

#[tauri::command]
pub fn get_map_image(app: AppHandle, map_id: String) -> Result<String, String> {
    let maps = ghost::load_maps();
    let entry = maps
        .values()
        .flatten()
        .find(|m| m.id == map_id)
        .ok_or_else(|| format!("未找到地图: {}", map_id))?;

    // 命中缓存：直接 base64 返回（避免重复读盘 + 编码）
    let bytes = {
        let cache = MAP_IMAGE_CACHE.lock().expect("MAP_IMAGE_CACHE poisoned");
        if let Some(b) = cache.get(&map_id) {
            b.clone()
        } else {
            drop(cache);
            // 优先用编译时内嵌的字节（免安装版无需外部 data/ 目录）；
            // 内嵌未命中时回退到磁盘查找（兼容旧式 data/ 分发）。
            let b = if let Some(embedded) = embedded_map_bytes(&entry.file) {
                embedded.to_vec()
            } else {
                let img_path = locate_map_image(&app, &entry.file)?;
                fs::read(&img_path)
                    .map_err(|e| format!("读取地图图片失败: {}: {}", img_path.display(), e))?
            };
            let mut cache = MAP_IMAGE_CACHE.lock().expect("MAP_IMAGE_CACHE poisoned");
            cache.insert(map_id.clone(), b.clone());
            b
        }
    };

    // 优化后全是真 JPEG；保留扩展名判断仅为向后兼容偶发 .png 资源。
    let mime = if entry.file.ends_with(".png") {
        "image/png"
    } else {
        "image/jpeg"
    };

    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok(format!("data:{};base64,{}", mime, b64))
}

#[tauri::command]
pub fn set_always_on_top(app: AppHandle, top: bool) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("找不到主窗口")?;
    window
        .set_always_on_top(top)
        .map_err(|e| format!("设置置顶失败: {}", e))?;

    // 保存到配置
    let mut cfg = config::load_config();
    cfg.always_on_top = top;
    config::save_config(&cfg);

    Ok(())
}

#[tauri::command]
pub fn set_theme(theme: String) -> Result<(), String> {
    config::set_theme(&theme);
    Ok(())
}

#[tauri::command]
pub fn get_theme() -> Result<String, String> {
    Ok(config::get_theme())
}

#[tauri::command]
pub fn close_window(app: AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("找不到主窗口")?;
    window
        .close()
        .map_err(|e| format!("关闭窗口失败: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn minimize_to_tray(app: AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("找到不主窗口")?;
    window
        .hide()
        .map_err(|e| format!("隐藏窗口失败: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn crop_and_ocr(x1: i32, y1: i32, x2: i32, y2: i32) -> Result<Option<ocr::OcrResult>, String> {
    let img = screenshot::capture_region(x1, y1, x2, y2).ok_or("区域截图失败")?;
    Ok(ocr::ocr_image_full(&img))
}

/// 读取 OCR 密钥配置（明文返回，本地 config 无加密需求）。
#[tauri::command]
pub fn get_ocr_config() -> Result<OcrConfig, String> {
    let c = config::load_config();
    Ok(OcrConfig {
        baidu_api_key: c.baidu_api_key,
        baidu_secret_key: c.baidu_secret_key,
        tencent_secret_id: c.tencent_secret_id,
        tencent_secret_key: c.tencent_secret_key,
    })
}

/// 保存 OCR 密钥配置：读现有 config → 覆盖 4 字段 → 落盘。
/// 百度 token 缓存会在下次请求时按 api_key 校验失效，无需额外清理。
#[tauri::command]
pub fn set_ocr_config(
    baidu_api_key: String,
    baidu_secret_key: String,
    tencent_secret_id: String,
    tencent_secret_key: String,
) -> Result<(), String> {
    let mut cfg = config::load_config();
    cfg.baidu_api_key = baidu_api_key;
    cfg.baidu_secret_key = baidu_secret_key;
    cfg.tencent_secret_id = tencent_secret_id;
    cfg.tencent_secret_key = tencent_secret_key;
    config::save_config(&cfg);
    Ok(())
}
