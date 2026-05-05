use super::{
    scanner::path_to_string,
    types::{LogicalAsset, MoveRequest, MoveTargetKind, TrashRequest},
};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;

#[cfg(windows)]
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::HWND,
        UI::Shell::{
            SHFileOperationW, FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI,
            FOF_SILENT, SHFILEOPSTRUCTW,
        },
    },
};

#[derive(Debug, Clone)]
pub struct MovedFile {
    pub asset_id: String,
    pub file_id: String,
    pub from: PathBuf,
    pub to: PathBuf,
}

#[derive(Debug, Clone)]
pub enum ActionRecord {
    Move { files: Vec<MovedFile> },
}

pub fn move_assets(
    root_path: &Path,
    assets: &mut [LogicalAsset],
    request: MoveRequest,
) -> Result<(Vec<LogicalAsset>, ActionRecord), String> {
    let target_dir = resolve_target_dir(root_path, &request)?;
    fs::create_dir_all(&target_dir)
        .map_err(|error| format!("创建目标目录失败：{} ({error})", target_dir.display()))?;

    let requested: HashMap<String, usize> = request
        .asset_ids
        .iter()
        .filter_map(|id| assets.iter().position(|asset| asset.id == *id).map(|index| (id.clone(), index)))
        .collect();

    if requested.is_empty() {
        return Err("没有可移动的照片。".to_string());
    }

    let mut moved_files = Vec::new();
    let mut updated_assets = Vec::new();

    for index in requested.values().copied() {
        let asset = assets
            .get_mut(index)
            .ok_or_else(|| "照片状态已变化，请重新扫描。".to_string())?;

        let files = asset.files.clone();
        for file in files {
            let from = PathBuf::from(&file.path);
            if !from.exists() {
                continue;
            }

            let to = unique_target_path(&target_dir, &from)?;
            fs::rename(&from, &to).map_err(|error| {
                format!("移动文件失败：{} -> {} ({error})", from.display(), to.display())
            })?;

            update_file_path(asset, &file.id, &to)?;
            moved_files.push(MovedFile {
                asset_id: asset.id.clone(),
                file_id: file.id,
                from,
                to,
            });
        }

        updated_assets.push(asset.clone());
    }

    Ok((updated_assets, ActionRecord::Move { files: moved_files }))
}

pub fn undo_action(
    assets: &mut [LogicalAsset],
    action: ActionRecord,
) -> Result<Vec<LogicalAsset>, String> {
    match action {
        ActionRecord::Move { files } => undo_move(assets, files),
    }
}

pub fn trash_assets(assets: &mut Vec<LogicalAsset>, request: TrashRequest) -> Result<Vec<String>, String> {
    let requested: HashSet<String> = request.asset_ids.into_iter().collect();
    if requested.is_empty() {
        return Err("请选择要删除到回收站的照片。".to_string());
    }

    let mut deleted_asset_ids = Vec::new();
    let mut file_paths = Vec::new();

    for asset in assets.iter().filter(|asset| requested.contains(&asset.id)) {
        deleted_asset_ids.push(asset.id.clone());
        for file in &asset.files {
            let path = PathBuf::from(&file.path);
            if path.exists() {
                file_paths.push(path);
            }
        }
    }

    if deleted_asset_ids.is_empty() {
        return Err("找不到要删除的照片。".to_string());
    }
    if file_paths.is_empty() {
        return Err("没有找到可删除的物理文件，请重新扫描目录。".to_string());
    }

    for path in &file_paths {
        trash_file(path)?;
    }

    assets.retain(|asset| !requested.contains(&asset.id));
    Ok(deleted_asset_ids)
}

fn undo_move(assets: &mut [LogicalAsset], files: Vec<MovedFile>) -> Result<Vec<LogicalAsset>, String> {
    let mut touched = Vec::new();

    for moved in files.into_iter().rev() {
        if !moved.to.exists() {
            continue;
        }

        if let Some(parent) = moved.from.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                format!("恢复目录失败：{} ({error})", parent.display())
            })?;
        }

        let restore_to = if moved.from.exists() {
            unique_sibling_path(&moved.from)?
        } else {
            moved.from.clone()
        };

        fs::rename(&moved.to, &restore_to).map_err(|error| {
            format!(
                "撤销移动失败：{} -> {} ({error})",
                moved.to.display(),
                restore_to.display()
            )
        })?;

        if let Some(asset) = assets.iter_mut().find(|asset| asset.id == moved.asset_id) {
            update_file_path(asset, &moved.file_id, &restore_to)?;
            touched.push(asset.clone());
        }
    }

    Ok(touched)
}

#[cfg(windows)]
fn trash_file(path: &Path) -> Result<(), String> {
    let from = double_null_terminated_path(path);
    let mut operation = SHFILEOPSTRUCTW {
        hwnd: HWND::default(),
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        pTo: PCWSTR::null(),
        fFlags: (FOF_ALLOWUNDO.0 | FOF_NOCONFIRMATION.0 | FOF_NOERRORUI.0 | FOF_SILENT.0) as u16,
        ..Default::default()
    };

    let result = unsafe { SHFileOperationW(&mut operation) };
    if result != 0 {
        return Err(format!("删除到回收站失败：{} (Windows 错误码 {result})", path.display()));
    }
    if operation.fAnyOperationsAborted.as_bool() {
        return Err(format!("删除到回收站已取消：{}", path.display()));
    }
    Ok(())
}

#[cfg(windows)]
fn double_null_terminated_path(path: &Path) -> Vec<u16> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    wide.push(0);
    wide
}

#[cfg(not(windows))]
fn trash_file(_path: &Path) -> Result<(), String> {
    Err("当前版本只在 Windows 上支持删除到回收站。".to_string())
}

fn update_file_path(asset: &mut LogicalAsset, file_id: &str, new_path: &Path) -> Result<(), String> {
    let file = asset
        .files
        .iter_mut()
        .find(|file| file.id == file_id)
        .ok_or_else(|| "找不到需要更新路径的文件。".to_string())?;

    file.path = path_to_string(new_path);
    file.file_name = new_path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or(&file.file_name)
        .to_string();

    if asset.hero_file_id.as_deref() == Some(file_id) {
        asset.preview_path = Some(file.path.clone()).filter(|_| matches!(file.role, super::types::FileRole::Jpeg));
    }

    Ok(())
}

fn unique_target_path(target_dir: &Path, source: &Path) -> Result<PathBuf, String> {
    let file_name = source
        .file_name()
        .ok_or_else(|| format!("文件名无效：{}", source.display()))?;
    let candidate = target_dir.join(file_name);
    if !candidate.exists() {
        return Ok(candidate);
    }
    unique_sibling_path(&candidate)
}

fn resolve_target_dir(root_path: &Path, request: &MoveRequest) -> Result<PathBuf, String> {
    match request.target_kind {
        MoveTargetKind::Selects => Ok(root_path.join("selects")),
        MoveTargetKind::Rejects => Ok(root_path.join("rejects")),
        MoveTargetKind::Custom => request
            .target_path
            .as_ref()
            .map(PathBuf::from)
            .ok_or_else(|| "请先选择目标文件夹。".to_string()),
    }
}

fn unique_sibling_path(path: &Path) -> Result<PathBuf, String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("路径没有父目录：{}", path.display()))?;
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .ok_or_else(|| format!("文件名无效：{}", path.display()))?;
    let ext = path.extension().and_then(|value| value.to_str()).unwrap_or("");

    for index in 1..10_000 {
        let file_name = if ext.is_empty() {
            format!("{stem}_{index}")
        } else {
            format!("{stem}_{index}.{ext}")
        };
        let candidate = parent.join(file_name);
        if !candidate.exists() {
            return Ok(candidate);
        }
    }

    Err(format!("无法生成不冲突的文件名：{}", path.display()))
}
