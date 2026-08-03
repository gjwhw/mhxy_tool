mod ghost;
mod ocr;
mod screenshot;
mod config;
mod tencent_ocr;
mod baidu_ocr;
mod hotkey;
mod tray;
mod commands;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            tray::setup_tray(app.handle())?;

            // 用 Win32 底层键盘钩子监听 F8（不独占，其他程序正常使用）
            crate::hotkey::start_f8_hook(app.handle().clone());
            eprintln!("[Hotkey] F8 键盘钩子已启动");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_maps,
            commands::calculate_range,
            commands::ocr_from_clipboard,
            commands::ocr_from_base64,
            commands::take_screenshot,
            commands::debug_screenshot,
            commands::get_map_image,
            commands::set_always_on_top,
            commands::set_theme,
            commands::get_theme,
            commands::close_window,
            commands::minimize_to_tray,
            commands::crop_and_ocr,
            commands::get_ocr_config,
            commands::set_ocr_config,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
