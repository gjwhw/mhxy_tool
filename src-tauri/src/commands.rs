use base64::Engine;
use serde_json::json;
use std::fs;
use std::io::Cursor;
use tauri::{AppHandle, Emitter, Manager};

use crate::{config, ghost, ocr, screenshot};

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
pub async fn take_screenshot(app: AppHandle) -> Result<serde_json::Value, String> {
    let app_handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let img = screenshot::capture_fullscreen().ok_or("截图失败")?;

        // 转为 PNG bytes
        let mut png_buf = Cursor::new(Vec::new());
        img.write_to(&mut png_buf, image::ImageFormat::Png)
            .map_err(|e| format!("PNG编码失败: {}", e))?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(png_buf.into_inner());
        let data_url = format!("data:image/png;base64,{}", b64);

        // 发送事件到前端
        app_handle
            .emit("screenshot-taken", &data_url)
            .map_err(|e| format!("事件发送失败: {}", e))?;

        Ok(json!({ "dataUrl": data_url }))
    })
    .await
    .map_err(|e| format!("任务执行失败: {}", e))?
}

#[tauri::command]
pub fn get_map_image(map_id: String) -> Result<String, String> {
    let maps = ghost::load_maps();
    let entry = maps
        .values()
        .flatten()
        .find(|m| m.id == map_id)
        .ok_or_else(|| format!("未找到地图: {}", map_id))?;

    let img_path = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("data")
        .join("maps")
        .join(&entry.file);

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
