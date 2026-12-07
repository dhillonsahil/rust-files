import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type {
  AppSettings,
  ArchiveFormat,
  BulkRenamePreview,
  BulkRenameSpec,
  CloudDriveInfo,
  CompressionLevel,
  ConflictResolution,
  DriveInfo,
  FileEntry,
  FileHashes,
  GitRepoState,
  LibraryInfo,
  PinnedFolder,
  PreviewPayload,
  PropertiesPayload,
  SavedSession,
  SearchScope,
  ShellMenuSessionDto,
  WslDistroInfo,
} from './types';

export interface BootstrapPayload {
  settings: AppSettings;
  savedSession: SavedSession | null;
  initialPath: string | null;
  drives: DriveInfo[];
  cloudDrives: CloudDriveInfo[];
  wslDistros: WslDistroInfo[];
  libraries: LibraryInfo[];
  quickAccess: PinnedFolder[];
  recentFiles: string[];
  recentFolders: string[];
  recentSearches: string[];
  recycleBinCount: number;
  recycleBinBytes: number;
  allActions: {
    id: string;
    code: string;
    label: string;
    description: string;
    category: string;
    defaultHotkey: string;
  }[];
  windowsDark: boolean;
  windowsAccent: string;
  dataDir: string;
}

export interface DirListingResult {
  entries: FileEntry[];
  gitState: GitRepoState | null;
  gitItems: Record<string, unknown>;
  isMissing: boolean;
  error: string | null;
}

export const win = {
  minimize: () => getCurrentWindow().minimize(),
  toggleMaximize: () => getCurrentWindow().toggleMaximize(),
  close: () => getCurrentWindow().close(),
  isMaximized: () => getCurrentWindow().isMaximized(),
  startDragging: () => getCurrentWindow().startDragging(),
  setFullscreen: (v: boolean) => getCurrentWindow().setFullscreen(v),
  setAlwaysOnTop: (v: boolean) => getCurrentWindow().setAlwaysOnTop(v),
};

export const api = {
  bootstrap: () => invoke<BootstrapPayload>('get_bootstrap_data'),
  refreshCatalogs: () => invoke<Record<string, unknown>>('refresh_catalogs'),
  readDirectory: (location: string, recordVisit = true) =>
    invoke<DirListingResult>('read_directory', { location, recordVisit }),
  listSubfolders: (path: string) => invoke<[string, string][]>('list_subfolders', { path }),
  watchFolder: (path: string) => invoke<void>('watch_folder', { path }),
  startSearch: (searchId: string, root: string, query: string, scope: SearchScope) =>
    invoke<void>('start_search', { searchId, root, query, scope }),
  cancelSearch: (searchId: string) => invoke<void>('cancel_search', { searchId }),
  loadPreview: (path: string) => invoke<PreviewPayload>('load_preview', { path }),
  inspectProperties: (path: string) => invoke<PropertiesPayload>('inspect_properties', { path }),
  computeHashes: (path: string) => invoke<FileHashes>('compute_hashes_cmd', { path }),
  applyProperties: (path: string, newName: string, readonly: boolean, hidden: boolean) =>
    invoke<string>('apply_properties_cmd', { path, newName, readonly, hidden }),
  writeAds: (path: string, streamName: string, content: string) =>
    invoke<void>('write_ads_cmd', { path, streamName, content }),
  saveSettings: (settings: AppSettings) => invoke<void>('save_settings_cmd', { settings }),
  saveSession: (session: SavedSession) => invoke<void>('save_session_cmd', { session }),
  exportSettings: () => invoke<boolean>('export_settings_cmd'),
  importSettings: () => invoke<AppSettings | null>('import_settings_cmd'),
  resetSettings: () => invoke<AppSettings>('reset_settings_cmd'),
  clearRecents: () => invoke<void>('clear_recents_cmd'),
  setFileTags: (paths: string[], uids: string[]) => invoke<void>('set_file_tags_cmd', { paths, uids }),
  createItem: (parentDir: string, kind: 'folder' | 'file' | 'shortcut', name: string, shortcutTarget = '', shortcutArgs = '') =>
    invoke<string>('create_item_cmd', { parentDir, kind, name, shortcutTarget, shortcutArgs }),
  createFolderWithSelection: (parentDir: string, sources: string[]) =>
    invoke<string>('create_folder_with_selection_cmd', { parentDir, sources }),
  renameItem: (oldPath: string, newName: string) => invoke<string>('rename_item_cmd', { oldPath, newName }),
  previewBulkRename: (items: [string, boolean][], spec: BulkRenameSpec) =>
    invoke<BulkRenamePreview[]>('preview_bulk_rename_cmd', { items, spec }),
  executeBulkRename: (items: [string, boolean][], spec: BulkRenameSpec) =>
    invoke<number>('execute_bulk_rename_cmd', { items, spec }),
  checkConflicts: (sources: string[], destDir: string) =>
    invoke<string[]>('check_conflicts_cmd', { sources, destDir }),
  transferItems: (sources: string[], destDir: string, isMove: boolean, policy: ConflictResolution) =>
    invoke<string>('transfer_items_cmd', { sources, destDir, isMove, policy }),
  cancelTask: (taskId: string) => invoke<boolean>('cancel_task_cmd', { taskId }),
  deleteItems: (paths: string[], permanent: boolean) => invoke<void>('delete_items_cmd', { paths, permanent }),
  restoreRecycleItems: (pairs: [string, string][]) => invoke<number>('restore_recycle_items_cmd', { pairs }),
  emptyRecycleBin: () => invoke<void>('empty_recycle_bin_cmd'),
  flattenFolder: (dir: string) => invoke<number>('flatten_folder_cmd', { dir }),
  rotateImages: (paths: string[], ccw: boolean) => invoke<void>('rotate_images_cmd', { paths, ccw }),
  setWallpaper: (path: string) => invoke<void>('set_wallpaper_cmd', { path }),
  compressArchive: (sources: string[], destPath: string, format: ArchiveFormat, level: CompressionLevel, password: string) =>
    invoke<string>('compress_archive_cmd', { sources, destPath, format, level, password }),
  extractArchive: (archivePath: string, destDir: string, smart: boolean, password: string) =>
    invoke<string>('extract_archive_cmd', { archivePath, destDir, smart, password }),
  undo: () => invoke<boolean>('undo_cmd'),
  redo: () => invoke<boolean>('redo_cmd'),
  getHistoryFlags: () => invoke<[boolean, boolean]>('get_history_flags'),
  clipboardCopy: (paths: string[], isCut: boolean) => invoke<void>('clipboard_copy_cmd', { paths, isCut }),
  clipboardPasteRead: () => invoke<[string[], boolean] | null>('clipboard_paste_read_cmd'),
  pasteAsShortcut: (destDir: string) => invoke<number>('paste_as_shortcut_cmd', { destDir }),
  copyText: (text: string) => invoke<void>('copy_text_cmd', { text }),
  openItem: (path: string) => invoke<string | null>('open_item_cmd', { path }),
  openWith: (path: string) => invoke<void>('open_with_cmd', { path }),
  runAsAdmin: (path: string) => invoke<void>('run_as_admin_cmd', { path }),
  runPs1: (path: string) => invoke<void>('run_ps1_cmd', { path }),
  editNotepad: (path: string) => invoke<void>('edit_notepad_cmd', { path }),
  openTerminal: (dir: string, asAdmin = false) => invoke<void>('open_terminal_cmd', { dir, asAdmin }),
  openIde: (dir: string) => invoke<void>('open_ide_cmd', { dir }),
  openInExplorer: (path: string) => invoke<void>('open_in_explorer_cmd', { path }),
  openClassicProperties: (path: string) => invoke<void>('open_classic_properties_cmd', { path }),
  showNativeShellMenu: (path: string) => invoke<void>('show_native_shell_menu_cmd', { path }),
  queryShellContextMenu: (paths: string[], isBackground: boolean) =>
    invoke<ShellMenuSessionDto>('query_shell_context_menu_cmd', { paths, isBackground }),
  invokeShellMenuItem: (sessionId: number, cmdId: number) =>
    invoke<void>('invoke_shell_menu_item_cmd', { sessionId, cmdId }),
  closeShellMenuSession: (sessionId: number) =>
    invoke<void>('close_shell_menu_session_cmd', { sessionId }),
  ejectDrive: (path: string) => invoke<void>('eject_drive_cmd', { path }),
  openStorageSense: () => invoke<void>('open_storage_sense_cmd'),
  spawnNewWindow: (path: string | null) => invoke<void>('spawn_new_window_cmd', { path }),
  gitAction: (repoRoot: string, args: string[]) => invoke<string>('git_action_cmd', { repoRoot, args }),
  gitClone: (repoUrl: string, destParent: string, folderName: string) =>
    invoke<string>('git_clone_cmd', { repoUrl, destParent, folderName }),
  pickFolderDialog: () => invoke<string | null>('pick_folder_dialog_cmd'),
  pickFileDialog: (filterName: string, exts: string[]) => invoke<string | null>('pick_file_dialog_cmd', { filterName, exts }),
  expandEnvVars: (input: string) => invoke<string>('expand_env_vars_cmd', { input }),
  applyDwmTheme: (themeMode: string, backdrop: string) =>
    invoke<[boolean, string]>('apply_dwm_theme_cmd', { themeMode, backdrop }),
};
