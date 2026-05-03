mod commands;
mod core;

use commands::{move_assets, preview_data_url, scan_folder, set_rating, toggle_reject, undo_last};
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
            undo_last
        ])
        .run(tauri::generate_context!())
        .expect("error while running Photo Cull");
}
