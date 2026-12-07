import React, { useEffect, useMemo, useState } from 'react';
import {
  Archive,
  ChevronRight,
  Columns2,
  Copy,
  FilePlus,
  FolderOpen,
  FolderPlus,
  HardDrive,
  Image,
  Link2,
  MoreHorizontal,
  Pencil,
  Pin,
  PinOff,
  PlusSquare,
  RefreshCw,
  RotateCw,
  Scissors,
  Settings,
  Shield,
  Tag,
  Terminal,
  Trash2,
  Wrench,
} from 'lucide-react';
import { api } from '../api';
import {
  AppSettings,
  FileEntry,
  LayoutMode,
  PaneLocation,
  ShellMenuItemDto,
  SortOption,
  isArchiveExt,
  isDirEntry,
  isImageExt,
} from '../types';
import type { HomeCtxTarget } from './HomePage';

const REDUNDANT_SHELL_VERBS = new Set([
  'open',
  'opennewtab',
  'opennewwindow',
  'opennewprocess',
  'explore',
  'cut',
  'copy',
  'paste',
  'pastelink',
  'link',
  'delete',
  'rename',
  'properties',
  'find',
  'openas',
  'runas',
  'pintohome',
  'copyaspath',
  'eject',
]);

const REDUNDANT_SHELL_LABELS = new Set([
  'open',
  'open in new tab',
  'open in new window',
  'open in new process',
  'open in terminal',
  'cut',
  'copy',
  'paste',
  'paste shortcut',
  'create shortcut',
  'delete',
  'rename',
  'properties',
  'open with',
  'open with...',
  'run as administrator',
  'copy as path',
  'pin to quick access',
  'unpin from quick access',
  'refresh',
  'view',
  'sort by',
  'group by',
  'new',
  'eject',
  'show more options',
]);

function filterShellItems(items: ShellMenuItemDto[]): ShellMenuItemDto[] {
  const filtered: ShellMenuItemDto[] = [];
  for (const item of items) {
    if (item.isSeparator) {
      if (filtered.length > 0 && !filtered[filtered.length - 1].isSeparator) {
        filtered.push(item);
      }
      continue;
    }
    const verb = item.verb.trim().toLowerCase();
    const label = item.label.trim().toLowerCase();
    if (REDUNDANT_SHELL_VERBS.has(verb) || REDUNDANT_SHELL_LABELS.has(label)) {
      continue;
    }
    filtered.push({
      ...item,
      children: item.children.length > 0 ? filterShellItems(item.children) : [],
    });
  }
  while (filtered.length > 0 && filtered[filtered.length - 1].isSeparator) {
    filtered.pop();
  }
  while (filtered.length > 0 && filtered[0].isSeparator) {
    filtered.shift();
  }
  return filtered;
}

function useNativeShellItems(paths: string[], isBackground: boolean) {
  const [sessionId, setSessionId] = useState<number>(0);
  const [items, setItems] = useState<ShellMenuItemDto[]>([]);
  const key = `${isBackground ? 'bg' : 'it'}:${paths.join('|')}`;

  useEffect(() => {
    let cancelled = false;
    let activeSid = 0;
    setItems([]);
    setSessionId(0);
    if (paths.length === 0 || !paths[0]) return;

    api.queryShellContextMenu(paths, isBackground)
      .then((res) => {
        if (cancelled) {
          if (res.sessionId > 0) api.closeShellMenuSession(res.sessionId).catch(() => {});
          return;
        }
        activeSid = res.sessionId;
        setSessionId(res.sessionId);
        setItems(filterShellItems(res.items));
      })
      .catch(() => {});

    return () => {
      cancelled = true;
      if (activeSid > 0) {
        api.closeShellMenuSession(activeSid).catch(() => {});
      }
    };
  }, [key]);

  return { sessionId, items };
}

const ShellMenuSection: React.FC<{
  items: ShellMenuItemDto[];
  sessionId: number;
  flipSubLeft: boolean;
  onClose: () => void;
}> = ({ items, sessionId, flipSubLeft, onClose }) => {
  const [openSubId, setOpenSubId] = useState<string | null>(null);
  if (items.length === 0) return null;

  const invokeItem = (item: ShellMenuItemDto) => {
    if (item.disabled || item.id <= 0) return;
    api.invokeShellMenuItem(sessionId, item.id).catch(() => {});
    onClose();
  };

  return (
    <>
      <div className="menu-divider" />
      {items.map((item, idx) => {
        if (item.isSeparator) {
          return <div key={`sep-${idx}`} className="menu-divider" />;
        }
        const itemKey = `${item.id}-${item.label}-${idx}`;
        const hasChildren = item.children.length > 0;
        return (
          <div
            key={itemKey}
            style={{ position: 'relative' }}
            onMouseEnter={() => hasChildren && setOpenSubId(itemKey)}
            onMouseLeave={() => hasChildren && setOpenSubId(null)}
          >
            <button
              className="menu-row"
              disabled={item.disabled}
              style={{ opacity: item.disabled ? 0.45 : 1 }}
              onClick={() => {
                if (!hasChildren) invokeItem(item);
                else if (item.id > 0) invokeItem(item);
              }}
            >
              <span className="menu-row-left">
                {item.iconDataUrl ? (
                  <img
                    src={item.iconDataUrl}
                    width={15}
                    height={15}
                    alt=""
                    style={{ objectFit: 'contain', flexShrink: 0 }}
                  />
                ) : (
                  <MoreHorizontal size={14} color="var(--accent)" />
                )}
                <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap', maxWidth: 195 }}>
                  {item.label}
                </span>
              </span>
              {hasChildren && <ChevronRight size={13} color="var(--text-tertiary)" />}
            </button>
            {hasChildren && openSubId === itemKey && (
              <div
                className="fluent-menu"
                style={{
                  position: 'absolute',
                  left: flipSubLeft ? undefined : '100%',
                  right: flipSubLeft ? '100%' : undefined,
                  top: 0,
                  minWidth: 195,
                  zIndex: 1005,
                }}
              >
                {item.children.map((ch, cIdx) =>
                  ch.isSeparator ? (
                    <div key={`csep-${cIdx}`} className="menu-divider" />
                  ) : (
                    <button
                      key={`${ch.id}-${ch.label}-${cIdx}`}
                      className="menu-row"
                      disabled={ch.disabled}
                      style={{ opacity: ch.disabled ? 0.45 : 1 }}
                      onClick={() => invokeItem(ch)}
                    >
                      <span className="menu-row-left">
                        {ch.iconDataUrl ? (
                          <img src={ch.iconDataUrl} width={14} height={14} alt="" style={{ objectFit: 'contain', flexShrink: 0 }} />
                        ) : (
                          <span style={{ width: 14 }} />
                        )}
                        <span>{ch.label}</span>
                      </span>
                    </button>
                  )
                )}
              </div>
            )}
          </div>
        );
      })}
    </>
  );
};

export interface ContextMenuState {
  mode: 'item' | 'background';
  x: number;
  y: number;
  targetDir: string;
}

interface Props {
  menu: ContextMenuState;
  selectedEntries: FileEntry[];
  settings: AppSettings;
  curLayout: LayoutMode;
  curSort: SortOption;
  isPinnedPath: (path: string) => boolean;
  onClose: () => void;
  onCommand: (cmd: string, targetDir?: string) => void;
  onToggleTag: (uid: string) => void;
  onSetLayout: (mode: LayoutMode) => void;
  onSetSort: (opt: SortOption) => void;
}

export const ContextMenu: React.FC<Props> = ({
  menu,
  selectedEntries,
  settings,
  curLayout,
  curSort,
  isPinnedPath,
  onClose,
  onCommand,
  onToggleTag,
  onSetLayout,
  onSetSort,
}) => {
  const [sub, setSub] = useState<'compress' | 'tags' | 'image' | 'view' | 'sort' | null>(null);

  const first = selectedEntries[0];
  const isSingle = selectedEntries.length === 1;
  const isFolder = first ? isDirEntry(first) : false;
  const isArchive = selectedEntries.length > 0 && selectedEntries.every((e) => e.is_archive || isArchiveExt(e.extension));
  const isImage = selectedEntries.length > 0 && selectedEntries.every((e) => isImageExt(e.extension));
  const dirForOps = menu.targetDir;
  const isBackground = menu.mode === 'background' || selectedEntries.length === 0;

  const shellTargetPaths = useMemo(
    () => (isBackground ? (dirForOps ? [dirForOps] : []) : selectedEntries.map((e) => e.path)),
    [isBackground, dirForOps, selectedEntries]
  );
  const { sessionId: shellSessionId, items: shellItems } = useNativeShellItems(shellTargetPaths, isBackground);

  const estHeight = Math.min(window.innerHeight - 16, 460 + shellItems.length * 30);
  const left = Math.min(menu.x, Math.max(8, window.innerWidth - 275));
  const top = Math.min(menu.y, Math.max(8, window.innerHeight - estHeight));
  const flipSubLeft = left + 470 > window.innerWidth;

  if (isBackground) {
    return (
      <div className="fluent-menu" style={{ left, top }} onClick={(e) => e.stopPropagation()}>
        <div className="menu-icon-strip">
          <button className="menu-strip-btn" title="Paste (Ctrl+V)" disabled={!dirForOps} onClick={() => { onCommand('PasteItem', dirForOps); onClose(); }}>
            <Copy size={15} color="var(--accent)" />
          </button>
          <button className="menu-strip-btn" title="Refresh (F5)" onClick={() => { onCommand('RefreshItems', dirForOps); onClose(); }}>
            <RefreshCw size={15} />
          </button>
          <button className="menu-strip-btn" title="New folder (Ctrl+Shift+N)" disabled={!dirForOps} onClick={() => { onCommand('CreateFolder', dirForOps); onClose(); }}>
            <FolderPlus size={15} color="var(--accent)" />
          </button>
          <button className="menu-strip-btn" title="Properties (Alt+Enter)" disabled={!dirForOps} onClick={() => { onCommand('OpenProperties', dirForOps); onClose(); }}>
            <Wrench size={15} />
          </button>
        </div>
        <div className="menu-divider" />
        <div style={{ position: 'relative' }} onMouseEnter={() => setSub('view')} onMouseLeave={() => setSub(null)}>
          <button className="menu-row">
            <span className="menu-row-left"><Columns2 size={14} /> Layout</span>
            <ChevronRight size={13} color="var(--text-tertiary)" />
          </button>
          {sub === 'view' && (
            <div className="fluent-menu" style={{ position: 'absolute', left: '100%', top: 0, minWidth: 165 }}>
              {(['Details', 'List', 'Cards', 'Grid', 'Columns', 'Gallery'] as LayoutMode[]).map((m) => (
                <button key={m} className="menu-row" onClick={() => { onSetLayout(m); onClose(); }}>
                  <span>{curLayout === m ? `● ${m}` : m}</span>
                </button>
              ))}
            </div>
          )}
        </div>
        <div style={{ position: 'relative' }} onMouseEnter={() => setSub('sort')} onMouseLeave={() => setSub(null)}>
          <button className="menu-row">
            <span className="menu-row-left"><MoreHorizontal size={14} /> Sort by</span>
            <ChevronRight size={13} color="var(--text-tertiary)" />
          </button>
          {sub === 'sort' && (
            <div className="fluent-menu" style={{ position: 'absolute', left: '100%', top: 0, minWidth: 165 }}>
              {(['Name', 'DateModified', 'FileType', 'Size'] as SortOption[]).map((o) => (
                <button key={o} className="menu-row" onClick={() => { onSetSort(o); onClose(); }}>
                  <span>{curSort === o ? `● ${o}` : o}</span>
                </button>
              ))}
            </div>
          )}
        </div>
        <div className="menu-divider" />
        {dirForOps && (
          <>
            <button className="menu-row" onClick={() => { onCommand('CreateFolder', dirForOps); onClose(); }}>
              <span className="menu-row-left"><FolderPlus size={14} color="var(--accent)" /> New folder</span>
              <span className="menu-shortcut">Ctrl+Shift+N</span>
            </button>
            <button className="menu-row" onClick={() => { onCommand('CreateFile', dirForOps); onClose(); }}>
              <span className="menu-row-left"><FilePlus size={14} /> New file</span>
            </button>
            <button className="menu-row" onClick={() => { onCommand('CreateShortcut', dirForOps); onClose(); }}>
              <span className="menu-row-left"><Link2 size={14} /> New shortcut</span>
            </button>
            <div className="menu-divider" />
            <button className="menu-row" onClick={() => { onCommand('PasteItem', dirForOps); onClose(); }}>
              <span className="menu-row-left"><Copy size={14} color="var(--accent)" /> Paste</span>
              <span className="menu-shortcut">Ctrl+V</span>
            </button>
            <button className="menu-row" onClick={() => { onCommand('PasteItemAsShortcut', dirForOps); onClose(); }}>
              <span className="menu-row-left"><Link2 size={14} /> Paste shortcut</span>
            </button>
            <div className="menu-divider" />
            <button className="menu-row" onClick={() => { onCommand('OpenTerminal', dirForOps); onClose(); }}>
              <span className="menu-row-left"><Terminal size={14} /> Open in Windows Terminal</span>
              <span className="menu-shortcut">Ctrl+`</span>
            </button>
            <button className="menu-row" onClick={() => { onCommand('OpenInExplorer', dirForOps); onClose(); }}>
              <span className="menu-row-left"><FolderOpen size={14} /> Open in File Explorer</span>
              <span className="menu-shortcut">Ctrl+Shift+E</span>
            </button>
            <button className="menu-row" onClick={() => { onCommand('PropertiesForDir', dirForOps); onClose(); }}>
              <span className="menu-row-left"><Wrench size={14} /> Properties</span>
              <span className="menu-shortcut">Alt+Enter</span>
            </button>
            <ShellMenuSection items={shellItems} sessionId={shellSessionId} flipSubLeft={flipSubLeft} onClose={onClose} />
            <div className="menu-divider" />
            <button className="menu-row" onClick={() => { api.showNativeShellMenu(dirForOps); onClose(); }}>
              <span className="menu-row-left"><MoreHorizontal size={14} /> Show more options</span>
            </button>
          </>
        )}
      </div>
    );
  }

  return (
    <div className="fluent-menu" style={{ left, top }} onClick={(e) => e.stopPropagation()}>
      {/* Screenshot 3 top horizontal icon bar */}
      <div className="menu-icon-strip">
        <button className="menu-strip-btn" title="Cut (Ctrl+X)" onClick={() => { onCommand('CutItem'); onClose(); }}>
          <Scissors size={16} color="var(--accent)" />
        </button>
        <button className="menu-strip-btn" title="Copy (Ctrl+C)" onClick={() => { onCommand('CopyItem'); onClose(); }}>
          <Copy size={16} color="var(--accent)" />
        </button>
        <button className="menu-strip-btn" title="Paste (Ctrl+V)" disabled={!isFolder} onClick={() => { onCommand('PasteItem', first.path); onClose(); }}>
          <PlusSquare size={16} color="var(--accent)" />
        </button>
        <button className="menu-strip-btn" title="Rename (F2)" onClick={() => { onCommand('Rename'); onClose(); }}>
          <Pencil size={16} />
        </button>
        <button className="menu-strip-btn" title="Delete (Del)" onClick={() => { onCommand('DeleteItem'); onClose(); }}>
          <Trash2 size={16} />
        </button>
        <button className="menu-strip-btn" title="Properties (Alt+Enter)" onClick={() => { onCommand('OpenProperties'); onClose(); }}>
          <Wrench size={16} />
        </button>
      </div>
      <div className="menu-divider" />

      <button className="menu-row" onClick={() => { onCommand('OpenItem'); onClose(); }}>
        <span className="menu-row-left"><FolderOpen size={14} color="var(--accent)" /> Open</span>
        <span className="menu-shortcut">Enter</span>
      </button>

      {isSingle && isFolder && (
        <>
          <button className="menu-row" onClick={() => { onCommand('OpenSelectionInNewTab'); onClose(); }}>
            <span className="menu-row-left"><FolderPlus size={14} color="var(--accent)" /> Open in new tab</span>
          </button>
          <button className="menu-row" onClick={() => { onCommand('OpenSelectionInNewWindow'); onClose(); }}>
            <span className="menu-row-left"><Columns2 size={14} color="var(--accent)" /> Open in new window</span>
          </button>
          <button className="menu-row" onClick={() => { onCommand('OpenSelectionInOtherPane'); onClose(); }}>
            <span className="menu-row-left"><Columns2 size={14} /> Open in other pane</span>
          </button>
        </>
      )}

      {isSingle && !isFolder && (
        <>
          <button className="menu-row" onClick={() => { onCommand('RunAsAdmin'); onClose(); }}>
            <span className="menu-row-left"><Shield size={14} color="var(--accent)" /> Run as administrator</span>
          </button>
          <button className="menu-row" onClick={() => { onCommand('OpenWith'); onClose(); }}>
            <span className="menu-row-left"><MoreHorizontal size={14} /> Open with...</span>
          </button>
          <button className="menu-row" onClick={() => { onCommand('EditInNotepad'); onClose(); }}>
            <span className="menu-row-left"><Pencil size={14} /> Edit in Notepad</span>
          </button>
          {first.extension.toLowerCase() === 'ps1' && (
            <button className="menu-row" onClick={() => { onCommand('RunWithPowerShell'); onClose(); }}>
              <span className="menu-row-left"><Terminal size={14} color="var(--accent)" /> Run with PowerShell</span>
            </button>
          )}
        </>
      )}

      <div className="menu-divider" />
      <button className="menu-row" onClick={() => { onCommand('CopyPath'); onClose(); }}>
        <span className="menu-row-left"><Link2 size={14} color="var(--accent)" /> Copy item path</span>
        <span className="menu-shortcut">Ctrl+Shift+C</span>
      </button>
      <button className="menu-row" onClick={() => { onCommand('CreateFolderWithSelection', dirForOps); onClose(); }}>
        <span className="menu-row-left"><FolderPlus size={14} color="var(--accent)" /> Create folder with selection</span>
      </button>
      {selectedEntries.length > 1 && (
        <button className="menu-row" onClick={() => { onCommand('BulkRename'); onClose(); }}>
          <span className="menu-row-left"><Pencil size={14} color="var(--accent)" /> Bulk Rename...</span>
          <span className="menu-shortcut">Ctrl+F2</span>
        </button>
      )}
      <button className="menu-row" onClick={() => { onCommand('AddToShelf'); onClose(); }}>
        <span className="menu-row-left"><PlusSquare size={14} /> Add to Shelf</span>
      </button>
      {isFolder && (
        <button className="menu-row" onClick={() => { onCommand('PinToSidebar'); onClose(); }}>
          {first && isPinnedPath(first.path) ? (
            <span className="menu-row-left"><PinOff size={14} color="var(--accent)" /> Unpin from Quick Access & Sidebar</span>
          ) : (
            <span className="menu-row-left"><Pin size={14} color="var(--accent)" /> Pin to Quick Access & Sidebar</span>
          )}
        </button>
      )}

      <div style={{ position: 'relative' }} onMouseEnter={() => setSub('compress')} onMouseLeave={() => setSub(null)}>
        <button className="menu-row">
          <span className="menu-row-left"><Archive size={14} color="var(--accent)" /> Compress</span>
          <ChevronRight size={13} color="var(--text-tertiary)" />
        </button>
        {sub === 'compress' && (
          <div className="fluent-menu" style={{ position: 'absolute', left: '100%', top: 0, minWidth: 190 }}>
            {isArchive && (
              <>
                <button className="menu-row" onClick={() => { onCommand('DecompressArchiveHereSmart'); onClose(); }}><span>Extract here (Smart)</span></button>
                <button className="menu-row" onClick={() => { onCommand('DecompressArchiveHere'); onClose(); }}><span>Extract here</span></button>
                <button className="menu-row" onClick={() => { onCommand('DecompressArchive'); onClose(); }}><span>Extract...</span></button>
                <div className="menu-divider" />
              </>
            )}
            <button className="menu-row" onClick={() => { onCommand('CompressIntoZip'); onClose(); }}><span>Compress to ZIP</span></button>
            <button className="menu-row" onClick={() => { onCommand('CompressIntoSevenZip'); onClose(); }}><span>Compress to 7z</span></button>
            <button className="menu-row" onClick={() => { onCommand('CompressIntoArchive'); onClose(); }}><span>Create archive...</span></button>
          </div>
        )}
      </div>

      {isImage && (
        <div style={{ position: 'relative' }} onMouseEnter={() => setSub('image')} onMouseLeave={() => setSub(null)}>
          <button className="menu-row">
            <span className="menu-row-left"><Image size={14} /> Image</span>
            <ChevronRight size={13} color="var(--text-tertiary)" />
          </button>
          {sub === 'image' && (
            <div className="fluent-menu" style={{ position: 'absolute', left: '100%', top: 0, minWidth: 185 }}>
              <button className="menu-row" onClick={() => { onCommand('RotateLeft'); onClose(); }}><span className="menu-row-left"><RotateCw size={13} /> Rotate left 90°</span></button>
              <button className="menu-row" onClick={() => { onCommand('RotateRight'); onClose(); }}><span className="menu-row-left"><RotateCw size={13} /> Rotate right 90°</span></button>
              <button className="menu-row" onClick={() => { onCommand('SetAsWallpaper'); onClose(); }}><span>Set as wallpaper</span></button>
            </div>
          )}
        </div>
      )}

      <div className="menu-divider" />
      {isFolder && (
        <button className="menu-row" onClick={() => { onCommand('OpenTerminal', first.path); onClose(); }}>
          <span className="menu-row-left"><Terminal size={14} /> Open in Windows Terminal</span>
          <span className="menu-shortcut">Ctrl+`</span>
        </button>
      )}
      <button className="menu-row" onClick={() => { onCommand('OpenInExplorer'); onClose(); }}>
        <span className="menu-row-left"><FolderOpen size={14} /> Reveal in File Explorer</span>
        <span className="menu-shortcut">Ctrl+Shift+E</span>
      </button>

      <div style={{ position: 'relative' }} onMouseEnter={() => setSub('tags')} onMouseLeave={() => setSub(null)}>
        <button className="menu-row">
          <span className="menu-row-left"><Tag size={14} color="#e8a826" /> Edit tags</span>
          <ChevronRight size={13} color="var(--text-tertiary)" />
        </button>
        {sub === 'tags' && (
          <div className="fluent-menu" style={{ position: 'absolute', left: '100%', top: 0, minWidth: 175 }}>
            {settings.file_tags.map((t) => {
              const has = selectedEntries.every((e) => e.tags.includes(t.uid));
              return (
                <button key={t.uid} className="menu-row" onClick={() => { onToggleTag(t.uid); onClose(); }}>
                  <span style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                    <span>{has ? '✓' : ' '}</span>
                    <span style={{ width: 8, height: 8, borderRadius: '50%', background: t.color_hex }} />
                    <span>{t.name}</span>
                  </span>
                </button>
              );
            })}
            <div className="menu-divider" />
            <button className="menu-row" onClick={() => { onCommand('RemoveTags'); onClose(); }}><span>Remove all tags</span></button>
          </div>
        )}
      </div>

      <ShellMenuSection items={shellItems} sessionId={shellSessionId} flipSubLeft={flipSubLeft} onClose={onClose} />

      {isSingle && (
        <>
          <div className="menu-divider" />
          <button className="menu-row" onClick={() => { onCommand('ShowMoreOptions'); onClose(); }}>
            <span className="menu-row-left"><MoreHorizontal size={14} /> Show more options</span>
          </button>
        </>
      )}
    </div>
  );
};

export const HomeContextMenu: React.FC<{
  target: HomeCtxTarget;
  isPinnedPath: (path: string) => boolean;
  onClose: () => void;
  onNavigate: (loc: PaneLocation) => void;
  onOpenNewTab: (loc: PaneLocation) => void;
  onOpenOtherPane: (path: string) => void;
  onTogglePin: (path: string, name?: string) => void;
  onInspectProperties: (path: string) => void;
  onRefreshHome: () => void;
  onToast: (msg: string) => void;
}> = ({
  target,
  isPinnedPath,
  onClose,
  onNavigate,
  onOpenNewTab,
  onOpenOtherPane,
  onTogglePin,
  onInspectProperties,
  onRefreshHome,
  onToast,
}) => {
  const homePaths = useMemo(
    () => (target.kind === 'bg' ? [] : [target.path]),
    [target.kind, target.kind === 'bg' ? '' : target.path]
  );
  const { sessionId: homeSessionId, items: homeShellItems } = useNativeShellItems(homePaths, false);

  const estHeight = Math.min(window.innerHeight - 16, 380 + homeShellItems.length * 30);
  const left = Math.min(target.x, Math.max(8, window.innerWidth - 270));
  const top = Math.min(target.y, Math.max(8, window.innerHeight - estHeight));
  const flipSubLeft = left + 460 > window.innerWidth;

  if (target.kind === 'bg') {
    return (
      <div className="fluent-menu" style={{ left, top }} onClick={(e) => e.stopPropagation()}>
        <button className="menu-row" onClick={() => { onRefreshHome(); onClose(); }}>
          <span className="menu-row-left"><RefreshCw size={14} /> Refresh</span>
        </button>
        <button className="menu-row" onClick={() => { onNavigate({ type: 'Settings' }); onClose(); }}>
          <span className="menu-row-left"><Settings size={14} /> Home Settings</span>
        </button>
      </div>
    );
  }

  if (target.kind === 'recent') {
    const parent = target.path.replace(/[\\/][^\\/]+$/, '');
    return (
      <div className="fluent-menu" style={{ left, top }} onClick={(e) => e.stopPropagation()}>
        <button className="menu-row" onClick={() => { api.openItem(target.path); onClose(); }}>
          <span className="menu-row-left"><FolderOpen size={14} color="var(--accent)" /> Open</span>
        </button>
        <button className="menu-row" onClick={() => { api.openWith(target.path); onClose(); }}>
          <span className="menu-row-left"><MoreHorizontal size={14} /> Open with...</span>
        </button>
        {parent && (
          <button className="menu-row" onClick={() => { onNavigate({ type: 'Folder', path: parent }); onClose(); }}>
            <span className="menu-row-left"><FolderPlus size={14} color="var(--accent)" /> Open file location</span>
          </button>
        )}
        <button className="menu-row" onClick={() => { api.openInExplorer(target.path); onClose(); }}>
          <span className="menu-row-left"><FolderOpen size={14} /> Reveal in File Explorer</span>
        </button>
        <div className="menu-divider" />
        <button className="menu-row" onClick={() => { api.copyText(target.path); onToast('Path copied'); onClose(); }}>
          <span className="menu-row-left"><Link2 size={14} color="var(--accent)" /> Copy item path</span>
        </button>
        {parent && (
          <button className="menu-row" onClick={() => { onTogglePin(parent); onClose(); }}>
            <span className="menu-row-left">
              {isPinnedPath(parent) ? <PinOff size={14} color="var(--accent)" /> : <Pin size={14} color="var(--accent)" />}
              {isPinnedPath(parent) ? ' Unpin parent folder' : ' Pin parent folder'}
            </span>
          </button>
        )}
        <button className="menu-row" onClick={() => { onInspectProperties(target.path); onClose(); }}>
          <span className="menu-row-left"><Wrench size={14} /> Properties</span>
        </button>
        <ShellMenuSection items={homeShellItems} sessionId={homeSessionId} flipSubLeft={flipSubLeft} onClose={onClose} />
      </div>
    );
  }

  const pinned = isPinnedPath(target.path);
  return (
    <div className="fluent-menu" style={{ left, top }} onClick={(e) => e.stopPropagation()}>
      <button className="menu-row" onClick={() => { onNavigate({ type: 'Folder', path: target.path }); onClose(); }}>
        <span className="menu-row-left"><FolderOpen size={14} color="var(--accent)" /> Open</span>
      </button>
      <button className="menu-row" onClick={() => { onOpenNewTab({ type: 'Folder', path: target.path }); onClose(); }}>
        <span className="menu-row-left"><FolderPlus size={14} color="var(--accent)" /> Open in new tab</span>
      </button>
      <button className="menu-row" onClick={() => { onOpenOtherPane(target.path); onClose(); }}>
        <span className="menu-row-left"><Columns2 size={14} /> Open in other pane</span>
      </button>
      <div className="menu-divider" />
      <button className="menu-row" onClick={() => { onTogglePin(target.path, target.name); onClose(); }}>
        <span className="menu-row-left">
          {pinned ? <PinOff size={14} color="var(--accent)" /> : <Pin size={14} color="var(--accent)" />}
          {pinned ? ' Unpin from Quick Access & Sidebar' : ' Pin to Quick Access & Sidebar'}
        </span>
      </button>
      <button className="menu-row" onClick={() => { api.copyText(target.path); onToast('Path copied'); onClose(); }}>
        <span className="menu-row-left"><Link2 size={14} color="var(--accent)" /> Copy path</span>
      </button>
      <button className="menu-row" onClick={() => { api.openTerminal(target.path, false); onClose(); }}>
        <span className="menu-row-left"><Terminal size={14} /> Open in Terminal</span>
      </button>
      <button className="menu-row" onClick={() => { api.openInExplorer(target.path); onClose(); }}>
        <span className="menu-row-left"><FolderOpen size={14} /> Open in File Explorer</span>
      </button>
      {target.kind === 'drive' && target.removable && (
        <button
          className="menu-row"
          onClick={async () => {
            try {
              await api.ejectDrive(target.path);
              onToast(`Ejected ${target.name}`);
            } catch (err) {
              onToast(String(err));
            }
            onClose();
          }}
        >
          <span className="menu-row-left"><HardDrive size={14} /> Eject removable drive</span>
        </button>
      )}
      {target.kind === 'drive' && (
        <button className="menu-row" onClick={() => { api.openStorageSense(); onClose(); }}>
          <span className="menu-row-left"><HardDrive size={14} /> Storage Sense</span>
        </button>
      )}
      <ShellMenuSection items={homeShellItems} sessionId={homeSessionId} flipSubLeft={flipSubLeft} onClose={onClose} />
      <div className="menu-divider" />
      <button className="menu-row" onClick={() => { onInspectProperties(target.path); onClose(); }}>
        <span className="menu-row-left"><Wrench size={14} /> Properties</span>
      </button>
    </div>
  );
};
