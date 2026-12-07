export type ItemKind = 'File' | 'Folder' | 'Shortcut' | 'Archive' | 'Drive' | 'Virtual';
export type LayoutMode = 'Details' | 'List' | 'Cards' | 'Grid' | 'Columns' | 'Gallery' | 'Adaptive';
export type ViewSizePreset = 'Compact' | 'Medium' | 'Large' | 'ExtraLarge';
export type SortOption =
  | 'Name'
  | 'DateModified'
  | 'DateCreated'
  | 'Size'
  | 'FileType'
  | 'SyncStatus'
  | 'FileTag'
  | 'OriginalFolder'
  | 'DateDeleted'
  | 'Path';
export type SortDirection = 'Ascending' | 'Descending';
export type FolderSortPlacement = 'FoldersFirst' | 'FilesFirst' | 'Together';
export type GroupOption =
  | 'None'
  | 'Name'
  | 'DateModified'
  | 'DateCreated'
  | 'Size'
  | 'FileType'
  | 'SyncStatus'
  | 'FileTag';
export type SearchScope = 'CurrentAndSubfolders' | 'CurrentFolderOnly' | 'EntireDrive' | 'Home';
export type ThemeMode = 'System' | 'Light' | 'Dark';
export type BackdropMaterial = 'Mica' | 'MicaAlt' | 'Acrylic' | 'Solid';
export type UiDensity = 'Comfortable' | 'Compact';
export type SidebarDisplayMode = 'Expanded' | 'Compact' | 'Hidden';
export type InfoPanePosition = 'Right' | 'Bottom';
export type InfoPaneTab = 'Details' | 'Preview';
export type DeleteConfirmationPolicy = 'Always' | 'PermanentOnly' | 'Never';
export type ConflictResolution = 'Ask' | 'Replace' | 'KeepBoth' | 'Skip';
export type SizeUnitFormat = 'Binary' | 'Decimal';
export type DateTimeFormat = 'Application' | 'System' | 'Universal';
export type PaneSplitOrientation = 'Vertical' | 'Horizontal';
export type ArchiveFormat = 'Zip' | 'SevenZip' | 'Tar' | 'TarGz';
export type CompressionLevel = 'Store' | 'Fast' | 'Normal' | 'Ultra';
export type RenameCaseMode = 'Keep' | 'Lowercase' | 'Uppercase' | 'TitleCase';

export interface FileAttributesFlags {
  hidden: boolean;
  system: boolean;
  readonly: boolean;
  archive: boolean;
  compressed: boolean;
  encrypted: boolean;
  reparse_point: boolean;
  offline: boolean;
}

export interface GitItemInfo {
  status: string;
  last_commit_date: string | null;
  last_commit_message: string;
  last_commit_author: string;
  last_commit_sha: string;
}

export interface FileEntry {
  name: string;
  path: string;
  kind: ItemKind;
  type_name: string;
  extension: string;
  size_bytes: number | null;
  folder_item_count: number | null;
  modified: string | null;
  created: string | null;
  deleted_at: string | null;
  original_folder: string | null;
  attributes: FileAttributesFlags;
  tags: string[];
  git: GitItemInfo;
  sync_status: string;
  shortcut_target: string | null;
  is_archive: boolean;
  icon_key: string;
}

export interface DriveInfo {
  path: string;
  name: string;
  label: string;
  filesystem: string;
  kind: string;
  total_bytes: number;
  free_bytes: number;
}

export interface CloudDriveInfo {
  provider: string;
  account_name: string;
  path: string;
}

export interface WslDistroInfo {
  name: string;
  path: string;
  is_default: boolean;
}

export interface LibraryInfo {
  name: string;
  path: string;
  folders: string[];
}

export interface PinnedFolder {
  name: string;
  path: string;
  icon_hint: string | null;
}

export interface FileTagDef {
  uid: string;
  name: string;
  color_hex: string;
}

export interface GitBranchInfo {
  name: string;
  is_current: boolean;
  is_remote: boolean;
  ahead: number;
  behind: number;
}

export interface GitRepoState {
  root: string;
  branch: string;
  head_sha: string;
  ahead: number;
  behind: number;
  modified_count: number;
  untracked_count: number;
  staged_count: number;
  branches: GitBranchInfo[];
}

export interface FolderLayoutPref {
  layout: LayoutMode;
  view_size: ViewSizePreset;
  sort_option: SortOption;
  sort_direction: SortDirection;
  folder_sort_placement: FolderSortPlacement;
  group_option: GroupOption;
  group_direction: SortDirection;
}

export interface FolderAlias {
  alias: string;
  path: string;
}

export interface AppSettings {
  schema_version: number;
  general: {
    continue_last_session: boolean;
    open_specific_page_on_startup: boolean;
    startup_path: string;
    always_switch_to_new_tab: boolean;
    show_quick_access_widget: boolean;
    show_drives_widget: boolean;
    show_file_tags_widget: boolean;
    show_recent_files_widget: boolean;
    quick_access_expanded: boolean;
    drives_expanded: boolean;
    file_tags_expanded: boolean;
    recent_files_expanded: boolean;
    show_pinned_section: boolean;
    show_library_section: boolean;
    show_drives_section: boolean;
    show_cloud_section: boolean;
    show_network_section: boolean;
    show_wsl_section: boolean;
    show_file_tags_section: boolean;
    date_time_format: DateTimeFormat;
    pinned_folders: PinnedFolder[];
    unpinned_default_paths?: string[];
    path_history: string[];
    last_session_tabs: string[];
    last_session_selected_tab: number;
  };
  folders: {
    show_hidden_items: boolean;
    show_protected_system_files: boolean;
    show_dot_files: boolean;
    show_file_extensions: boolean;
    show_thumbnails: boolean;
    calculate_folder_sizes: boolean;
    open_files_single_click: boolean;
    open_folders_single_click: boolean;
    open_folders_in_new_tab: boolean;
    double_click_to_go_up: boolean;
    scroll_to_previous_on_up: boolean;
    show_checkboxes_when_selecting: boolean;
    select_files_on_hover: boolean;
    delete_confirmation_policy: DeleteConfirmationPolicy;
    show_file_extension_warning: boolean;
    size_unit_format: SizeUnitFormat;
    folder_aliases: FolderAlias[];
  };
  appearance: {
    theme_mode: ThemeMode;
    backdrop_material: BackdropMaterial;
    sidebar_width: number;
    is_sidebar_open: boolean;
    sidebar_mode: SidebarDisplayMode;
    show_toolbar: boolean;
    show_toolbar_labels: boolean;
    show_status_bar: boolean;
    show_tab_actions: boolean;
    show_shelf_pane_button: boolean;
    show_filter_header: boolean;
    use_windows_accent: boolean;
    accent_color_hex: string;
    custom_bg_color_hex: string;
    custom_sidebar_bg_hex: string;
    custom_file_area_bg_hex: string;
    background_image_path: string;
    background_image_opacity: number;
    font_size: number;
    corner_radius: number;
    ui_density: UiDensity;
    ui_scale: number;
    visible_toolbar_commands: string[];
  };
  layout: {
    sync_preferences_across_directories: boolean;
    default_pref: FolderLayoutPref;
    per_folder_prefs: Record<string, FolderLayoutPref>;
    show_date_modified_col: boolean;
    show_date_created_col: boolean;
    show_type_col: boolean;
    show_size_col: boolean;
    show_file_tag_col: boolean;
    show_git_status_col: boolean;
    show_git_commit_date_col: boolean;
    show_git_commit_msg_col: boolean;
    show_git_commit_author_col: boolean;
    show_git_commit_sha_col: boolean;
    show_sync_status_col: boolean;
    show_path_col: boolean;
    show_original_folder_col: boolean;
    show_date_deleted_col: boolean;
  };
  info_pane: {
    is_enabled: boolean;
    position: InfoPanePosition;
    width_px: number;
    height_px: number;
    selected_tab: InfoPaneTab;
  };
  dev_tools: {
    enable_git_integration: boolean;
    ide_path: string;
    terminal_app: string;
  };
  file_tags: FileTagDef[];
  tagged_files_index: Record<string, string[]>;
  custom_keybindings: Record<string, string>;
}

export type SavedLocation =
  | { kind: 'Home' }
  | { kind: 'RecycleBin' }
  | { kind: 'Settings' }
  | { kind: 'Folder'; data: string }
  | { kind: 'Tag'; data: { uid: string; name: string } }
  | { kind: 'Search'; data: { root: string; query: string; scope: SearchScope } };

export interface SavedColWidths {
  name: number;
  tags: number;
  git: number;
  date_modified: number;
  file_type: number;
  size: number;
}

export interface SavedPaneState {
  location: SavedLocation;
  history: SavedLocation[];
  history_index: number;
  pref: FolderLayoutPref;
  col_widths: SavedColWidths;
  filter_text: string;
  search_input: string;
  search_scope: SearchScope;
  selected_paths: string[];
}

export interface SavedTabState {
  pinned: boolean;
  dual_pane: boolean;
  split_orientation: PaneSplitOrientation;
  split_ratio: number;
  active_pane: number;
  panes: [SavedPaneState, SavedPaneState];
}

export interface SavedSession {
  schema_version: number;
  active_tab_index: number;
  tabs: SavedTabState[];
  closed_tabs: SavedTabState[];
  shelf_items: string[];
  show_shelf_pane: boolean;
  last_previewed_path: string | null;
  info_pane_enabled: boolean;
  info_pane_tab: InfoPaneTab;
  info_pane_pos: InfoPanePosition;
  info_pane_width: number;
  info_pane_height: number;
}

export interface ActionDto {
  id: string;
  code: string;
  label: string;
  description: string;
  category: string;
  defaultHotkey: string;
}

export type PaneLocation =
  | { type: 'Home' }
  | { type: 'RecycleBin' }
  | { type: 'Settings' }
  | { type: 'Folder'; path: string }
  | { type: 'Tag'; uid: string; name: string }
  | { type: 'Search'; root: string; query: string; scope: SearchScope };

export interface MillerColumn {
  folder: string;
  entries: FileEntry[];
  selectedChild: string | null;
  isLoading: boolean;
}

export interface PaneState {
  id: string;
  location: PaneLocation;
  rawEntries: FileEntry[];
  entries: FileEntry[];
  selected: string[];
  anchorPath: string | null;
  history: PaneLocation[];
  historyIdx: number;
  isLoading: boolean;
  isMissingFolder: boolean;
  error: string | null;
  gitState: GitRepoState | null;
  filterText: string;
  searchInput: string;
  searchScope: SearchScope;
  pref: FolderLayoutPref;
  colWidths: SavedColWidths;
  millerColumns: MillerColumn[];
  activeColumnPath: string | null;
  activeSearchId: string | null;
  inlineRename: { path: string; name: string } | null;
}

export interface TabItem {
  id: string;
  pinned: boolean;
  dualPane: boolean;
  splitOrientation: PaneSplitOrientation;
  splitRatio: number;
  activePane: 0 | 1;
  panes: [PaneState, PaneState];
}

export interface TaskCard {
  taskId: string;
  kind: string;
  title: string;
  subtitle: string;
  progress: number;
  speedBps: number;
  status: 'InProgress' | 'Success' | 'Failed' | 'Cancelled';
  error?: string | null;
}

export interface FileHashes {
  md5: string;
  sha1: string;
  sha256: string;
  sha512: string;
  crc32: string;
}

export interface AceInfo {
  principal: string;
  kind: string;
  rights: string;
  inherited: boolean;
}

export interface SignatureInfo {
  is_signed: boolean;
  is_valid: boolean;
  signer: string;
  issuer: string;
  status_message: string;
}

export interface ArchiveEntryInfo {
  inner_path: string;
  name: string;
  size: number;
  compressed_size: number;
  is_dir: boolean;
}

export interface BulkRenameSpec {
  pattern: string;
  find: string;
  replace: string;
  use_regex: boolean;
  case_sensitive: boolean;
  prefix: string;
  suffix: string;
  start_index: number;
  step: number;
  case_mode: RenameCaseMode;
  include_extension: boolean;
}

export interface BulkRenamePreview {
  original_path: string;
  original_name: string;
  new_name: string;
  new_path: string;
  has_conflict: boolean;
  is_valid: boolean;
}

export type PreviewPayload =
  | { kind: 'none' }
  | { kind: 'folder'; files: number; dirs: number; total_bytes: number; top_items: string[] }
  | { kind: 'image'; width: number; height: number; data_url: string }
  | { kind: 'video'; url: string; ext: string; size: number }
  | { kind: 'audio'; url: string; ext: string; size: number }
  | { kind: 'pdf'; url: string; size: number }
  | { kind: 'text'; content: string; line_count: number; ext: string; truncated: boolean }
  | { kind: 'archive'; entries: ArchiveEntryInfo[]; total_count: number }
  | { kind: 'shortcut'; target: string | null }
  | { kind: 'binary'; size: number; hex_preview: string; ascii_preview: string; ext: string };

export interface PropertiesPayload {
  entry: FileEntry;
  folderStats: [number, number, number] | null;
  acls: AceInfo[];
  signature: SignatureInfo | null;
  shortcutTarget: string;
  streams: [string, number][];
}

export function tauriProtocolUrl(scheme: string, query: string): string {
  const isWin = typeof navigator !== 'undefined' && /Windows/i.test(navigator.userAgent);
  return isWin ? `http://${scheme}.localhost/?${query}` : `${scheme}://localhost/?${query}`;
}

export function shellThumbUrl(path: string, size: number, isDir: boolean): string {
  return tauriProtocolUrl('shellthumb', `path=${encodeURIComponent(path)}&size=${size}&dir=${isDir ? 1 : 0}`);
}

export function fileMediaUrl(path: string): string {
  return tauriProtocolUrl('filemedia', `path=${encodeURIComponent(path)}`);
}

export function isDirEntry(e: FileEntry): boolean {
  return e.kind === 'Folder' || e.kind === 'Drive';
}

export function displayEntryName(e: FileEntry, showExt: boolean): string {
  if (showExt || isDirEntry(e) || !e.extension) return e.name;
  const suffix = '.' + e.extension;
  if (e.name.length > suffix.length && e.name.toLowerCase().endsWith(suffix.toLowerCase())) {
    return e.name.slice(0, e.name.length - suffix.length);
  }
  return e.name;
}

export function locationTitle(loc: PaneLocation): string {
  switch (loc.type) {
    case 'Home': return 'Home';
    case 'RecycleBin': return 'Recycle Bin';
    case 'Settings': return 'Settings';
    case 'Tag': return loc.name;
    case 'Search': return `Search: ${loc.query}`;
    case 'Folder': {
      const clean = loc.path.replace(/[\\/]+$/, '');
      if (/^[A-Za-z]:$/.test(clean)) return `Local Disk (${clean})`;
      const parts = clean.split(/[\\/]/);
      return parts[parts.length - 1] || loc.path;
    }
  }
}

export function locationAddress(loc: PaneLocation): string {
  switch (loc.type) {
    case 'Home': return 'Home';
    case 'RecycleBin': return 'RecycleBin';
    case 'Settings': return 'files://settings';
    case 'Tag': return `tag://${loc.uid}`;
    case 'Search': return `search://${loc.root}?q=${loc.query}`;
    case 'Folder': return loc.path;
  }
}

export function locationKey(loc: PaneLocation): string {
  switch (loc.type) {
    case 'Home': return 'Home';
    case 'RecycleBin': return 'RecycleBin';
    case 'Settings': return 'Settings';
    case 'Tag': return `tag:${loc.uid}`;
    case 'Search': return `search:${loc.root}`;
    case 'Folder': return loc.path.toLowerCase();
  }
}

export function toSavedLocation(loc: PaneLocation): SavedLocation {
  switch (loc.type) {
    case 'Home': return { kind: 'Home' };
    case 'RecycleBin': return { kind: 'RecycleBin' };
    case 'Settings': return { kind: 'Settings' };
    case 'Folder': return { kind: 'Folder', data: loc.path };
    case 'Tag': return { kind: 'Tag', data: { uid: loc.uid, name: loc.name } };
    case 'Search': return { kind: 'Search', data: { root: loc.root, query: loc.query, scope: loc.scope } };
  }
}

export function fromSavedLocation(s: SavedLocation | Record<string, unknown> | string): PaneLocation {
  if (typeof s === 'string') {
    if (s === 'Home') return { type: 'Home' };
    if (s === 'RecycleBin') return { type: 'RecycleBin' };
    if (s === 'Settings') return { type: 'Settings' };
    return { type: 'Home' };
  }
  if (s && typeof s === 'object') {
    if ('kind' in s) {
      const k = s.kind as string;
      const d = (s as { data?: unknown }).data;
      if (k === 'Home') return { type: 'Home' };
      if (k === 'RecycleBin') return { type: 'RecycleBin' };
      if (k === 'Settings') return { type: 'Settings' };
      if (k === 'Folder' && typeof d === 'string') return { type: 'Folder', path: d };
      if (k === 'Tag' && d && typeof d === 'object') {
        const td = d as { uid: string; name: string };
        return { type: 'Tag', uid: td.uid, name: td.name };
      }
      if (k === 'Search' && d && typeof d === 'object') {
        const sd = d as { root: string; query: string; scope: SearchScope };
        return { type: 'Search', root: sd.root, query: sd.query, scope: sd.scope };
      }
    }
    if ('Home' in s) return { type: 'Home' };
    if ('RecycleBin' in s) return { type: 'RecycleBin' };
    if ('Settings' in s) return { type: 'Settings' };
    if ('Folder' in s && typeof s.Folder === 'string') return { type: 'Folder', path: s.Folder };
  }
  return { type: 'Home' };
}

export function formatSize(bytes: number | null | undefined, unit: SizeUnitFormat = 'Binary'): string {
  if (bytes === null || bytes === undefined) return '';
  if (bytes === 0) return '0 B';
  const base = unit === 'Binary' ? 1024 : 1000;
  const labels = unit === 'Binary' ? ['B', 'KiB', 'MiB', 'GiB', 'TiB'] : ['B', 'kB', 'MB', 'GB', 'TB'];
  let idx = 0;
  let val = bytes;
  while (val >= base && idx < labels.length - 1) {
    val /= base;
    idx++;
  }
  return idx === 0 ? `${val} B` : `${val.toFixed(val >= 100 ? 0 : val >= 10 ? 1 : 2)} ${labels[idx]}`;
}

export function formatDateTime(iso: string | null | undefined, mode: DateTimeFormat = 'Application'): string {
  if (!iso) return '';
  const d = new Date(iso);
  if (isNaN(d.getTime())) return iso;
  if (mode === 'Universal') return d.toISOString().replace('T', ' ').slice(0, 19);
  if (mode === 'System') return d.toLocaleString();
  const diffSec = Math.floor((Date.now() - d.getTime()) / 1000);
  if (diffSec >= 0 && diffSec < 60) return 'Just now';
  if (diffSec >= 0 && diffSec < 3600) return `${Math.floor(diffSec / 60)} min ago`;
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' }) +
    ' ' + d.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });
}

const naturalCollator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' });
export function sortEntries(entries: FileEntry[], pref: FolderLayoutPref): FileEntry[] {
  const dirMul = pref.sort_direction === 'Ascending' ? 1 : -1;
  return [...entries].sort((a, b) => {
    const aDir = isDirEntry(a);
    const bDir = isDirEntry(b);
    if (pref.folder_sort_placement === 'FoldersFirst' && aDir !== bDir) return aDir ? -1 : 1;
    if (pref.folder_sort_placement === 'FilesFirst' && aDir !== bDir) return aDir ? 1 : -1;

    let cmp = 0;
    switch (pref.sort_option) {
      case 'DateModified': cmp = (a.modified ?? '').localeCompare(b.modified ?? ''); break;
      case 'DateCreated': cmp = (a.created ?? '').localeCompare(b.created ?? ''); break;
      case 'DateDeleted': cmp = (a.deleted_at ?? '').localeCompare(b.deleted_at ?? ''); break;
      case 'Size': cmp = (a.size_bytes ?? -1) - (b.size_bytes ?? -1); break;
      case 'FileType': cmp = naturalCollator.compare(a.type_name, b.type_name); break;
      case 'OriginalFolder': cmp = naturalCollator.compare(a.original_folder ?? '', b.original_folder ?? ''); break;
      case 'Path': cmp = naturalCollator.compare(a.path, b.path); break;
      case 'FileTag': cmp = naturalCollator.compare(a.tags.join(','), b.tags.join(',')); break;
      default: cmp = naturalCollator.compare(a.name, b.name); break;
    }
    if (cmp === 0) cmp = naturalCollator.compare(a.name, b.name);
    return cmp * dirMul;
  });
}

export function groupEntries(entries: FileEntry[], opt: GroupOption, tagLookup: (uid: string) => string): { title: string; items: FileEntry[] }[] {
  if (opt === 'None') return [{ title: '', items: entries }];
  const map = new Map<string, FileEntry[]>();
  const now = new Date();
  const todayStr = now.toDateString();
  for (const e of entries) {
    let key = 'Other';
    if (opt === 'Name') {
      const ch = e.name[0]?.toUpperCase() ?? '#';
      key = /[A-Z]/.test(ch) ? ch : '#';
    } else if (opt === 'FileType') {
      key = isDirEntry(e) ? 'File folders' : (e.type_name || 'File');
    } else if (opt === 'FileTag') {
      key = e.tags.length > 0 ? e.tags.map(tagLookup).join(', ') : 'Untagged';
    } else if (opt === 'Size') {
      const sz = e.size_bytes ?? -1;
      if (sz < 0) key = 'Folders';
      else if (sz < 1024 * 16) key = 'Tiny (< 16 KB)';
      else if (sz < 1024 * 1024) key = 'Small (< 1 MB)';
      else if (sz < 100 * 1024 * 1024) key = 'Medium (< 100 MB)';
      else key = 'Large (> 100 MB)';
    } else if (opt === 'DateModified' || opt === 'DateCreated') {
      const raw = opt === 'DateModified' ? e.modified : e.created;
      if (!raw) key = 'Unknown';
      else {
        const d = new Date(raw);
        const days = Math.floor((Date.now() - d.getTime()) / 86400000);
        if (d.toDateString() === todayStr) key = 'Today';
        else if (days <= 1) key = 'Yesterday';
        else if (days <= 7) key = 'Earlier this week';
        else if (days <= 30) key = 'Earlier this month';
        else key = d.toLocaleDateString(undefined, { month: 'long', year: 'numeric' });
      }
    }
    const arr = map.get(key) ?? [];
    arr.push(e);
    map.set(key, arr);
  }
  return Array.from(map.entries()).map(([title, items]) => ({ title, items }));
}

export interface ShellMenuItemDto {
  id: number;
  label: string;
  verb: string;
  iconDataUrl: string | null;
  isSeparator: boolean;
  disabled: boolean;
  children: ShellMenuItemDto[];
}

export interface ShellMenuSessionDto {
  sessionId: number;
  items: ShellMenuItemDto[];
}

export const IMAGE_EXTS = new Set(['png', 'jpg', 'jpeg', 'gif', 'bmp', 'webp', 'ico', 'tiff', 'tif', 'tga']);
export const ARCHIVE_EXTS = new Set(['zip', '7z', 'tar', 'gz', 'tgz', 'xz', 'bz2', 'rar', 'iso']);
export function isImageExt(ext: string) { return IMAGE_EXTS.has(ext.toLowerCase()); }
export function isArchiveExt(ext: string) { return ARCHIVE_EXTS.has(ext.toLowerCase()); }
