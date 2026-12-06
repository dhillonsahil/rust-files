import React, { useState } from 'react';
import {
  Archive,
  ArrowUpDown,
  ChevronDown,
  Clipboard,
  Columns2,
  Copy,
  Filter,
  FolderPlus,
  GitBranch,
  Image,
  LayoutGrid,
  LayoutList,
  PanelRight,
  Pencil,
  PlusCircle,
  Redo2,
  RotateCw,
  Scissors,
  Terminal,
  Trash2,
  Undo2,
  Wrench,
  X,
} from 'lucide-react';
import {
  AppSettings,
  FolderSortPlacement,
  GroupOption,
  LayoutMode,
  PaneState,
  SortOption,
  ViewSizePreset,
  isArchiveExt,
  isImageExt,
} from '../types';

interface Props {
  pane: PaneState;
  settings: AppSettings;
  dualPane: boolean;
  showShelfPane: boolean;
  canUndo: boolean;
  canRedo: boolean;
  onCommand: (cmd: string) => void;
  onSetLayout: (mode: LayoutMode) => void;
  onSetViewSize: (sz: ViewSizePreset) => void;
  onSetSort: (opt: SortOption) => void;
  onSetSortDir: (asc: boolean) => void;
  onSetPlacement: (p: FolderSortPlacement) => void;
  onSetGroup: (g: GroupOption) => void;
  onFilterChange: (text: string) => void;
  onGitAction: (args: string[]) => void;
}

export const ActionToolbar: React.FC<Props> = ({
  pane,
  settings,
  dualPane,
  showShelfPane,
  canUndo,
  canRedo,
  onCommand,
  onSetLayout,
  onSetViewSize,
  onSetSort,
  onSetSortDir,
  onSetPlacement,
  onSetGroup,
  onFilterChange,
  onGitAction,
}) => {
  const [openMenu, setOpenMenu] = useState<'new' | 'view' | 'sort' | 'git' | null>(null);

  if (!settings.appearance.show_toolbar || pane.location.type === 'Home' || pane.location.type === 'Settings') {
    return null;
  }

  const isFolder = pane.location.type === 'Folder';
  const isRb = pane.location.type === 'RecycleBin';
  const selCount = pane.selected.length;
  const allEntries =
    pane.pref.layout === 'Columns' && pane.millerColumns.length > 0
      ? pane.millerColumns.flatMap((c) => c.entries)
      : pane.entries;
  const selEntries = allEntries.filter((e) => pane.selected.includes(e.path));
  const allArchives = selEntries.length > 0 && selEntries.every((e) => e.is_archive || isArchiveExt(e.extension));
  const allImages = selEntries.length > 0 && selEntries.every((e) => isImageExt(e.extension));
  const showLabels = settings.appearance.show_toolbar_labels;
  const vis = new Set(settings.appearance.visible_toolbar_commands);
  const canPaste = isFolder || (pane.pref.layout === 'Columns' && !!pane.activeColumnPath);

  const tbBtn = (id: string, title: string, label: string, enabled: boolean, icon: React.ReactNode, cmd: string) => {
    if (!vis.has(id)) return null;
    return (
      <button key={id} className="icon-btn" disabled={!enabled} title={title} onClick={() => onCommand(cmd)}>
        {icon}
        {showLabels && <span>{label}</span>}
      </button>
    );
  };

  const curLayout = pane.pref.layout;
  const layoutIcon =
    curLayout === 'Grid' || curLayout === 'Cards' || curLayout === 'Gallery' ? (
      <LayoutGrid size={15} />
    ) : curLayout === 'Columns' ? (
      <Columns2 size={15} />
    ) : (
      <LayoutList size={15} />
    );

  return (
    <div onClick={() => setOpenMenu(null)}>
      <div className="action-toolbar">
        <div className="toolbar-group">
          {canPaste && vis.has('AddItem') && (
            <div style={{ position: 'relative' }}>
              <button
                className="icon-btn"
                title="New item"
                onClick={(e) => {
                  e.stopPropagation();
                  setOpenMenu((m) => (m === 'new' ? null : 'new'));
                }}
              >
                <PlusCircle size={15} />
                <span>New</span>
                <ChevronDown size={12} />
              </button>
              {openMenu === 'new' && (
                <div className="fluent-menu" style={{ position: 'absolute', top: 32, left: 0, minWidth: 205 }} onClick={(e) => e.stopPropagation()}>
                  <button className="menu-row" onClick={() => { onCommand('CreateFolder'); setOpenMenu(null); }}>
                    <span className="menu-row-left"><FolderPlus size={14} color="var(--accent)" /> Folder</span>
                    <span className="menu-shortcut">Ctrl+Shift+N</span>
                  </button>
                  <button className="menu-row" onClick={() => { onCommand('CreateFile'); setOpenMenu(null); }}>
                    <span>File</span>
                  </button>
                  <button className="menu-row" onClick={() => { onCommand('CreateShortcut'); setOpenMenu(null); }}>
                    <span>Shortcut (.lnk)</span>
                  </button>
                  {selCount > 0 && (
                    <button className="menu-row" onClick={() => { onCommand('CreateFolderWithSelection'); setOpenMenu(null); }}>
                      <span>Folder with selection</span>
                    </button>
                  )}
                </div>
              )}
            </div>
          )}

          {isRb ? (
            <>
              <button className="icon-btn" disabled={selCount === 0} onClick={() => onCommand('RestoreRecycleBin')}>Restore selected</button>
              <button className="icon-btn" onClick={() => onCommand('RestoreAllRecycleBin')}>Restore all</button>
              <button className="icon-btn" onClick={() => onCommand('EmptyRecycleBin')}>Empty Recycle Bin</button>
            </>
          ) : (
            <>
              {canPaste && <div className="toolbar-sep" />}
              {tbBtn('CutItem', 'Cut (Ctrl+X)', 'Cut', selCount > 0, <Scissors size={14} />, 'CutItem')}
              {tbBtn('CopyItem', 'Copy (Ctrl+C)', 'Copy', selCount > 0, <Copy size={14} />, 'CopyItem')}
              {tbBtn('PasteItem', 'Paste (Ctrl+V)', 'Paste', canPaste, <Clipboard size={14} />, 'PasteItem')}
              {tbBtn('Rename', selCount > 1 ? 'Bulk Rename (Ctrl+F2)' : 'Rename (F2)', 'Rename', selCount > 0, <Pencil size={14} />, 'Rename')}
              {tbBtn('DeleteItem', 'Delete (Del)', 'Delete', selCount > 0, <Trash2 size={14} />, 'DeleteItem')}
              {tbBtn('OpenProperties', 'Properties (Alt+Enter)', 'Properties', true, <Wrench size={14} />, 'OpenProperties')}
              <div className="toolbar-sep" />
              <button className="icon-btn" disabled={!canUndo} title="Undo (Ctrl+Z)" onClick={() => onCommand('Undo')}>
                <Undo2 size={14} />
              </button>
              <button className="icon-btn" disabled={!canRedo} title="Redo (Ctrl+Y)" onClick={() => onCommand('Redo')}>
                <Redo2 size={14} />
              </button>
              {canPaste && tbBtn('OpenTerminal', 'Open in Terminal (Ctrl+`)', 'Terminal', true, <Terminal size={14} />, 'OpenTerminal')}
            </>
          )}

          {allArchives && (
            <>
              <div className="toolbar-sep" />
              <button className="icon-btn" onClick={() => onCommand('DecompressArchiveHereSmart')}>
                <Archive size={14} /> Extract
              </button>
            </>
          )}
          {!allArchives && selCount > 0 && canPaste && vis.has('CompressIntoZip') && (
            <button className="icon-btn" title="Compress to ZIP" onClick={() => onCommand('CompressIntoZip')}>
              <Archive size={14} />
            </button>
          )}
          {allImages && (
            <>
              <div className="toolbar-sep" />
              <button className="icon-btn" title="Rotate Right 90°" onClick={() => onCommand('RotateRight')}><RotateCw size={14} /></button>
              <button className="icon-btn" title="Set as Wallpaper" onClick={() => onCommand('SetAsWallpaper')}><Image size={14} /></button>
            </>
          )}

          {pane.gitState && (
            <>
              <div className="toolbar-sep" />
              <div style={{ position: 'relative' }}>
                <button
                  className="icon-btn"
                  style={{ color: 'var(--accent)', fontWeight: 500 }}
                  onClick={(e) => {
                    e.stopPropagation();
                    setOpenMenu((m) => (m === 'git' ? null : 'git'));
                  }}
                >
                  <GitBranch size={14} />
                  <span>{pane.gitState.branch}</span>
                  <span style={{ fontSize: 11, color: 'var(--text-secondary)' }}>
                    (↑{pane.gitState.ahead} ↓{pane.gitState.behind} ~{pane.gitState.modified_count + pane.gitState.untracked_count})
                  </span>
                </button>
                {openMenu === 'git' && (
                  <div className="fluent-menu" style={{ position: 'absolute', top: 32, left: 0, minWidth: 210 }} onClick={(e) => e.stopPropagation()}>
                    {pane.gitState.branches.map((br) => (
                      <button
                        key={br.name}
                        className="menu-row"
                        onClick={() => {
                          if (!br.is_current) onGitAction(['checkout', br.name]);
                          setOpenMenu(null);
                        }}
                      >
                        <span>{br.is_current ? `✓ ${br.name}` : br.name}</span>
                      </button>
                    ))}
                    <div className="menu-divider" />
                    <button className="menu-row" onClick={() => { onCommand('GitNewBranch'); setOpenMenu(null); }}><span>Create new branch...</span></button>
                    <button className="menu-row" onClick={() => { onGitAction(['fetch', '--all']); setOpenMenu(null); }}><span>Fetch</span></button>
                    <button className="menu-row" onClick={() => { onGitAction(['pull']); setOpenMenu(null); }}><span>Pull</span></button>
                    <button className="menu-row" onClick={() => { onGitAction(['push']); setOpenMenu(null); }}><span>Push</span></button>
                  </div>
                )}
              </div>
            </>
          )}
        </div>

        {/* Right side: Icon-only Filter pill, Sort ⌄, View ⌄, Dual Pane, Info Pane */}
        <div className="toolbar-group">
          <button
            className={`icon-btn ${settings.appearance.show_filter_header ? 'active' : ''}`}
            title="Toggle Filter Bar (Ctrl+F)"
            onClick={() => onCommand('ToggleFilterHeader')}
          >
            <Filter size={14} />
            {showLabels && <span>Filter</span>}
          </button>

          <div style={{ position: 'relative' }}>
            <button
              className="icon-btn"
              title="Sort & Group"
              onClick={(e) => {
                e.stopPropagation();
                setOpenMenu((m) => (m === 'sort' ? null : 'sort'));
              }}
            >
              <ArrowUpDown size={14} />
              {showLabels && <span>Sort</span>}
              <ChevronDown size={12} />
            </button>
            {openMenu === 'sort' && (
              <div className="fluent-menu" style={{ position: 'absolute', top: 32, right: 0, minWidth: 200 }} onClick={(e) => e.stopPropagation()}>
                {([
                  ['Name', 'Name'],
                  ['DateModified', 'Date modified'],
                  ['DateCreated', 'Date created'],
                  ['Size', 'Size'],
                  ['FileType', 'Type'],
                  ['FileTag', 'Tags'],
                ] as [SortOption, string][]).map(([opt, lbl]) => (
                  <button key={opt} className="menu-row" onClick={() => { onSetSort(opt); setOpenMenu(null); }}>
                    <span>{pane.pref.sort_option === opt ? `● ${lbl}` : lbl}</span>
                  </button>
                ))}
                <div className="menu-divider" />
                <button className="menu-row" onClick={() => { onSetSortDir(true); setOpenMenu(null); }}>
                  <span>{pane.pref.sort_direction === 'Ascending' ? '● Ascending' : 'Ascending'}</span>
                </button>
                <button className="menu-row" onClick={() => { onSetSortDir(false); setOpenMenu(null); }}>
                  <span>{pane.pref.sort_direction === 'Descending' ? '● Descending' : 'Descending'}</span>
                </button>
                <div className="menu-divider" />
                {([
                  ['FoldersFirst', 'Folders first'],
                  ['FilesFirst', 'Files first'],
                  ['Together', 'Together'],
                ] as [FolderSortPlacement, string][]).map(([p, lbl]) => (
                  <button key={p} className="menu-row" onClick={() => { onSetPlacement(p); setOpenMenu(null); }}>
                    <span>{pane.pref.folder_sort_placement === p ? `● ${lbl}` : lbl}</span>
                  </button>
                ))}
                <div className="menu-divider" />
                <div style={{ padding: '4px 10px', fontSize: 11, color: 'var(--text-tertiary)' }}>Group by</div>
                {(['None', 'Name', 'DateModified', 'FileType', 'Size', 'FileTag'] as GroupOption[]).map((g) => (
                  <button key={g} className="menu-row" onClick={() => { onSetGroup(g); setOpenMenu(null); }}>
                    <span>{pane.pref.group_option === g ? `● ${g}` : g}</span>
                  </button>
                ))}
              </div>
            )}
          </div>

          <div style={{ position: 'relative' }}>
            <button
              className="icon-btn"
              title={`Layout (${curLayout})`}
              onClick={(e) => {
                e.stopPropagation();
                setOpenMenu((m) => (m === 'view' ? null : 'view'));
              }}
            >
              {layoutIcon}
              {showLabels && <span>{curLayout}</span>}
              <ChevronDown size={12} />
            </button>
            {openMenu === 'view' && (
              <div className="fluent-menu" style={{ position: 'absolute', top: 32, right: 0, minWidth: 205 }} onClick={(e) => e.stopPropagation()}>
                {(['Details', 'List', 'Cards', 'Grid', 'Columns', 'Gallery', 'Adaptive'] as LayoutMode[]).map((m, idx) => (
                  <button key={m} className="menu-row" onClick={() => { onSetLayout(m); setOpenMenu(null); }}>
                    <span>{curLayout === m ? `● ${m}` : m}</span>
                    {idx < 5 && <span className="menu-shortcut">Ctrl+Shift+{idx + 1}</span>}
                  </button>
                ))}
                <div className="menu-divider" />
                <div style={{ padding: '4px 10px', fontSize: 11, color: 'var(--text-tertiary)' }}>Item size</div>
                {(['Compact', 'Medium', 'Large', 'ExtraLarge'] as ViewSizePreset[]).map((sz) => (
                  <button key={sz} className="menu-row" onClick={() => { onSetViewSize(sz); setOpenMenu(null); }}>
                    <span>{pane.pref.view_size === sz ? `● ${sz}` : sz}</span>
                  </button>
                ))}
                <div className="menu-divider" />
                <button className="menu-row" onClick={() => { onCommand('ToggleHiddenItems'); setOpenMenu(null); }}>
                  <span>{settings.folders.show_hidden_items ? '✓ Hidden items' : 'Hidden items'}</span>
                  <span className="menu-shortcut">Ctrl+H</span>
                </button>
                <button className="menu-row" onClick={() => { onCommand('ToggleFileExtensions'); setOpenMenu(null); }}>
                  <span>{settings.folders.show_file_extensions ? '✓ File extensions' : 'File extensions'}</span>
                </button>
              </div>
            )}
          </div>

          <button className={`icon-btn ${dualPane ? 'active' : ''}`} title="Dual Pane (Ctrl+Shift+S)" onClick={() => onCommand('ToggleDualPane')}>
            <Columns2 size={14} />
          </button>

          {settings.appearance.show_shelf_pane_button && (
            <button className={`icon-btn ${showShelfPane ? 'active' : ''}`} title="Shelf Pane (Ctrl+Shift+B)" onClick={() => onCommand('ToggleShelfPane')}>
              <FolderPlus size={14} />
            </button>
          )}

          <button className={`icon-btn ${settings.info_pane.is_enabled ? 'active' : ''}`} title="Details & Preview Pane (Ctrl+P)" onClick={() => onCommand('ToggleInfoPane')}>
            <PanelRight size={15} />
          </button>
        </div>
      </div>

      {settings.appearance.show_filter_header && (
        <div className="filter-strip">
          <span style={{ color: 'var(--text-secondary)', fontWeight: 600 }}>－</span>
          <span style={{ fontSize: 13 }}>Filtering for</span>
          <input
            className="filter-input-box"
            placeholder="Filename"
            value={pane.filterText}
            onChange={(e) => onFilterChange(e.target.value)}
          />
          {pane.filterText && (
            <button className="icon-btn" onClick={() => onFilterChange('')} title="Clear filter">
              <X size={13} />
            </button>
          )}
        </div>
      )}
    </div>
  );
};
