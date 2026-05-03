use super::{
    pairer::pair_files,
    scanner::{normalize_path, scan_files},
    types::{LogicalAsset, ScanResult},
};
use crate::core::actions::ActionRecord;
use std::path::PathBuf;

#[derive(Debug, Default)]
pub struct CatalogState {
    pub root_path: Option<PathBuf>,
    pub assets: Vec<LogicalAsset>,
    pub actions: Vec<ActionRecord>,
}

impl CatalogState {
    pub fn scan_folder(&mut self, root_path: &str) -> Result<ScanResult, String> {
        let root = normalize_path(root_path);
        let (files, warnings) = scan_files(&root)?;
        let assets = pair_files(files);

        self.root_path = Some(root.clone());
        self.assets = assets.clone();
        self.actions.clear();

        Ok(ScanResult {
            root_path: root.to_string_lossy().replace('\\', "/"),
            assets,
            warnings,
        })
    }

    pub fn get_asset_mut(&mut self, asset_id: &str) -> Option<&mut LogicalAsset> {
        self.assets.iter_mut().find(|asset| asset.id == asset_id)
    }

}
