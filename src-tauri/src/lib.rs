mod commands;
mod core;

use commands::{
    move_assets, preview_data_url, scan_folder, set_rating, toggle_reject, trash_assets, undo_last,
    thumbnail_file_path, window_close, window_minimize, window_start_dragging, window_toggle_maximize,
};
use core::catalog::CatalogState;
use std::sync::Mutex;

pub struct AppState {
    catalog: Mutex<CatalogState>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            catalog: Mutex::new(CatalogState::default()),
        }
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            scan_folder,
            preview_data_url,
            set_rating,
            toggle_reject,
            move_assets,
            trash_assets,
            thumbnail_file_path,
            undo_last,
            window_minimize,
            window_toggle_maximize,
            window_close,
            window_start_dragging
        ])
        .run(tauri::generate_context!())
        .expect("error while running Photo Cull");
}
