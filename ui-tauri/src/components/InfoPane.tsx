import React, { useEffect, useState } from 'react';
import { FolderOpen, RotateCw, ZoomIn, ZoomOut } from 'lucide-react';
import { api } from '../api';
import {
  AppSettings,
  FileEntry,
  InfoPaneTab,
  PreviewPayload,
  formatDateTime,
  formatSize,
  isDirEntry,
} from '../types';
import { ShellIcon } from './ShellIcon';

interface Props {
  settings: AppSettings;
  selectedEntry: FileEntry | null;
  onChangeTab: (t: InfoPaneTab) => void;
  onTogglePosition: () => void;
  onResizeWidth: (w: number, commit: boolean) => void;
  onResizeHeight: (h: number, commit: boolean) => void;
  onToggleTag: (path: string, uid: string) => void;
  onRotateRight: (path: string) => void;
}

export const InfoPane: React.FC<Props> = ({
  settings,
  selectedEntry,
  onChangeTab,
  onTogglePosition,
  onResizeWidth,
  onResizeHeight,
  onToggleTag,
  onRotateRight,
}) => {
  const [preview, setPreview] = useState<PreviewPayload | null>(null);
  const [loading, setLoading] = useState(false);
  const [zoom, setZoom] = useState(1);

  useEffect(() => {
    setZoom(1);
    if (!selectedEntry) {
      setPreview(null);
      return;
    }
    setLoading(true);
    api.loadPreview(selectedEntry.path).then((res) => {
      setPreview(res);
      setLoading(false);
    }).catch(() => setLoading(false));
  }, [selectedEntry?.path]);

  if (!settings.info_pane.is_enabled) return null;

  const isBottom = settings.info_pane.position === 'Bottom';

  const startResize = (e: React.MouseEvent) => {
    e.preventDefault();
    const sx = e.clientX;
    const sy = e.clientY;
    const sw = settings.info_pane.width_px;
    const sh = settings.info_pane.height_px;
    let latest = isBottom ? sh : sw;

    const onMove = (mv: MouseEvent) => {
      if (isBottom) {
        latest = Math.min(420, Math.max(160, sh - (mv.clientY - sy)));
        onResizeHeight(latest, false);
      } else {
        latest = Math.min(520, Math.max(220, sw - (mv.clientX - sx)));
        onResizeWidth(latest, false);
      }
    };
    const onUp = () => {
      if (isBottom) onResizeHeight(latest, true);
      else onResizeWidth(latest, true);
      window.removeEventListener('mousemove', onMove);
      window.removeEventListener('mouseup', onUp);
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
  };

  return (
    <>
      <div
        className="splitter-v"
        style={isBottom ? { height: 5, width: '100%', cursor: 'row-resize' } : undefined}
        onMouseDown={startResize}
      />
      <div
        style={{
          width: isBottom ? '100%' : settings.info_pane.width_px,
          height: isBottom ? settings.info_pane.height_px : '100%',
          background: 'var(--mica-bg)',
          padding: 12,
          display: 'flex',
          flexDirection: 'column',
          flexShrink: 0,
          overflow: 'hidden',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 8 }}>
          <div style={{ display: 'flex', gap: 4 }}>
            <button
              className={`icon-btn ${settings.info_pane.selected_tab === 'Details' ? 'active' : ''}`}
              onClick={() => onChangeTab('Details')}
            >
              Details
            </button>
            <button
              className={`icon-btn ${settings.info_pane.selected_tab === 'Preview' ? 'active' : ''}`}
              onClick={() => onChangeTab('Preview')}
            >
              Preview
            </button>
          </div>
          <button className="btn-secondary" style={{ height: 26, minWidth: 82, fontSize: 12, padding: '0 8px' }} onClick={onTogglePosition}>
            {isBottom ? 'Dock Right' : 'Dock Bottom'}
          </button>
        </div>

        <div style={{ flex: 1, overflowY: 'auto' }}>
          {!selectedEntry ? (
            <div className="empty-fill-zone" style={{ height: '100%' }}>Select a file or folder to inspect</div>
          ) : settings.info_pane.selected_tab === 'Details' ? (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
              <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', padding: '8px 0', gap: 6 }}>
                <ShellIcon path={selectedEntry.path} size={68} isDir={isDirEntry(selectedEntry)} />
                <div style={{ fontWeight: 600, fontSize: 14, textAlign: 'center', wordBreak: 'break-word' }}>{selectedEntry.name}</div>
                <div style={{ fontSize: 12, color: 'var(--text-secondary)' }}>{selectedEntry.type_name}</div>
              </div>
              <div className="menu-divider" />
              <div><b>Path:</b><div style={{ fontSize: 12, color: 'var(--text-secondary)', wordBreak: 'break-all' }}>{selectedEntry.path}</div></div>
              {selectedEntry.size_bytes !== null && (
                <div><b>Size:</b> {formatSize(selectedEntry.size_bytes, settings.folders.size_unit_format)}</div>
              )}
              <div><b>Modified:</b> {formatDateTime(selectedEntry.modified, settings.general.date_time_format)}</div>
              <div><b>Created:</b> {formatDateTime(selectedEntry.created, settings.general.date_time_format)}</div>
              <div style={{ fontWeight: 600, marginTop: 6 }}>Tags</div>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6 }}>
                {settings.file_tags.map((t) => {
                  const active = selectedEntry.tags.includes(t.uid);
                  return (
                    <button
                      key={t.uid}
                      className="btn-secondary"
                      style={{
                        height: 26,
                        minWidth: 0,
                        padding: '0 8px',
                        borderColor: active ? t.color_hex : 'var(--border)',
                        background: active ? 'var(--selected-bg)' : 'var(--card-bg)',
                      }}
                      onClick={() => onToggleTag(selectedEntry.path, t.uid)}
                    >
                      <span style={{ color: t.color_hex }}>● {t.name}</span>
                    </button>
                  );
                })}
              </div>
            </div>
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
              <div style={{ display: 'flex', gap: 6 }}>
                <button className="btn-secondary" style={{ height: 26, minWidth: 64, padding: '0 8px' }} onClick={() => api.openItem(selectedEntry.path)}>
                  Open
                </button>
                <button className="btn-secondary" style={{ height: 26, minWidth: 74, padding: '0 8px' }} onClick={() => api.openInExplorer(selectedEntry.path)}>
                  <FolderOpen size={12} /> Explorer
                </button>
              </div>
              {loading && <div>Loading preview...</div>}
              {!loading && preview?.kind === 'image' && (
                <>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 4 }}>
                    <button className="icon-btn" onClick={() => setZoom((z) => Math.max(0.25, z - 0.25))}><ZoomOut size={13} /></button>
                    <span style={{ fontSize: 12 }}>{Math.round(zoom * 100)}%</span>
                    <button className="icon-btn" onClick={() => setZoom((z) => Math.min(4, z + 0.25))}><ZoomIn size={13} /></button>
                    <button className="icon-btn" onClick={() => onRotateRight(selectedEntry.path)}><RotateCw size={13} /></button>
                  </div>
                  <div style={{ overflow: 'auto', textAlign: 'center' }}>
                    <img src={preview.data_url} style={{ width: `${Math.round(zoom * 100)}%`, maxWidth: 'none', borderRadius: 6 }} />
                  </div>
                  <div style={{ fontSize: 12, color: 'var(--text-secondary)' }}>{preview.width} × {preview.height} px</div>
                </>
              )}
              {!loading && preview?.kind === 'text' && (
                <>
                  <div style={{ fontSize: 11.5, color: 'var(--text-tertiary)' }}>{preview.line_count} lines (up to 64 KB)</div>
                  <pre className="selectable" style={{ margin: 0, fontSize: 11.5, fontFamily: 'Cascadia Mono, Consolas, monospace', whiteSpace: 'pre-wrap', background: 'var(--surface-bg)', padding: 10, borderRadius: 6, border: '1px solid var(--border)' }}>
                    {preview.content}
                  </pre>
                </>
              )}
              {!loading && preview?.kind === 'folder' && (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                  <div><b>Subfolders:</b> {preview.dirs}</div>
                  <div><b>Files:</b> {preview.files}</div>
                  <div><b>Total size:</b> {formatSize(preview.total_bytes, settings.folders.size_unit_format)}</div>
                </div>
              )}
              {!loading && preview?.kind === 'archive' && (
                <div>
                  <div style={{ fontWeight: 600, marginBottom: 6 }}>Archive Contents ({preview.entries.length})</div>
                  {preview.entries.map((ae) => <div key={ae.inner_path} style={{ fontSize: 12 }}>{ae.inner_path}</div>)}
                </div>
              )}
              {!loading && preview?.kind === 'shortcut' && (
                <div><b>Target:</b> {preview.target || 'Unresolved'}</div>
              )}
              {!loading && preview?.kind === 'binary' && (
                <div>Binary file — {formatSize(preview.size, settings.folders.size_unit_format)}</div>
              )}
            </div>
          )}
        </div>
      </div>
    </>
  );
};
