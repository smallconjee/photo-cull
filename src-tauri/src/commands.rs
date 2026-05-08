use crate::{
    core::{
        actions,
        types::{FileRole, LogicalAsset, MoveRequest, ScanResult, TrashRequest},
    },
    AppState,
};
use base64::{engine::general_purpose, Engine as _};
use image::ImageFormat;
use std::{fs, io::Cursor, path::PathBuf};
use tauri::{State, Window};

#[tauri::command]
pub fn window_minimize(window: Window) -> Result<(), String> {
    window.minimize().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn window_toggle_maximize(window: Window) -> Result<(), String> {
    if window.is_maximized().map_err(|error| error.to_string())? {
        window.unmaximize().map_err(|error| error.to_string())
    } else {
        window.maximize().map_err(|error| error.to_string())
    }
}

#[tauri::command]
pub fn window_close(window: Window) -> Result<(), String> {
    window.close().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn window_start_dragging(window: Window) -> Result<(), String> {
    window.start_dragging().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn scan_folder(root_path: String, state: State<'_, AppState>) -> Result<ScanResult, String> {
    let mut catalog = state
        .catalog
        .lock()
        .map_err(|_| "目录状态锁定失败。".to_string())?;
    catalog.scan_folder(&root_path)
}

#[tauri::command]
pub fn preview_data_url(asset_id: String, state: State<'_, AppState>) -> Result<Option<String>, String> {
    let catalog = state
        .catalog
        .lock()
        .map_err(|_| "目录状态锁定失败。".to_string())?;
    let asset = catalog
        .assets
        .iter()
        .find(|asset| asset.id == asset_id)
        .ok_or_else(|| "找不到照片。".to_string())?;
    let preview_file = asset
        .files
        .iter()
        .find(|file| matches!(file.role, FileRole::Jpeg));

    let Some(file) = preview_file else {
        return Ok(None);
    };

    let bytes = fs::read(&file.path)
        .map_err(|error| format!("读取预览失败：{} ({error})", file.path))?;
    let mime = match file.ext.as_str() {
        "png" => "image/png",
        "webp" => "image/webp",
        "heic" => "image/heic",
        _ => "image/jpeg",
    };
    Ok(Some(format!(
        "data:{mime};base64,{}",
        general_purpose::STANDARD.encode(bytes)
    )))
}

#[tauri::command]
pub async fn thumbnail_file_path(
    asset_id: String,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let (file_path, quick_hash) = {
        let catalog = state
            .catalog
            .lock()
            .map_err(|_| "目录状态锁定失败。".to_string())?;
        let asset = catalog
            .assets
            .iter()
            .find(|asset| asset.id == asset_id)
            .ok_or_else(|| "找不到照片。".to_string())?;
        let preview_file = asset
            .files
            .iter()
            .find(|file| matches!(file.role, FileRole::Jpeg));

        let Some(file) = preview_file else {
            return Ok(None);
        };

        (file.path.clone(), file.quick_hash.clone())
    };

    tauri::async_runtime::spawn_blocking(move || build_thumbnail_file_path(file_path, quick_hash))
        .await
        .map_err(|error| format!("缩略图任务执行失败：{error}"))?
}

fn build_thumbnail_file_path(file_path: String, quick_hash: String) -> Result<Option<String>, String> {
    let cache_path = thumbnail_cache_path(&quick_hash);
    if cache_path.exists() {
        return Ok(Some(cache_path.to_string_lossy().replace('\\', "/")));
    }

    let image = image::open(&file_path)
        .map_err(|error| format!("生成缩略图失败：{} ({error})", file_path))?;
    let thumbnail = image.thumbnail(420, 320);
    let mut cursor = Cursor::new(Vec::new());
    thumbnail
        .write_to(&mut cursor, ImageFormat::Jpeg)
        .map_err(|error| format!("编码缩略图失败：{} ({error})", file_path))?;
    let bytes = cursor.into_inner();

    if let Some(parent) = cache_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("创建缩略图缓存目录失败：{} ({error})", parent.display()))?;
    }
    fs::write(&cache_path, &bytes)
        .map_err(|error| format!("写入缩略图缓存失败：{} ({error})", cache_path.display()))?;

    Ok(Some(cache_path.to_string_lossy().replace('\\', "/")))
}

fn thumbnail_cache_path(quick_hash: &str) -> PathBuf {
    std::env::temp_dir()
        .join("photo-cull")
        .join("thumbnails")
        .join(format!("{quick_hash}-420.jpg"))
}

#[tauri::command]
pub fn set_rating(
    asset_id: String,
    rating: u8,
    state: State<'_, AppState>,
) -> Result<LogicalAsset, String> {
    if rating > 5 {
        return Err("星级必须在 0 到 5 之间。".to_string());
    }

    let mut catalog = state
        .catalog
        .lock()
        .map_err(|_| "目录状态锁定失败。".to_string())?;
    let asset = catalog
        .get_asset_mut(&asset_id)
        .ok_or_else(|| "找不到照片。".to_string())?;
    asset.rating = rating;
    if rating > 0 {
        asset.rejected = false;
    }
    Ok(asset.clone())
}

#[tauri::command]
pub fn toggle_reject(
    asset_id: String,
    state: State<'_, AppState>,
) -> Result<LogicalAsset, String> {
    let mut catalog = state
        .catalog
        .lock()
        .map_err(|_| "目录状态锁定失败。".to_string())?;
    let asset = catalog
        .get_asset_mut(&asset_id)
        .ok_or_else(|| "找不到照片。".to_string())?;
    asset.rejected = !asset.rejected;
    if asset.rejected {
        asset.rating = 0;
    }
    Ok(asset.clone())
}

#[tauri::command]
pub fn move_assets(
    request: MoveRequest,
    state: State<'_, AppState>,
) -> Result<Vec<LogicalAsset>, String> {
    let mut catalog = state
        .catalog
        .lock()
        .map_err(|_| "目录状态锁定失败。".to_string())?;
    let root_path = catalog
        .root_path
        .clone()
        .ok_or_else(|| "请先打开照片目录。".to_string())?;
    let (updated, action) = actions::move_assets(&root_path, &mut catalog.assets, request)?;
    catalog.actions.push(action);
    Ok(updated)
}

#[tauri::command]
pub fn trash_assets(
    request: TrashRequest,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let mut catalog = state
        .catalog
        .lock()
        .map_err(|_| "目录状态锁定失败。".to_string())?;
    let deleted_ids = actions::trash_assets(&mut catalog.assets, request)?;
    catalog.actions.clear();
    Ok(deleted_ids)
}

#[tauri::command]
pub fn undo_last(state: State<'_, AppState>) -> Result<Vec<LogicalAsset>, String> {
    let mut catalog = state
        .catalog
        .lock()
        .map_err(|_| "目录状态锁定失败。".to_string())?;
    let action = catalog
        .actions
        .pop()
        .ok_or_else(|| "没有可撤销的操作。".to_string())?;
    actions::undo_action(&mut catalog.assets, action)
}
