use base64::Engine;
use serde_json::json;
use std::fs;
use tauri::{AppHandle, Manager};

use crate::{config, ghost, ocr, screenshot, tencent_ocr, baidu_ocr};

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

        // OCR引擎优先级：百度OCR → 腾讯云OCR → 本地WinRT OCR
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
                    // 3. 尝试本地WinRT OCR
                    eprintln!("[OCR] 腾讯云OCR失败，尝试本地WinRT OCR...");
                    ocr::ocr_image_full(&img)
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

#[tauri::command]
pub fn get_map_image(app: AppHandle, map_id: String) -> Result<String, String> {
    let maps = ghost::load_maps();
    let entry = maps
        .values()
        .flatten()
        .find(|m| m.id == map_id)
        .ok_or_else(|| format!("未找到地图: {}", map_id))?;

    // 尝试多个路径定位 data/maps/ 目录
    let candidates = [
        // 1. exe 同目录（发布版：exe 和 data/ 在一起）
        std::env::current_exe().ok().and_then(|exe| exe.parent().map(|p| p.to_path_buf())),
        // 2. 向上 3 级（dev 模式：src-tauri/target/debug/ → 项目根）
        std::env::current_exe().ok().and_then(|exe| {
            exe.parent()
                .and_then(|p| p.parent())
                .and_then(|p| p.parent())
                .and_then(|p| p.parent())
                .map(|p| p.to_path_buf())
        }),
        // 3. 当前工作目录
        std::env::current_dir().ok(),
        // 4. Tauri 资源目录
        app.path().resource_dir().ok(),
    ];

    let mut img_path = None;
    for base in candidates.iter().flatten() {
        let p = base.join("data").join("maps").join(&entry.file);
        if p.exists() {
            img_path = Some(p);
            break;
        }
    }

    let img_path = img_path.ok_or_else(|| {
        let searched: Vec<String> = candidates.iter()
            .filter_map(|c| c.as_ref().map(|p| p.join("data/maps").display().to_string()))
            .collect();
        format!("找不到地图图片: {}, 搜索路径: {}", entry.file, searched.join("; "))
    })?;
    let bytes = fs::read(&img_path).map_err(|e| format!("读取地图图片失败: {}: {}", img_path.display(), e))?;

    // 根据扩展名判断 MIME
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
