import { invoke } from '@tauri-apps/api/core';

export type FileRole = 'raw' | 'jpeg' | 'xmp' | 'other';

export interface AssetFile {
  id: string;
  path: string;
  fileName: string;
  stem: string;
  ext: string;
  role: FileRole;
  size: number;
  mtime: number;
  quickHash: string;
}

export interface LogicalAsset {
  id: string;
  stemKey: string;
  displayName: string;
  heroFileId: string | null;
  previewPath: string | null;
  rating: number;
  rejected: boolean;
  files: AssetFile[];
}

export interface ScanResult {
  rootPath: string;
  assets: LogicalAsset[];
  warnings: string[];
}

export interface MoveRequest {
  assetIds: string[];
  targetKind: 'selects' | 'rejects' | 'custom';
  targetPath?: string | null;
}

export interface TrashRequest {
  assetIds: string[];
}

const isTauri = '__TAURI_INTERNALS__' in window;

export async function scanFolder(rootPath: string): Promise<ScanResult> {
  if (isTauri) {
    return invoke<ScanResult>('scan_folder', { rootPath });
  }

  return {
    rootPath,
    warnings: ['当前运行在浏览器预览模式，显示的是示例数据。'],
    assets: Array.from({ length: 24 }, (_, index) => {
      const id = `mock-${index + 1}`;
      const rating = index % 7 === 0 ? 4 : 0;
      return {
        id,
        stemKey: `IMG_${String(index + 1).padStart(4, '0')}`,
        displayName: `IMG_${String(index + 1).padStart(4, '0')}`,
        heroFileId: `${id}-jpg`,
        previewPath: null,
        rating,
        rejected: index % 11 === 0,
        files: [
          {
            id: `${id}-raw`,
            path: `${rootPath}/IMG_${String(index + 1).padStart(4, '0')}.CR3`,
            fileName: `IMG_${String(index + 1).padStart(4, '0')}.CR3`,
            stem: `IMG_${String(index + 1).padStart(4, '0')}`,
            ext: 'cr3',
            role: 'raw',
            size: 24000000 + index,
            mtime: Date.now(),
            quickHash: `${index}-raw`
          },
          {
            id: `${id}-jpg`,
            path: `${rootPath}/IMG_${String(index + 1).padStart(4, '0')}.JPG`,
            fileName: `IMG_${String(index + 1).padStart(4, '0')}.JPG`,
            stem: `IMG_${String(index + 1).padStart(4, '0')}`,
            ext: 'jpg',
            role: 'jpeg',
            size: 6000000 + index,
            mtime: Date.now(),
            quickHash: `${index}-jpg`
          }
        ]
      };
    })
  };
}

export async function setRating(assetId: string, rating: number): Promise<LogicalAsset> {
  return invoke<LogicalAsset>('set_rating', { assetId, rating });
}

export async function getPreviewDataUrl(assetId: string): Promise<string | null> {
  if (isTauri) {
    return invoke<string | null>('preview_data_url', { assetId });
  }
  return null;
}

export async function getThumbnailFilePath(assetId: string): Promise<string | null> {
  if (isTauri) {
    return invoke<string | null>('thumbnail_file_path', { assetId });
  }
  return null;
}

export async function toggleReject(assetId: string): Promise<LogicalAsset> {
  return invoke<LogicalAsset>('toggle_reject', { assetId });
}

export async function moveAssets(request: MoveRequest): Promise<LogicalAsset[]> {
  return invoke<LogicalAsset[]>('move_assets', { request });
}

export async function trashAssets(request: TrashRequest): Promise<string[]> {
  return invoke<string[]>('trash_assets', { request });
}

export async function undoLast(): Promise<LogicalAsset[]> {
  return invoke<LogicalAsset[]>('undo_last');
}

export async function minimizeWindow(): Promise<void> {
  return invoke('window_minimize');
}

export async function toggleMaximizeWindow(): Promise<void> {
  return invoke('window_toggle_maximize');
}

export async function closeWindow(): Promise<void> {
  return invoke('window_close');
}

export async function startWindowDragging(): Promise<void> {
  return invoke('window_start_dragging');
}
