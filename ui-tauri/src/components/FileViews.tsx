import React, { useEffect, useRef, useState } from 'react';
import { AlertTriangle, Check, ChevronRight, FolderOpen, Search } from 'lucide-react';
import { beginDragPaths, clearDragPaths, extractDragPaths, hasActiveDrag } from '../drag';
import {
  AppSettings,
  FileEntry,
  LayoutMode,
  PaneLocation,
  PaneState,
  SavedColWidths,
  SortOption,
  displayEntryName,
  formatDateTime,
  formatSize,
  groupEntries,
  isDirEntry,
  isImageExt,
} from '../types';
import { ShellIcon } from './ShellIcon';

interface Props {
  pane: PaneState;
  paneIndex: 0 | 1;
  settings: AppSettings;
  cutPaths: string[];
  canRemoveTab: boolean;
  onActivatePane: () => void;
  onSelectPaths: (paths: string[], anchor: string | null) => void;
  onOpenEntry: (entry: FileEntry) => void;
  onMillerClick: (colIdx: number, entry: FileEntry) => void;
  onFocusColumn: (folderPath: string, clearSelection: boolean) => void;
  onCommitInlineRename: (oldPath: string, newName: string) => void;
  onCancelInlineRename: () => void;
  onColumnHeaderSort: (opt: SortOption) => void;
  onResizeColumns: (cw: SavedColWidths) => void;
  onItemContextMenu: (x: number, y: number, targetDir?: string) => void;
  onBackgroundContextMenu: (x: number, y: number, targetDir: string) => void;
  onDropFilesIntoPath: (sources: string[], dest: string, isMove: boolean) => void;
  onCancelSearch: () => void;
  onRecoverNavigate: (loc: PaneLocation) => void;
  onRecoverBrowse: () => void;
  onRecoverRemoveTab: () => void;
}

function resolveEffectiveLayout(pane: PaneState): LayoutMode {
  if (pane.pref.layout !== 'Adaptive') return pane.pref.layout;
  if (pane.rawEntries.length === 0) return 'Details';
  const imgCnt = pane.rawEntries.filter((e) => isImageExt(e.extension)).length;
  return imgCnt * 2 >= pane.rawEntries.length ? 'Grid' : 'Details';
}

export const FileViews: React.FC<Props> = ({
  pane,
  settings,
  cutPaths,
  canRemoveTab,
  onActivatePane,
  onSelectPaths,
  onOpenEntry,
  onMillerClick,
  onFocusColumn,
  onCommitInlineRename,
  onCancelInlineRename,
  onColumnHeaderSort,
  onResizeColumns,
  onItemContextMenu,
  onBackgroundContextMenu,
  onDropFilesIntoPath,
  onCancelSearch,
  onRecoverNavigate,
  onRecoverBrowse,
  onRecoverRemoveTab,
}) => {
  const [renameText, setRenameText] = useState('');
  const [dropHoverPath, setDropHoverPath] = useState<string | null>(null);
  const [marquee, setMarquee] = useState<{ x1: number; y1: number; x2: number; y2: number } | null>(null);
  const renameInputRef = useRef<HTMLInputElement>(null);
  const renameMountedAtRef = useRef<number>(0);
  const renameCommittedRef = useRef<boolean>(false);
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (pane.inlineRename) {
      renameCommittedRef.current = false;
      renameMountedAtRef.current = Date.now();
      setRenameText(pane.inlineRename.name);
      const focusRename = () => {
        const el = renameInputRef.current;
        if (!el) return;
        el.focus();
        const dot = pane.inlineRename!.name.lastIndexOf('.');
        const allEntries = pane.entries.length > 0 ? pane.entries : pane.millerColumns.flatMap((c) => c.entries);
        const match = allEntries.find((e) => e.path === pane.inlineRename!.path)
          ?? pane.millerColumns.flatMap((c) => c.entries).find((e) => e.path === pane.inlineRename!.path);
        const isDir = match ? isDirEntry(match) : false;
        if (!isDir && dot > 0) {
          el.setSelectionRange(0, dot);
        } else {
          el.select();
        }
      };
      requestAnimationFrame(() => setTimeout(focusRename, 35));
    }
  }, [pane.inlineRename?.path]);

  const layout = resolveEffectiveLayout(pane);
  const showCb = settings.folders.show_checkboxes_when_selecting;
  const showExt = settings.folders.show_file_extensions;
  const currentDir = pane.location.type === 'Folder' ? pane.location.path : '';

  const handleEntryClick = (e: React.MouseEvent, entry: FileEntry, fromCheckbox = false) => {
    e.stopPropagation();
    onActivatePane();
    if (pane.inlineRename?.path === entry.path) return;
    if (fromCheckbox || e.ctrlKey || e.metaKey) {
      const next = pane.selected.includes(entry.path)
        ? pane.selected.filter((p) => p !== entry.path)
        : [...pane.selected, entry.path];
      onSelectPaths(next, entry.path);
    } else if (e.shiftKey && pane.anchorPath) {
      const a = pane.entries.findIndex((x) => x.path === pane.anchorPath);
      const b = pane.entries.findIndex((x) => x.path === entry.path);
      if (a >= 0 && b >= 0) {
        const [lo, hi] = a <= b ? [a, b] : [b, a];
        onSelectPaths(pane.entries.slice(lo, hi + 1).map((x) => x.path), pane.anchorPath);
      } else {
        onSelectPaths([entry.path], entry.path);
      }
    } else {
      onSelectPaths([entry.path], entry.path);
      const singleOpen = isDirEntry(entry)
        ? settings.folders.open_folders_single_click
        : settings.folders.open_files_single_click;
      if (singleOpen) onOpenEntry(entry);
    }
  };

  const handleEntryContextMenu = (e: React.MouseEvent, entry: FileEntry, colFolder?: string) => {
    e.preventDefault();
    e.stopPropagation();
    onActivatePane();
    if (colFolder) onFocusColumn(colFolder, false);
    if (!pane.selected.includes(entry.path)) {
      onSelectPaths([entry.path], entry.path);
    }
    onItemContextMenu(e.clientX, e.clientY, colFolder ?? (isDirEntry(entry) ? entry.path : currentDir));
  };

  const startDrag = (e: React.DragEvent, entry: FileEntry) => {
    const dragPaths = pane.selected.includes(entry.path) ? pane.selected : [entry.path];
    beginDragPaths(e, dragPaths);
  };

  const handleMarqueeStart = (e: React.MouseEvent) => {
    if (e.button !== 0 || e.target !== e.currentTarget) return;
    onActivatePane();
    if (!e.ctrlKey) onSelectPaths([], null);
    const sx = e.clientX;
    const sy = e.clientY;
    const onMove = (mv: MouseEvent) => {
      const box = {
        x1: Math.min(sx, mv.clientX),
        y1: Math.min(sy, mv.clientY),
        x2: Math.max(sx, mv.clientX),
        y2: Math.max(sy, mv.clientY),
      };
      setMarquee(box);
      const nodes = containerRef.current?.querySelectorAll('[data-entry-path]') ?? [];
      const hits: string[] = [];
      nodes.forEach((node) => {
        const r = node.getBoundingClientRect();
        if (r.right >= box.x1 && r.left <= box.x2 && r.bottom >= box.y1 && r.top <= box.y2) {
          const p = node.getAttribute('data-entry-path');
          if (p) hits.push(p);
        }
      });
      onSelectPaths(hits, hits[0] ?? null);
    };
    const onUp = () => {
      setMarquee(null);
      window.removeEventListener('mousemove', onMove);
      window.removeEventListener('mouseup', onUp);
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
  };

  // 1. Missing Folder Recovery Banner
  if (pane.isMissingFolder) {
    const missingPath = pane.location.type === 'Folder' ? pane.location.path : '';
    const par = missingPath.replace(/[\\]+$/, '').replace(/[\\/][^\\/]+$/, '');
    return (
      <div style={{ flex: 1, display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center', gap: 12, padding: 24 }}>
        <AlertTriangle size={40} color="var(--warning)" />
        <div style={{ fontSize: 18, fontWeight: 600 }}>This folder is no longer available</div>
        <div style={{ color: 'var(--text-secondary)', fontSize: 13 }}>{missingPath}</div>
        {pane.error && <div style={{ color: 'var(--danger)', fontSize: 12 }}>{pane.error}</div>}
        <div style={{ display: 'flex', gap: 10, marginTop: 8 }}>
          {par && par !== missingPath && (
            <button className="btn-secondary" onClick={() => onRecoverNavigate({ type: 'Folder', path: par })}>Open parent folder</button>
          )}
          <button className="btn-primary" onClick={onRecoverBrowse}>Choose another folder...</button>
          <button className="btn-secondary" onClick={() => onRecoverNavigate({ type: 'Home' })}>Go Home</button>
          {canRemoveTab && (
            <button className="btn-secondary" onClick={onRecoverRemoveTab}>Remove tab</button>
          )}
        </div>
      </div>
    );
  }

  // 2. Non-missing Error
  if (pane.error) {
    return (
      <div
        className="empty-fill-zone"
        style={{ flexDirection: 'column', gap: 8 }}
        onContextMenu={(e) => {
          e.preventDefault();
          onBackgroundContextMenu(e.clientX, e.clientY, currentDir);
        }}
      >
        <div style={{ fontSize: 16, fontWeight: 600, color: 'var(--text-primary)' }}>Location unavailable</div>
        <div style={{ color: 'var(--danger)', fontSize: 13 }}>{pane.error}</div>
      </div>
    );
  }

  // 3. Miller Columns (Tree/Column View) — Full multi-column click/empty/context/drag-drop support!
  if (layout === 'Columns') {
    const cols = pane.millerColumns;
    return (
      <div className="miller-container" ref={containerRef} onClick={onActivatePane}>
        {cols.map((col, cIdx) => {
          const isActiveCol = pane.activeColumnPath?.toLowerCase() === col.folder.toLowerCase();
          return (
            <div
              key={`${cIdx}-${col.folder}`}
              className={`miller-col ${isActiveCol ? 'active-col' : ''}`}
              onClick={() => onFocusColumn(col.folder, false)}
            >
              {col.entries.map((entry) => {
                const isSel = pane.selected.includes(entry.path) || col.selectedChild === entry.path;
                const isCut = cutPaths.includes(entry.path);
                const isInline = pane.inlineRename?.path === entry.path;
                const isDir = isDirEntry(entry);
                return (
                  <div
                    key={entry.path}
                    data-entry-path={entry.path}
                    draggable={!isInline}
                    onDragStart={(e) => startDrag(e, entry)}
                    onDragEnd={clearDragPaths}
                    onDragOver={(e) => {
                      if (isDir) {
                        e.preventDefault();
                        e.stopPropagation();
                        setDropHoverPath(entry.path);
                      }
                    }}
                    onDragLeave={() => setDropHoverPath(null)}
                    onDrop={(e) => {
                      if (!isDir) return;
                      e.preventDefault();
                      e.stopPropagation();
                      setDropHoverPath(null);
                      const srcs = extractDragPaths(e);
                      clearDragPaths();
                      if (srcs.length) onDropFilesIntoPath(srcs, entry.path, !e.ctrlKey);
                    }}
                    className={`details-row ${isSel ? 'selected' : ''} ${isCut ? 'cut' : ''} ${dropHoverPath === entry.path ? 'drop-hover' : ''}`}
                    style={{ height: 28, margin: '1px 2px', padding: '0 8px', justifyContent: 'space-between' }}
                    onClick={(e) => {
                      e.stopPropagation();
                      onActivatePane();
                      onFocusColumn(col.folder, false);
                      if (e.ctrlKey || e.metaKey) {
                        const next = pane.selected.includes(entry.path)
                          ? pane.selected.filter((p) => p !== entry.path)
                          : [...pane.selected, entry.path];
                        onSelectPaths(next, entry.path);
                      } else {
                        onMillerClick(cIdx, entry);
                      }
                    }}
                    onDoubleClick={(e) => {
                      e.stopPropagation();
                      onOpenEntry(entry);
                    }}
                    onContextMenu={(e) => handleEntryContextMenu(e, entry, col.folder)}
                  >
                    <div style={{ display: 'flex', alignItems: 'center', gap: 7, minWidth: 0, flex: 1 }}>
                      {showCb && (
                        <div
                          className={`row-cb ${isSel ? 'checked' : ''}`}
                          onClick={(e) => {
                            e.stopPropagation();
                            const next = pane.selected.includes(entry.path)
                              ? pane.selected.filter((p) => p !== entry.path)
                              : [...pane.selected, entry.path];
                            onSelectPaths(next, entry.path);
                          }}
                        >
                          {isSel && <Check size={11} strokeWidth={2.5} />}
                        </div>
                      )}
                      <ShellIcon path={entry.path} size={16} isDir={isDir} />
                      {isInline ? renderInlineInput(entry) : (
                        <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap', fontSize: 12.5 }}>
                          {displayEntryName(entry, showExt)}
                        </span>
                      )}
                    </div>
                    {isDir && <ChevronRight size={13} color="var(--text-tertiary)" style={{ flexShrink: 0 }} />}
                  </div>
                );
              })}

              {/* Full-height empty zone inside EVERY column — handles click focus, drop-into-column, & right-click menu! */}
              <div
                className={`miller-empty-zone ${dropHoverPath === `col:${col.folder}` ? 'drop-hover' : ''}`}
                onClick={(e) => {
                  e.stopPropagation();
                  onActivatePane();
                  onFocusColumn(col.folder, true);
                }}
                onContextMenu={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  onActivatePane();
                  onFocusColumn(col.folder, true);
                  onBackgroundContextMenu(e.clientX, e.clientY, col.folder);
                }}
                onDragOver={(e) => {
                  e.preventDefault();
                  setDropHoverPath(`col:${col.folder}`);
                }}
                onDragLeave={() => setDropHoverPath(null)}
                onDrop={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  setDropHoverPath(null);
                  const srcs = extractDragPaths(e);
                  clearDragPaths();
                  if (srcs.length) onDropFilesIntoPath(srcs, col.folder, !e.ctrlKey);
                }}
              />
            </div>
          );
        })}
      </div>
    );
  }

  // Search header bar
  const searchHeader = pane.location.type === 'Search' && (
    <div style={{ display: 'flex', alignItems: 'center', gap: 10, padding: '8px 14px', borderBottom: '1px solid var(--divider)' }}>
      <Search size={15} color="var(--accent)" />
      <span style={{ fontWeight: 500 }}>Search results for "{pane.location.query}" in {pane.location.root}</span>
      {pane.isLoading && (
        <>
          <span style={{ fontSize: 12, color: 'var(--text-secondary)' }}>Searching...</span>
          <button className="btn-secondary" style={{ height: 24, minWidth: 60 }} onClick={onCancelSearch}>Stop</button>
        </>
      )}
    </div>
  );

  if (pane.isLoading && pane.entries.length === 0) {
    return (
      <div style={{ flex: 1, display: 'flex', flexDirection: 'column' }}>
        {searchHeader}
        <div className="empty-fill-zone">Loading...</div>
      </div>
    );
  }

  if (pane.entries.length === 0) {
    return (
      <div
        style={{ flex: 1, display: 'flex', flexDirection: 'column' }}
        onContextMenu={(e) => {
          e.preventDefault();
          onActivatePane();
          onBackgroundContextMenu(e.clientX, e.clientY, currentDir);
        }}
      >
        {searchHeader}
        <div className="empty-fill-zone">
          {pane.location.type === 'Search' ? 'No items match your search' : 'This folder is empty'}
        </div>
      </div>
    );
  }

  const rowH = pane.pref.view_size === 'Compact' ? 25 : pane.pref.view_size === 'Large' ? 38 : pane.pref.view_size === 'ExtraLarge' ? 46 : 30;
  const tileW = pane.pref.view_size === 'Compact' ? 92 : pane.pref.view_size === 'Large' ? 148 : pane.pref.view_size === 'ExtraLarge' ? 196 : 112;

  const cw = pane.colWidths;
  const startColResize = (e: React.MouseEvent, field: keyof SavedColWidths, minW: number) => {
    e.stopPropagation();
    e.preventDefault();
    const startX = e.clientX;
    const orig = cw[field];
    const onMove = (mv: MouseEvent) => {
      onResizeColumns({ ...cw, [field]: Math.max(minW, Math.min(680, orig + (mv.clientX - startX))) });
    };
    const onUp = () => {
      window.removeEventListener('mousemove', onMove);
      window.removeEventListener('mouseup', onUp);
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
  };

  const commitInline = (entry: FileEntry) => {
    if (renameCommittedRef.current) return;
    renameCommittedRef.current = true;
    const trimmed = renameText.trim();
    if (!trimmed || trimmed === entry.name) {
      onCancelInlineRename();
      return;
    }
    onCommitInlineRename(entry.path, trimmed);
  };

  const renderInlineInput = (entry: FileEntry) => (
    <input
      ref={renameInputRef}
      autoFocus
      value={renameText}
      onChange={(e) => setRenameText(e.target.value)}
      onMouseDown={(e) => e.stopPropagation()}
      onPointerDown={(e) => e.stopPropagation()}
      onClick={(e) => e.stopPropagation()}
      onDoubleClick={(e) => e.stopPropagation()}
      onDragStart={(e) => { e.preventDefault(); e.stopPropagation(); }}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === 'Enter') {
          e.preventDefault();
          commitInline(entry);
        } else if (e.key === 'Escape') {
          e.preventDefault();
          renameCommittedRef.current = true;
          onCancelInlineRename();
        }
      }}
      onBlur={() => {
        if (renameCommittedRef.current) return;
        if (Date.now() - renameMountedAtRef.current < 160) {
          setTimeout(() => renameInputRef.current?.focus(), 0);
          return;
        }
        commitInline(entry);
      }}
      style={{
        width: '100%',
        fontSize: 12.5,
        padding: '1px 5px',
        border: '1px solid var(--accent)',
        borderRadius: 4,
        background: 'var(--surface-bg)',
        color: 'var(--text-primary)',
        outline: 'none',
      }}
    />
  );

  const renderTileCard = (entry: FileEntry, cardW: number, imgSz: number) => {
    const isSel = pane.selected.includes(entry.path);
    const isCut = cutPaths.includes(entry.path);
    const isDir = isDirEntry(entry);
    const isInline = pane.inlineRename?.path === entry.path;
    return (
      <div
        key={entry.path}
        data-entry-path={entry.path}
        draggable={!isInline}
        onDragStart={(e) => startDrag(e, entry)}
        onDragEnd={clearDragPaths}
        onDragOver={(e) => {
          if (isDir) {
            e.preventDefault();
            e.stopPropagation();
            setDropHoverPath(entry.path);
          }
        }}
        onDragLeave={() => setDropHoverPath(null)}
        onDrop={(e) => {
          if (!isDir) return;
          e.preventDefault();
          e.stopPropagation();
          setDropHoverPath(null);
          const srcs = extractDragPaths(e);
          clearDragPaths();
          if (srcs.length) onDropFilesIntoPath(srcs, entry.path, !e.ctrlKey);
        }}
        className={`grid-tile ${isSel ? 'selected' : ''} ${isCut ? 'cut' : ''} ${dropHoverPath === entry.path ? 'drop-hover' : ''}`}
        style={{ width: cardW }}
        onClick={(e) => handleEntryClick(e, entry)}
        onDoubleClick={(e) => { e.stopPropagation(); onOpenEntry(entry); }}
        onContextMenu={(e) => handleEntryContextMenu(e, entry)}
      >
        {showCb && (
          <div
            className={`tile-cb ${isSel ? 'checked' : ''}`}
            onClick={(e) => handleEntryClick(e, entry, true)}
          >
            {isSel && <Check size={12} strokeWidth={2.8} />}
          </div>
        )}
        <ShellIcon path={entry.path} size={imgSz} isDir={isDir} />
        {isInline ? renderInlineInput(entry) : (
          <div className="tile-label" style={{ opacity: entry.attributes.hidden ? 0.65 : 1 }}>
            {displayEntryName(entry, showExt)}
          </div>
        )}
      </div>
    );
  };

  return (
    <div
      ref={containerRef}
      className="view-scroll"
      onMouseDown={handleMarqueeStart}
      onDragOver={(e) => {
        if (currentDir && hasActiveDrag(e)) e.preventDefault();
      }}
      onDrop={(e) => {
        if (!currentDir) return;
        e.preventDefault();
        const srcs = extractDragPaths(e);
        clearDragPaths();
        if (srcs.length) onDropFilesIntoPath(srcs, currentDir, !e.ctrlKey);
      }}
      onContextMenu={(e) => {
        if (e.target === e.currentTarget || (e.target as HTMLElement).classList.contains('empty-fill-zone')) {
          e.preventDefault();
          onActivatePane();
          onBackgroundContextMenu(e.clientX, e.clientY, currentDir);
        }
      }}
    >
      {searchHeader}

      {layout === 'Details' && (
        <>
          <div className="details-header">
            <div className="col-hdr" style={{ width: cw.name }} onClick={() => onColumnHeaderSort('Name')}>
              <span>Name {pane.pref.sort_option === 'Name' ? (pane.pref.sort_direction === 'Ascending' ? '▲' : '▼') : ''}</span>
              <div className="col-resizer" onMouseDown={(e) => startColResize(e, 'name', 140)} />
            </div>
            {settings.layout.show_file_tag_col && (
              <div className="col-hdr" style={{ width: cw.tags }} onClick={() => onColumnHeaderSort('FileTag')}>
                <span>Tags</span>
                <div className="col-resizer" onMouseDown={(e) => startColResize(e, 'tags', 60)} />
              </div>
            )}
            {pane.gitState && settings.layout.show_git_status_col && (
              <div className="col-hdr" style={{ width: cw.git }}>
                <span>Git</span>
                <div className="col-resizer" onMouseDown={(e) => startColResize(e, 'git', 50)} />
              </div>
            )}
            {settings.layout.show_date_modified_col && (
              <div className="col-hdr" style={{ width: cw.date_modified }} onClick={() => onColumnHeaderSort('DateModified')}>
                <span>Date modified {pane.pref.sort_option === 'DateModified' ? (pane.pref.sort_direction === 'Ascending' ? '▲' : '▼') : ''}</span>
                <div className="col-resizer" onMouseDown={(e) => startColResize(e, 'date_modified', 100)} />
              </div>
            )}
            {settings.layout.show_type_col && (
              <div className="col-hdr" style={{ width: cw.file_type }} onClick={() => onColumnHeaderSort('FileType')}>
                <span>Type {pane.pref.sort_option === 'FileType' ? (pane.pref.sort_direction === 'Ascending' ? '▲' : '▼') : ''}</span>
                <div className="col-resizer" onMouseDown={(e) => startColResize(e, 'file_type', 80)} />
              </div>
            )}
            {settings.layout.show_size_col && (
              <div className="col-hdr" style={{ width: cw.size }} onClick={() => onColumnHeaderSort('Size')}>
                <span>Size {pane.pref.sort_option === 'Size' ? (pane.pref.sort_direction === 'Ascending' ? '▲' : '▼') : ''}</span>
                <div className="col-resizer" onMouseDown={(e) => startColResize(e, 'size', 60)} />
              </div>
            )}
            {pane.location.type === 'RecycleBin' && (
              <>
                <div className="col-hdr" style={{ width: 200 }}><span>Original location</span></div>
                <div className="col-hdr" style={{ width: 145 }}><span>Date deleted</span></div>
              </>
            )}
            {pane.location.type === 'Search' && (
              <div className="col-hdr" style={{ flex: 1 }}><span>Folder</span></div>
            )}
          </div>

          {pane.entries.map((entry) => {
            const isSel = pane.selected.includes(entry.path);
            const isCut = cutPaths.includes(entry.path);
            const isDir = isDirEntry(entry);
            const isInline = pane.inlineRename?.path === entry.path;
            return (
              <div
                key={entry.path}
                data-entry-path={entry.path}
                draggable={!isInline}
                onDragStart={(e) => startDrag(e, entry)}
                onDragEnd={clearDragPaths}
                onDragOver={(e) => { if (isDir) { e.preventDefault(); e.stopPropagation(); setDropHoverPath(entry.path); } }}
                onDragLeave={() => setDropHoverPath(null)}
                onDrop={(e) => {
                  if (!isDir) return;
                  e.preventDefault();
                  e.stopPropagation();
                  setDropHoverPath(null);
                  const srcs = extractDragPaths(e);
                  clearDragPaths();
                  if (srcs.length) onDropFilesIntoPath(srcs, entry.path, !e.ctrlKey);
                }}
                className={`details-row ${isSel ? 'selected' : ''} ${isCut ? 'cut' : ''} ${dropHoverPath === entry.path ? 'drop-hover' : ''}`}
                style={{ height: rowH }}
                onClick={(e) => handleEntryClick(e, entry)}
                onDoubleClick={(e) => { e.stopPropagation(); onOpenEntry(entry); }}
                onContextMenu={(e) => handleEntryContextMenu(e, entry)}
              >
                <div style={{ width: cw.name, display: 'flex', alignItems: 'center', gap: 8, paddingRight: 8, flexShrink: 0, overflow: 'hidden' }}>
                  {showCb && (
                    <div className={`row-cb ${isSel ? 'checked' : ''}`} onClick={(e) => handleEntryClick(e, entry, true)}>
                      {isSel && <Check size={11} strokeWidth={2.5} />}
                    </div>
                  )}
                  <ShellIcon path={entry.path} size={18} isDir={isDir} />
                  {isInline ? renderInlineInput(entry) : (
                    <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap', opacity: entry.attributes.hidden ? 0.65 : 1 }}>
                      {displayEntryName(entry, showExt)}
                    </span>
                  )}
                </div>
                {settings.layout.show_file_tag_col && (
                  <div style={{ width: cw.tags, display: 'flex', gap: 4, alignItems: 'center', paddingLeft: 6, flexShrink: 0 }}>
                    {entry.tags.map((uid) => {
                      const def = settings.file_tags.find((t) => t.uid === uid);
                      return def ? <span key={uid} title={def.name} style={{ width: 9, height: 9, borderRadius: '50%', background: def.color_hex }} /> : null;
                    })}
                  </div>
                )}
                {pane.gitState && settings.layout.show_git_status_col && (
                  <div style={{ width: cw.git, paddingLeft: 6, fontSize: 12, flexShrink: 0, color: entry.git.status === 'Modified' ? 'var(--warning)' : entry.git.status === 'Untracked' || entry.git.status === 'Added' ? 'var(--success)' : 'var(--text-secondary)' }}>
                    {entry.git.status === 'Modified' ? 'M' : entry.git.status === 'Added' ? 'A' : entry.git.status === 'Untracked' ? '?' : entry.git.status === 'Deleted' ? 'D' : ''}
                  </div>
                )}
                {settings.layout.show_date_modified_col && (
                  <div style={{ width: cw.date_modified, paddingLeft: 6, fontSize: 12, color: 'var(--text-secondary)', flexShrink: 0, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                    {formatDateTime(entry.modified, settings.general.date_time_format)}
                  </div>
                )}
                {settings.layout.show_type_col && (
                  <div style={{ width: cw.file_type, paddingLeft: 6, fontSize: 12, color: 'var(--text-secondary)', flexShrink: 0, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                    {entry.type_name}
                  </div>
                )}
                {settings.layout.show_size_col && (
                  <div style={{ width: cw.size, paddingLeft: 6, fontSize: 12, color: 'var(--text-secondary)', flexShrink: 0 }}>
                    {formatSize(entry.size_bytes, settings.folders.size_unit_format)}
                  </div>
                )}
                {pane.location.type === 'RecycleBin' && (
                  <>
                    <div style={{ width: 200, paddingLeft: 6, fontSize: 12, color: 'var(--text-secondary)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{entry.original_folder}</div>
                    <div style={{ width: 145, paddingLeft: 6, fontSize: 12, color: 'var(--text-secondary)' }}>{formatDateTime(entry.deleted_at, settings.general.date_time_format)}</div>
                  </>
                )}
                {pane.location.type === 'Search' && (
                  <div style={{ flex: 1, paddingLeft: 6, fontSize: 12, color: 'var(--text-secondary)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                    {entry.path.replace(/[\\/][^\\/]+$/, '')}
                  </div>
                )}
              </div>
            );
          })}
        </>
      )}

      {layout === 'List' && (
        <div style={{ padding: 6 }}>
          {groupEntries(pane.entries, pane.pref.group_option, (u) => settings.file_tags.find((t) => t.uid === u)?.name ?? u).map((grp) => (
            <div key={grp.title || 'all'} style={{ marginBottom: 8 }}>
              {grp.title && <div style={{ fontWeight: 600, padding: '6px 10px', fontSize: 13 }}>{grp.title} ({grp.items.length})</div>}
              {grp.items.map((entry) => {
                const isSel = pane.selected.includes(entry.path);
                const isCut = cutPaths.includes(entry.path);
                const isDir = isDirEntry(entry);
                const isInline = pane.inlineRename?.path === entry.path;
                return (
                  <div
                    key={entry.path}
                    data-entry-path={entry.path}
                    draggable={!isInline}
                    onDragStart={(e) => startDrag(e, entry)}
                    onDragEnd={clearDragPaths}
                    onDragOver={(e) => { if (isDir) { e.preventDefault(); e.stopPropagation(); setDropHoverPath(entry.path); } }}
                    onDragLeave={() => setDropHoverPath(null)}
                    onDrop={(e) => {
                      if (!isDir) return;
                      e.preventDefault();
                      e.stopPropagation();
                      setDropHoverPath(null);
                      const srcs = extractDragPaths(e);
                      clearDragPaths();
                      if (srcs.length) onDropFilesIntoPath(srcs, entry.path, !e.ctrlKey);
                    }}
                    className={`details-row list-row ${isSel ? 'selected' : ''} ${isCut ? 'cut' : ''} ${dropHoverPath === entry.path ? 'drop-hover' : ''}`}
                    style={{ height: rowH, gap: 8, paddingLeft: 12 }}
                    onClick={(e) => handleEntryClick(e, entry)}
                    onDoubleClick={(e) => { e.stopPropagation(); onOpenEntry(entry); }}
                    onContextMenu={(e) => handleEntryContextMenu(e, entry)}
                  >
                    {showCb && (
                      <div className={`row-cb ${isSel ? 'checked' : ''}`} onClick={(e) => handleEntryClick(e, entry, true)}>
                        {isSel && <Check size={11} strokeWidth={2.5} />}
                      </div>
                    )}
                    <ShellIcon path={entry.path} size={18} isDir={isDir} />
                    {isInline ? renderInlineInput(entry) : (
                      <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                        {displayEntryName(entry, showExt)}
                      </span>
                    )}
                  </div>
                );
              })}
            </div>
          ))}
        </div>
      )}

      {layout === 'Grid' && (
        <div className="files-grid-wrap" style={{ gridTemplateColumns: `repeat(auto-fill, minmax(${tileW}px, 1fr))` }}>
          {pane.entries.map((entry) => renderTileCard(entry, tileW, Math.min(86, tileW - 30)))}
        </div>
      )}

      {layout === 'Cards' && (
        <div className="files-grid-wrap" style={{ gridTemplateColumns: 'repeat(auto-fill, minmax(260px, 1fr))' }}>
          {pane.entries.map((entry) => {
            const isSel = pane.selected.includes(entry.path);
            const isCut = cutPaths.includes(entry.path);
            const isDir = isDirEntry(entry);
            const isInline = pane.inlineRename?.path === entry.path;
            return (
              <div
                key={entry.path}
                data-entry-path={entry.path}
                draggable={!isInline}
                onDragStart={(e) => startDrag(e, entry)}
                onDragEnd={clearDragPaths}
                onDragOver={(e) => { if (isDir) { e.preventDefault(); e.stopPropagation(); setDropHoverPath(entry.path); } }}
                onDragLeave={() => setDropHoverPath(null)}
                onDrop={(e) => {
                  if (!isDir) return;
                  e.preventDefault();
                  e.stopPropagation();
                  setDropHoverPath(null);
                  const srcs = extractDragPaths(e);
                  clearDragPaths();
                  if (srcs.length) onDropFilesIntoPath(srcs, entry.path, !e.ctrlKey);
                }}
                className={`drive-card ${isSel ? 'selected' : ''} ${isCut ? 'cut' : ''} ${dropHoverPath === entry.path ? 'drop-hover' : ''}`}
                style={{
                  borderColor: isSel ? 'var(--accent)' : 'var(--border)',
                  background: isSel ? 'var(--selected-bg)' : 'var(--card-bg)',
                  borderWidth: isSel ? 1.5 : 1,
                }}
                onClick={(e) => handleEntryClick(e, entry)}
                onDoubleClick={(e) => { e.stopPropagation(); onOpenEntry(entry); }}
                onContextMenu={(e) => handleEntryContextMenu(e, entry)}
              >
                <ShellIcon path={entry.path} size={36} isDir={isDir} />
                <div style={{ flex: 1, minWidth: 0 }}>
                  {isInline ? renderInlineInput(entry) : (
                    <div style={{ fontWeight: 500, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                      {displayEntryName(entry, showExt)}
                    </div>
                  )}
                  <div style={{ fontSize: 11.5, color: 'var(--text-secondary)' }}>
                    {entry.type_name}{entry.size_bytes !== null ? ` · ${formatSize(entry.size_bytes, settings.folders.size_unit_format)}` : ''}
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      )}

      {layout === 'Gallery' && (
        <div style={{ padding: 14 }}>
          {groupEntries(pane.entries, 'DateModified', (u) => settings.file_tags.find((t) => t.uid === u)?.name ?? u).map((grp) => (
            <div key={grp.title || 'all'} style={{ marginBottom: 18 }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: 10, marginBottom: 8 }}>
                <span style={{ fontWeight: 600, fontSize: 14 }}>{grp.title} ({grp.items.length})</span>
                <button
                  className="btn-secondary"
                  style={{ height: 24, minWidth: 80, fontSize: 11.5, padding: '0 8px' }}
                  onClick={() => onSelectPaths(grp.items.map((x) => x.path), grp.items[0]?.path ?? null)}
                >
                  Select group
                </button>
              </div>
              <div className="files-grid-wrap" style={{ padding: 0, gridTemplateColumns: `repeat(auto-fill, minmax(${Math.max(145, Math.round(tileW * 1.25))}px, 1fr))` }}>
                {grp.items.map((entry) => renderTileCard(entry, Math.max(145, Math.round(tileW * 1.25)), 112))}
              </div>
            </div>
          ))}
        </div>
      )}

      <div
        className="empty-fill-zone"
        onMouseDown={handleMarqueeStart}
        onContextMenu={(e) => {
          e.preventDefault();
          e.stopPropagation();
          onActivatePane();
          onBackgroundContextMenu(e.clientX, e.clientY, currentDir);
        }}
      />

      {marquee && (
        <div
          className="marquee-box"
          style={{
            left: marquee.x1,
            top: marquee.y1,
            width: marquee.x2 - marquee.x1,
            height: marquee.y2 - marquee.y1,
          }}
        />
      )}
    </div>
  );
};
