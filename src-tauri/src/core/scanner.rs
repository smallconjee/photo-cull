use super::types::{AssetFile, FileRole};
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use uuid::Uuid;
use walkdir::WalkDir;

const RAW_EXTENSIONS: &[&str] = &[
    "3fr", "arw", "cr2", "cr3", "crw", "dcr", "dng", "erf", "fff", "iiq", "kdc", "mos",
    "mrw", "nef", "nrw", "orf", "pef", "raf", "raw", "rwl", "rw2", "sr2", "srf", "x3f",
];

pub fn scan_files(root: &Path) -> Result<(Vec<AssetFile>, Vec<String>), String> {
    if !root.exists() {
        return Err(format!("目录不存在：{}", root.display()));
    }
    if !root.is_dir() {
        return Err(format!("路径不是目录：{}", root.display()));
    }

    let mut files = Vec::new();
    let mut warnings = Vec::new();

    for entry in WalkDir::new(root)
        .follow_links(false)
        .max_depth(2)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        match inspect_file(path) {
            Ok(Some(file)) => files.push(file),
            Ok(None) => {}
            Err(message) => warnings.push(message),
        }
    }

    files.sort_by(|a, b| a.path.to_lowercase().cmp(&b.path.to_lowercase()));
    Ok((files, warnings))
}

fn inspect_file(path: &Path) -> Result<Option<AssetFile>, String> {
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_lowercase();

    let role = classify_extension(&ext);
    if matches!(role, FileRole::Other) {
        return Ok(None);
    }

    let metadata = fs::metadata(path)
        .map_err(|error| format!("读取文件信息失败：{} ({error})", path.display()))?;
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_string();
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_string();
    let mtime = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs())
        .unwrap_or_default();

    Ok(Some(AssetFile {
        id: Uuid::new_v4().to_string(),
        path: path_to_string(path),
        file_name,
        stem,
        ext,
        role,
        size: metadata.len(),
        mtime,
        quick_hash: quick_hash(path, metadata.len(), mtime),
    }))
}

fn classify_extension(ext: &str) -> FileRole {
    match ext {
        "jpg" | "jpeg" | "png" | "heic" | "webp" => FileRole::Jpeg,
        "xmp" => FileRole::Xmp,
        value if RAW_EXTENSIONS.contains(&value) => FileRole::Raw,
        _ => FileRole::Other,
    }
}

fn quick_hash(path: &Path, size: u64, mtime: u64) -> String {
    let mut hasher = DefaultHasher::new();
    path.to_string_lossy().hash(&mut hasher);
    size.hash(&mut hasher);
    mtime.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

pub fn path_to_string(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

pub fn normalize_path(path: &str) -> PathBuf {
    PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_raw_extensions_case_insensitively() {
        assert_eq!(classify_extension("cr3"), FileRole::Raw);
        assert_eq!(classify_extension("jpg"), FileRole::Jpeg);
        assert_eq!(classify_extension("xmp"), FileRole::Xmp);
    }
}
