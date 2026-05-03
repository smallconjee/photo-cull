use super::types::{AssetFile, FileRole, LogicalAsset};
use std::collections::BTreeMap;
use uuid::Uuid;

pub fn pair_files(files: Vec<AssetFile>) -> Vec<LogicalAsset> {
    let mut groups: BTreeMap<String, Vec<AssetFile>> = BTreeMap::new();

    for file in files {
        groups.entry(file.stem.to_lowercase()).or_default().push(file);
    }

    groups
        .into_iter()
        .map(|(stem_key, mut files)| {
            files.sort_by_key(role_weight);
            let hero = files
                .iter()
                .find(|file| matches!(file.role, FileRole::Jpeg))
                .or_else(|| files.iter().find(|file| matches!(file.role, FileRole::Raw)))
                .cloned();

            LogicalAsset {
                id: Uuid::new_v4().to_string(),
                display_name: files
                    .first()
                    .map(|file| file.stem.clone())
                    .unwrap_or_else(|| stem_key.clone()),
                stem_key,
                hero_file_id: hero.as_ref().map(|file| file.id.clone()),
                preview_path: hero
                    .as_ref()
                    .filter(|file| matches!(file.role, FileRole::Jpeg))
                    .map(|file| file.path.clone()),
                rating: 0,
                rejected: false,
                files,
            }
        })
        .collect()
}

fn role_weight(file: &AssetFile) -> u8 {
    match file.role {
        FileRole::Jpeg => 0,
        FileRole::Raw => 1,
        FileRole::Xmp => 2,
        FileRole::Other => 3,
    }
}
