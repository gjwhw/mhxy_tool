mod ghost;
mod ocr;
mod screenshot;
mod config;
mod commands;
mod tray;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            tray::setup_tray(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_maps,
            commands::calculate_range,
            commands::ocr_from_clipboard,
            commands::ocr_from_base64,
            commands::take_screenshot,
            commands::get_map_image,
            commands::set_always_on_top,
            commands::set_theme,
            commands::get_theme,
            commands::close_window,
            commands::minimize_to_tray,
            commands::crop_and_ocr,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
