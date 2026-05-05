use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FileRole {
    Raw,
    Jpeg,
    Xmp,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetFile {
    pub id: String,
    pub path: String,
    pub file_name: String,
    pub stem: String,
    pub ext: String,
    pub role: FileRole,
    pub size: u64,
    pub mtime: u64,
    pub quick_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogicalAsset {
    pub id: String,
    pub stem_key: String,
    pub display_name: String,
    pub hero_file_id: Option<String>,
    pub preview_path: Option<String>,
    pub rating: u8,
    pub rejected: bool,
    pub files: Vec<AssetFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub root_path: String,
    pub assets: Vec<LogicalAsset>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveRequest {
    pub asset_ids: Vec<String>,
    pub target_kind: MoveTargetKind,
    pub target_path: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashRequest {
    pub asset_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MoveTargetKind {
    Selects,
    Rejects,
    Custom,
}
