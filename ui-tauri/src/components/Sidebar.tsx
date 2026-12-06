import React, { useState } from 'react';
import {
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  Cloud,
  HardDrive,
  Pin,
  Settings,
  Tag,
  Terminal,
  Trash2,
} from 'lucide-react';
import { clearDragPaths, extractDragPaths, hasActiveDrag } from '../drag';
import {
  AppSettings,
  CloudDriveInfo,
  DriveInfo,
  LibraryInfo,
  PaneLocation,
  PinnedFolder,
  WslDistroInfo,
  formatSize,
} from '../types';
import type { HomeCtxTarget } from './HomePage';
import { ShellIcon, WinHomeSvg } from './ShellIcon';

interface Props {
  settings: AppSettings;
  curLocation: PaneLocation;
  quickAccess: PinnedFolder[];
  drives: DriveInfo[];
  cloudDrives: CloudDriveInfo[];
  wslDistros: WslDistroInfo[];
  libraries: LibraryInfo[];
  recycleBinCount: number;
  onNavigate: (loc: PaneLocation) => void;
  onSidebarContextMenu: (target: HomeCtxTarget) => void;
  onResizeWidth: (w: number, commit: boolean) => void;
  onToggleCompact: () => void;
  onDropFilesIntoPath: (sources: string[], dest: string, isMove: boolean) => void;
}

export const Sidebar: React.FC<Props> = ({
  settings,
  curLocation,
  quickAccess,
  drives,
  cloudDrives,
  wslDistros,
  libraries,
  recycleBinCount,
  onNavigate,
  onSidebarContextMenu,
  onResizeWidth,
  onToggleCompact,
  onDropFilesIntoPath,
}) => {
  const [openSec, setOpenSec] = useState({ pinned: true, libs: false, drives: true, cloud: true, wsl: true, tags: true });
  const [draggingSplit, setDraggingSplit] = useState(false);
  const [dropHover, setDropHover] = useState<string | null>(null);

  if (!settings.appearance.is_sidebar_open || settings.appearance.sidebar_mode === 'Hidden') {
    return null;
  }

  const unpinned = new Set((settings.general.unpinned_default_paths ?? []).map((p) => p.toLowerCase()));
  const visibleDefaults = quickAccess.filter((q) => !unpinned.has(q.path.toLowerCase()));
  const customPins = settings.general.pinned_folders.filter(
    (p) => !visibleDefaults.some((d) => d.path.toLowerCase() === p.path.toLowerCase())
  );
  const allPinned = [...visibleDefaults, ...customPins];

  const isLocActive = (loc: PaneLocation) => {
    if (curLocation.type !== loc.type) return false;
    if (loc.type === 'Folder' && curLocation.type === 'Folder') {
      return loc.path.toLowerCase() === curLocation.path.toLowerCase();
    }
    if (loc.type === 'Tag' && curLocation.type === 'Tag') {
      return loc.uid === curLocation.uid;
    }
    return true;
  };

  if (settings.appearance.sidebar_mode === 'Compact') {
    return (
      <div className="sidebar" style={{ width: 52, alignItems: 'center', gap: 4 }}>
        <button className="icon-btn" title="Expand sidebar" onClick={onToggleCompact}>
          <ChevronRight size={15} />
        </button>
        <div className="menu-divider" style={{ width: '80%' }} />
        <button className={`icon-btn ${isLocActive({ type: 'Home' }) ? 'active' : ''}`} title="Home" onClick={() => onNavigate({ type: 'Home' })}>
          <WinHomeSvg size={16} />
        </button>
        <button className={`icon-btn ${isLocActive({ type: 'RecycleBin' }) ? 'active' : ''}`} title="Recycle Bin" onClick={() => onNavigate({ type: 'RecycleBin' })}>
          <Trash2 size={15} />
        </button>
        {allPinned.map((qa) => (
          <button key={qa.path} className="icon-btn" title={qa.name} onClick={() => onNavigate({ type: 'Folder', path: qa.path })}>
            <ShellIcon path={qa.path} size={17} isDir />
          </button>
        ))}
        {drives.map((d) => (
          <button key={d.path} className="icon-btn" title={d.name} onClick={() => onNavigate({ type: 'Folder', path: d.path })}>
            <ShellIcon path={d.path} size={17} isDir />
          </button>
        ))}
        <div style={{ flex: 1 }} />
        <button className={`icon-btn ${isLocActive({ type: 'Settings' }) ? 'active' : ''}`} title="Settings" onClick={() => onNavigate({ type: 'Settings' })}>
          <Settings size={15} />
        </button>
      </div>
    );
  }

  const startResize = (e: React.MouseEvent) => {
    e.preventDefault();
    const startX = e.clientX;
    const startW = settings.appearance.sidebar_width;
    setDraggingSplit(true);
    let latestW = startW;

    const onMove = (ev: MouseEvent) => {
      latestW = Math.min(420, Math.max(165, startW + (ev.clientX - startX)));
      onResizeWidth(latestW, false);
    };
    const onUp = () => {
      setDraggingSplit(false);
      onResizeWidth(latestW, true);
      window.removeEventListener('mousemove', onMove);
      window.removeEventListener('mouseup', onUp);
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
  };

  return (
    <>
      <div className="sidebar" style={{ width: Math.min(420, Math.max(165, settings.appearance.sidebar_width)) }}>
        <div className="sidebar-scroll">
          <button
            className={`sidebar-row ${isLocActive({ type: 'Home' }) ? 'active' : ''}`}
            onClick={() => onNavigate({ type: 'Home' })}
          >
            <WinHomeSvg size={16} />
            <span>Home</span>
          </button>

          {settings.general.show_pinned_section && (
            <>
              <button className="sidebar-section-btn" onClick={() => setOpenSec((s) => ({ ...s, pinned: !s.pinned }))}>
                {openSec.pinned ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
                <Pin size={13} color="var(--accent)" />
                <span>Pinned</span>
              </button>
              {openSec.pinned && (
                <div>
                  {allPinned.map((qa) => {
                    const loc: PaneLocation = { type: 'Folder', path: qa.path };
                    return (
                      <button
                        key={qa.path}
                        className={`sidebar-row ${isLocActive(loc) ? 'active' : ''} ${dropHover === qa.path ? 'drop-target' : ''}`}
                        style={{ paddingLeft: 20 }}
                        onClick={() => onNavigate(loc)}
                        onContextMenu={(e) => {
                          e.preventDefault();
                          e.stopPropagation();
                          onSidebarContextMenu({ kind: 'qa', path: qa.path, name: qa.name, x: e.clientX, y: e.clientY });
                        }}
                        onDragOver={(e) => {
                          if (hasActiveDrag(e)) {
                            e.preventDefault();
                            setDropHover(qa.path);
                          }
                        }}
                        onDragLeave={() => setDropHover(null)}
                        onDrop={(e) => {
                          e.preventDefault();
                          e.stopPropagation();
                          setDropHover(null);
                          const srcs = extractDragPaths(e);
                          clearDragPaths();
                          if (srcs.length) onDropFilesIntoPath(srcs, qa.path, !e.ctrlKey);
                        }}
                      >
                        <ShellIcon path={qa.path} size={16} isDir />
                        <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{qa.name}</span>
                      </button>
                    );
                  })}
                  <button
                    className={`sidebar-row ${isLocActive({ type: 'RecycleBin' }) ? 'active' : ''}`}
                    style={{ paddingLeft: 20 }}
                    onClick={() => onNavigate({ type: 'RecycleBin' })}
                  >
                    <Trash2 size={15} color="var(--accent)" />
                    <span>{recycleBinCount > 0 ? `Recycle Bin (${recycleBinCount})` : 'Recycle Bin'}</span>
                  </button>
                </div>
              )}
            </>
          )}

          {settings.general.show_library_section && libraries.length > 0 && (
            <>
              <button className="sidebar-section-btn" onClick={() => setOpenSec((s) => ({ ...s, libs: !s.libs }))}>
                {openSec.libs ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
                <span>Libraries</span>
              </button>
              {openSec.libs && libraries.map((lib) => lib.folders[0] && (
                <button
                  key={lib.path}
                  className="sidebar-row"
                  style={{ paddingLeft: 20 }}
                  onClick={() => onNavigate({ type: 'Folder', path: lib.folders[0] })}
                >
                  <ShellIcon path={lib.folders[0]} size={16} isDir />
                  <span>{lib.name}</span>
                </button>
              ))}
            </>
          )}

          {settings.general.show_drives_section && (
            <>
              <button className="sidebar-section-btn" onClick={() => setOpenSec((s) => ({ ...s, drives: !s.drives }))}>
                {openSec.drives ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
                <HardDrive size={13} />
                <span>Drives</span>
              </button>
              {openSec.drives && drives.map((drv) => {
                const loc: PaneLocation = { type: 'Folder', path: drv.path };
                const tip = drv.total_bytes > 0
                  ? `${formatSize(drv.free_bytes, settings.folders.size_unit_format)} free of ${formatSize(drv.total_bytes, settings.folders.size_unit_format)}`
                  : drv.path;
                return (
                  <button
                    key={drv.path}
                    title={tip}
                    className={`sidebar-row ${isLocActive(loc) ? 'active' : ''} ${dropHover === drv.path ? 'drop-target' : ''}`}
                    style={{ paddingLeft: 20 }}
                    onClick={() => onNavigate(loc)}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      onSidebarContextMenu({
                        kind: 'drive',
                        path: drv.path,
                        name: drv.name,
                        removable: drv.kind === 'Removable',
                        x: e.clientX,
                        y: e.clientY,
                      });
                    }}
                    onDragOver={(e) => {
                      if (hasActiveDrag(e)) {
                        e.preventDefault();
                        setDropHover(drv.path);
                      }
                    }}
                    onDragLeave={() => setDropHover(null)}
                    onDrop={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      setDropHover(null);
                      const srcs = extractDragPaths(e);
                      clearDragPaths();
                      if (srcs.length) onDropFilesIntoPath(srcs, drv.path, !e.ctrlKey);
                    }}
                  >
                    <ShellIcon path={drv.path} size={16} isDir />
                    <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{drv.name}</span>
                  </button>
                );
              })}
            </>
          )}

          {settings.general.show_cloud_section && cloudDrives.length > 0 && (
            <>
              <button className="sidebar-section-btn" onClick={() => setOpenSec((s) => ({ ...s, cloud: !s.cloud }))}>
                {openSec.cloud ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
                <Cloud size={13} color="var(--accent)" />
                <span>Cloud Drives</span>
              </button>
              {openSec.cloud && cloudDrives.map((cd) => (
                <button key={cd.path} className="sidebar-row" style={{ paddingLeft: 20 }} onClick={() => onNavigate({ type: 'Folder', path: cd.path })}>
                  <Cloud size={15} color="var(--accent)" />
                  <span>{cd.account_name}</span>
                </button>
              ))}
            </>
          )}

          {settings.general.show_wsl_section && wslDistros.length > 0 && (
            <>
              <button className="sidebar-section-btn" onClick={() => setOpenSec((s) => ({ ...s, wsl: !s.wsl }))}>
                {openSec.wsl ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
                <Terminal size={13} />
                <span>Linux (WSL)</span>
              </button>
              {openSec.wsl && wslDistros.map((w) => (
                <button key={w.path} className="sidebar-row" style={{ paddingLeft: 20 }} onClick={() => onNavigate({ type: 'Folder', path: w.path })}>
                  <Terminal size={15} />
                  <span>{w.name}</span>
                </button>
              ))}
            </>
          )}

          {settings.general.show_file_tags_section && settings.file_tags.length > 0 && (
            <>
              <button className="sidebar-section-btn" onClick={() => setOpenSec((s) => ({ ...s, tags: !s.tags }))}>
                {openSec.tags ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
                <Tag size={13} color="#e8a826" />
                <span>Tags</span>
              </button>
              {openSec.tags && settings.file_tags.map((t) => {
                const count = settings.tagged_files_index[t.uid]?.length ?? 0;
                const loc: PaneLocation = { type: 'Tag', uid: t.uid, name: t.name };
                return (
                  <button key={t.uid} className={`sidebar-row ${isLocActive(loc) ? 'active' : ''}`} style={{ paddingLeft: 20 }} onClick={() => onNavigate(loc)}>
                    <span style={{ width: 9, height: 9, borderRadius: '50%', background: t.color_hex || 'var(--accent)', flexShrink: 0 }} />
                    <span>{count > 0 ? `${t.name} (${count})` : t.name}</span>
                  </button>
                );
              })}
            </>
          )}
        </div>

        <div style={{ display: 'flex', alignItems: 'center', paddingTop: 6, borderTop: '1px solid var(--divider)' }}>
          <button
            className={`sidebar-row ${isLocActive({ type: 'Settings' }) ? 'active' : ''}`}
            style={{ flex: 1 }}
            onClick={() => onNavigate({ type: 'Settings' })}
          >
            <Settings size={15} color="var(--text-secondary)" />
            <span>Settings</span>
          </button>
          <button className="icon-btn" title="Compact sidebar" onClick={onToggleCompact}>
            <ChevronLeft size={14} />
          </button>
        </div>
      </div>

      <div className={`splitter-v ${draggingSplit ? 'dragging' : ''}`} onMouseDown={startResize} />
    </>
  );
};
