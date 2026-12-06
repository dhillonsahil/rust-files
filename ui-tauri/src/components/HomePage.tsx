import React, { useState } from 'react';
import { ChevronDown, ChevronRight, Pin, Trash2 } from 'lucide-react';
import { extractDragPaths, hasActiveDrag } from '../drag';
import {
  AppSettings,
  DriveInfo,
  PaneLocation,
  PinnedFolder,
  formatSize,
} from '../types';
import { ShellIcon } from './ShellIcon';

export type HomeCtxTarget =
  | { kind: 'qa'; path: string; name: string; x: number; y: number }
  | { kind: 'drive'; path: string; name: string; removable: boolean; x: number; y: number }
  | { kind: 'recent'; path: string; name: string; x: number; y: number }
  | { kind: 'bg'; x: number; y: number };

interface Props {
  settings: AppSettings;
  quickAccess: PinnedFolder[];
  drives: DriveInfo[];
  recentFiles: string[];
  isPinnedPath: (path: string) => boolean;
  onNavigate: (loc: PaneLocation) => void;
  onOpenFile: (path: string) => void;
  onHomeContextMenu: (target: HomeCtxTarget) => void;
  onDropFilesIntoPath: (sources: string[], dest: string, isMove: boolean) => void;
}

export const HomePage: React.FC<Props> = ({
  settings,
  quickAccess,
  drives,
  recentFiles,
  isPinnedPath,
  onNavigate,
  onOpenFile,
  onHomeContextMenu,
  onDropFilesIntoPath,
}) => {
  const [secOpen, setSecOpen] = useState({
    qa: settings.general.quick_access_expanded,
    drives: settings.general.drives_expanded,
    tags: settings.general.file_tags_expanded,
    recents: settings.general.recent_files_expanded,
  });
  const [dropHover, setDropHover] = useState<string | null>(null);

  const unpinned = new Set((settings.general.unpinned_default_paths ?? []).map((p) => p.toLowerCase()));
  const visibleDefaults = quickAccess.filter((q) => !unpinned.has(q.path.toLowerCase()));
  const customPins = settings.general.pinned_folders.filter(
    (p) => !visibleDefaults.some((d) => d.path.toLowerCase() === p.path.toLowerCase())
  );

  const qaCards: { title: string; subtitle: string; loc: PaneLocation; path?: string; isRb?: boolean }[] = [
    ...visibleDefaults.map((q) => ({ title: q.name, subtitle: q.path, loc: { type: 'Folder' as const, path: q.path }, path: q.path })),
    ...customPins.map((p) => ({ title: p.name, subtitle: p.path, loc: { type: 'Folder' as const, path: p.path }, path: p.path })),
    { title: 'Recycle Bin', subtitle: 'Recycle Bin', loc: { type: 'RecycleBin' }, isRb: true },
  ];

  return (
    <div
      className="home-scroll"
      onContextMenu={(e) => {
        if (e.target === e.currentTarget) {
          e.preventDefault();
          e.stopPropagation();
          onHomeContextMenu({ kind: 'bg', x: e.clientX, y: e.clientY });
        }
      }}
    >
      {settings.general.show_quick_access_widget && (
        <section>
          <button className="home-section-header" onClick={() => setSecOpen((s) => ({ ...s, qa: !s.qa }))}>
            {secOpen.qa ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
            <span>Quick access</span>
          </button>
          {secOpen.qa && (
            <div className="qa-grid">
              {qaCards.map((c) => {
                const pinned = c.path ? isPinnedPath(c.path) : true;
                return (
                  <div
                    key={c.title + c.subtitle}
                    className={`qa-card ${dropHover === c.path ? 'drop-hover' : ''}`}
                    style={dropHover === c.path ? { borderColor: 'var(--accent)', background: 'var(--selected-bg)' } : undefined}
                    title={c.subtitle}
                    onClick={() => onNavigate(c.loc)}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      if (c.path) {
                        onHomeContextMenu({ kind: 'qa', path: c.path, name: c.title, x: e.clientX, y: e.clientY });
                      } else {
                        onHomeContextMenu({ kind: 'bg', x: e.clientX, y: e.clientY });
                      }
                    }}
                    onDragOver={(e) => {
                      if (c.path && hasActiveDrag(e)) {
                        e.preventDefault();
                        setDropHover(c.path);
                      }
                    }}
                    onDragLeave={() => setDropHover(null)}
                    onDrop={(e) => {
                      if (!c.path) return;
                      e.preventDefault();
                      e.stopPropagation();
                      setDropHover(null);
                      const srcs = extractDragPaths(e);
                      if (srcs.length) onDropFilesIntoPath(srcs, c.path, !e.ctrlKey);
                    }}
                  >
                    {pinned && <span className="qa-pin-badge"><Pin size={11} /></span>}
                    {c.isRb ? <Trash2 size={28} color="var(--accent)" /> : <ShellIcon path={c.path!} size={32} isDir />}
                    <span style={{ fontSize: 12.5, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap', maxWidth: '100%' }}>
                      {c.title}
                    </span>
                  </div>
                );
              })}
            </div>
          )}
        </section>
      )}

      {settings.general.show_drives_widget && (
        <section>
          <button className="home-section-header" onClick={() => setSecOpen((s) => ({ ...s, drives: !s.drives }))}>
            {secOpen.drives ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
            <span>Drives</span>
          </button>
          {secOpen.drives && (
            <div className="drives-grid">
              {drives.map((d) => {
                const usedFrac = d.total_bytes > 0 ? Math.min(1, Math.max(0, (d.total_bytes - d.free_bytes) / d.total_bytes)) : 0;
                return (
                  <div
                    key={d.path}
                    className={`drive-card ${dropHover === d.path ? 'drop-hover' : ''}`}
                    style={dropHover === d.path ? { borderColor: 'var(--accent)', background: 'var(--selected-bg)' } : undefined}
                    onClick={() => onNavigate({ type: 'Folder', path: d.path })}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      onHomeContextMenu({
                        kind: 'drive',
                        path: d.path,
                        name: d.name,
                        removable: d.kind === 'Removable',
                        x: e.clientX,
                        y: e.clientY,
                      });
                    }}
                    onDragOver={(e) => {
                      if (hasActiveDrag(e)) {
                        e.preventDefault();
                        setDropHover(d.path);
                      }
                    }}
                    onDragLeave={() => setDropHover(null)}
                    onDrop={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      setDropHover(null);
                      const srcs = extractDragPaths(e);
                      if (srcs.length) onDropFilesIntoPath(srcs, d.path, !e.ctrlKey);
                    }}
                  >
                    <ShellIcon path={d.path} size={32} isDir />
                    <div style={{ flex: 1, minWidth: 0 }}>
                      <div style={{ fontWeight: 500, fontSize: 13, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                        {d.name}
                      </div>
                      <div className="drive-bar-track">
                        <div
                          className="drive-bar-fill"
                          style={{
                            width: `${Math.max(2, usedFrac * 100)}%`,
                            background: usedFrac > 0.9 ? 'var(--danger)' : 'var(--accent)',
                          }}
                        />
                      </div>
                      <div style={{ fontSize: 11.5, color: 'var(--text-secondary)' }}>
                        {formatSize(d.free_bytes, settings.folders.size_unit_format)} free of {formatSize(d.total_bytes, settings.folders.size_unit_format)}
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </section>
      )}

      {settings.general.show_file_tags_widget && settings.file_tags.length > 0 && (
        <section style={{ marginBottom: 18 }}>
          <button className="home-section-header" onClick={() => setSecOpen((s) => ({ ...s, tags: !s.tags }))}>
            {secOpen.tags ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
            <span>Tags</span>
          </button>
          {secOpen.tags && (
            <div style={{ display: 'flex', flexWrap: 'wrap', gap: 10 }}>
              {settings.file_tags.map((t) => {
                const count = settings.tagged_files_index[t.uid]?.length ?? 0;
                return (
                  <div
                    key={t.uid}
                    onClick={() => onNavigate({ type: 'Tag', uid: t.uid, name: t.name })}
                    style={{
                      height: 36,
                      padding: '0 14px',
                      borderRadius: 6,
                      border: '1px solid var(--border)',
                      background: 'var(--card-bg)',
                      display: 'flex',
                      alignItems: 'center',
                      gap: 8,
                      cursor: 'pointer',
                    }}
                  >
                    <span style={{ width: 9, height: 9, borderRadius: '50%', background: t.color_hex }} />
                    <span>{t.name} ({count})</span>
                  </div>
                );
              })}
            </div>
          )}
        </section>
      )}

      {settings.general.show_recent_files_widget && recentFiles.length > 0 && (
        <section>
          <button className="home-section-header" onClick={() => setSecOpen((s) => ({ ...s, recents: !s.recents }))}>
            {secOpen.recents ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
            <span>Recent files</span>
          </button>
          {secOpen.recents && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 2 }}>
              {recentFiles.map((fp) => {
                const name = fp.split(/[\\/]/).pop() || fp;
                return (
                  <div
                    key={fp}
                    className="recent-file-row"
                    onClick={() => onOpenFile(fp)}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      onHomeContextMenu({ kind: 'recent', path: fp, name, x: e.clientX, y: e.clientY });
                    }}
                  >
                    <div style={{ display: 'flex', alignItems: 'center', gap: 10, minWidth: 0 }}>
                      <ShellIcon path={fp} size={16} isDir={false} />
                      <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{name}</span>
                    </div>
                    <span style={{ color: 'var(--text-secondary)', fontSize: 12, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                      {fp}
                    </span>
                  </div>
                );
              })}
            </div>
          )}
        </section>
      )}
    </div>
  );
};
