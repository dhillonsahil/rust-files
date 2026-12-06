import React, { useEffect, useState } from 'react';
import { Copy, FileAudio, FileText, FileVideo, FolderOpen, RotateCw, ZoomIn, ZoomOut } from 'lucide-react';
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

function renderCsvRows(content: string): string[][] {
  return content
    .split(/\r?\n/)
    .filter((l) => l.trim().length > 0)
    .slice(0, 60)
    .map((line) => line.split(',').map((cell) => cell.replace(/^"|"$/g, '')));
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
  const [rawMode, setRawMode] = useState(false);

  useEffect(() => {
    setZoom(1);
    setRawMode(false);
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
        className={isBottom ? 'splitter-h' : 'splitter-v'}
        onMouseDown={startResize}
      />
      <div
        style={{
          width: isBottom ? '100%' : Math.min(520, Math.max(220, settings.info_pane.width_px)),
          height: isBottom ? Math.min(420, Math.max(150, settings.info_pane.height_px)) : '100%',
          background: 'var(--mica-bg)',
          padding: 12,
          display: 'flex',
          flexDirection: 'column',
          flexShrink: 0,
          overflow: 'hidden',
          borderRadius: isBottom ? 6 : 0,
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
            <div style={{ display: 'flex', flexDirection: 'column', gap: 8, height: '100%' }}>
              <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
                <button className="btn-secondary" style={{ height: 26, minWidth: 64, padding: '0 8px' }} onClick={() => api.openItem(selectedEntry.path)}>
                  Open
                </button>
                <button className="btn-secondary" style={{ height: 26, minWidth: 74, padding: '0 8px' }} onClick={() => api.openInExplorer(selectedEntry.path)}>
                  <FolderOpen size={12} /> Reveal
                </button>
              </div>
              {loading && <div>Loading preview...</div>}

              {!loading && preview?.kind === 'image' && (
                <>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 4 }}>
                    <button className="icon-btn" onClick={() => setZoom((z) => Math.max(0.25, z - 0.25))}><ZoomOut size={13} /></button>
                    <span style={{ fontSize: 12 }}>{Math.round(zoom * 100)}%</span>
                    <button className="icon-btn" onClick={() => setZoom((z) => Math.min(4, z + 0.25))}><ZoomIn size={13} /></button>
                    <button className="icon-btn" title="Rotate 90°" onClick={() => onRotateRight(selectedEntry.path)}><RotateCw size={13} /></button>
                  </div>
                  <div style={{ overflow: 'auto', textAlign: 'center' }}>
                    <img src={preview.data_url} style={{ width: `${Math.round(zoom * 100)}%`, maxWidth: 'none', borderRadius: 6 }} />
                  </div>
                  {preview.width > 0 && (
                    <div style={{ fontSize: 12, color: 'var(--text-secondary)' }}>{preview.width} × {preview.height} px</div>
                  )}
                </>
              )}

              {!loading && preview?.kind === 'video' && (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, color: 'var(--text-secondary)' }}>
                    <FileVideo size={14} color="var(--accent)" />
                    <span>{preview.ext.toUpperCase()} Video · {formatSize(preview.size, settings.folders.size_unit_format)}</span>
                  </div>
                  <video
                    key={preview.url}
                    src={preview.url}
                    controls
                    preload="metadata"
                    style={{ width: '100%', maxHeight: 360, borderRadius: 6, background: '#000' }}
                  />
                </div>
              )}

              {!loading && preview?.kind === 'audio' && (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 10, padding: 12, background: 'var(--card-bg)', border: '1px solid var(--border)', borderRadius: 8 }}>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                    <FileAudio size={28} color="var(--accent)" />
                    <div style={{ minWidth: 0 }}>
                      <div style={{ fontWeight: 600, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{selectedEntry.name}</div>
                      <div style={{ fontSize: 12, color: 'var(--text-secondary)' }}>
                        {preview.ext.toUpperCase()} Audio · {formatSize(preview.size, settings.folders.size_unit_format)}
                      </div>
                    </div>
                  </div>
                  <audio key={preview.url} src={preview.url} controls style={{ width: '100%' }} />
                </div>
              )}

              {!loading && preview?.kind === 'pdf' && (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 6, flex: 1, minHeight: 360 }}>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, color: 'var(--text-secondary)' }}>
                    <FileText size={14} color="var(--accent)" />
                    <span>PDF Document · {formatSize(preview.size, settings.folders.size_unit_format)}</span>
                  </div>
                  <iframe
                    key={preview.url}
                    src={preview.url}
                    title={selectedEntry.name}
                    style={{ width: '100%', flex: 1, minHeight: 340, border: '1px solid var(--border)', borderRadius: 6, background: '#fff' }}
                  />
                </div>
              )}

              {!loading && preview?.kind === 'text' && (
                <>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', fontSize: 11.5, color: 'var(--text-tertiary)' }}>
                    <span>
                      {preview.ext ? `${preview.ext.toUpperCase()} · ` : ''}{preview.line_count} lines{preview.truncated ? ' (first 128 KB)' : ''}
                    </span>
                    <div style={{ display: 'flex', gap: 4 }}>
                      {preview.ext === 'csv' && (
                        <button className="btn-secondary" style={{ height: 22, minWidth: 52, fontSize: 11, padding: '0 6px' }} onClick={() => setRawMode((v) => !v)}>
                          {rawMode ? 'Table' : 'Raw'}
                        </button>
                      )}
                      <button className="btn-secondary" style={{ height: 22, minWidth: 52, fontSize: 11, padding: '0 6px' }} onClick={() => api.copyText(preview.content)}>
                        <Copy size={11} /> Copy
                      </button>
                    </div>
                  </div>
                  {preview.ext === 'csv' && !rawMode ? (
                    <div style={{ overflow: 'auto', maxHeight: 420, border: '1px solid var(--border)', borderRadius: 6, background: 'var(--surface-bg)' }}>
                      <table style={{ width: '100%', borderCollapse: 'collapse', fontSize: 11.5 }}>
                        <tbody>
                          {renderCsvRows(preview.content).map((row, ri) => (
                            <tr key={ri} style={{ background: ri === 0 ? 'var(--toolbar-bg)' : undefined, fontWeight: ri === 0 ? 600 : 400 }}>
                              {row.map((cell, ci) => (
                                <td key={ci} style={{ borderBottom: '1px solid var(--divider)', borderRight: '1px solid var(--divider)', padding: '3px 6px', whiteSpace: 'nowrap' }}>
                                  {cell}
                                </td>
                              ))}
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  ) : (
                    <pre className="selectable" style={{ margin: 0, fontSize: 11.5, fontFamily: 'Cascadia Mono, Consolas, monospace', whiteSpace: 'pre-wrap', wordBreak: 'break-word', background: 'var(--surface-bg)', padding: 10, borderRadius: 6, border: '1px solid var(--border)', overflowX: 'auto' }}>
                      {(() => {
                        if (preview.ext === 'json') {
                          try {
                            return JSON.stringify(JSON.parse(preview.content), null, 2);
                          } catch {
                            return preview.content;
                          }
                        }
                        return preview.content;
                      })()}
                    </pre>
                  )}
                </>
              )}

              {!loading && preview?.kind === 'folder' && (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                  <div style={{ padding: 10, background: 'var(--card-bg)', border: '1px solid var(--border)', borderRadius: 6, display: 'flex', flexDirection: 'column', gap: 4 }}>
                    <div><b>Subfolders:</b> {preview.dirs}</div>
                    <div><b>Files:</b> {preview.files}</div>
                    <div><b>Total size:</b> {formatSize(preview.total_bytes, settings.folders.size_unit_format)}</div>
                  </div>
                  {preview.top_items && preview.top_items.length > 0 && (
                    <div>
                      <div style={{ fontWeight: 600, fontSize: 12, marginBottom: 4 }}>Contents</div>
                      <div style={{ display: 'flex', flexDirection: 'column', gap: 2, fontSize: 12, color: 'var(--text-secondary)' }}>
                        {preview.top_items.map((n) => (
                          <div key={n} style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>• {n}</div>
                        ))}
                      </div>
                    </div>
                  )}
                </div>
              )}

              {!loading && preview?.kind === 'archive' && (
                <div>
                  <div style={{ fontWeight: 600, marginBottom: 6 }}>
                    Archive Contents ({preview.total_count}{preview.total_count > preview.entries.length ? `, showing ${preview.entries.length}` : ''})
                  </div>
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 3, maxHeight: 400, overflowY: 'auto' }}>
                    {preview.entries.map((ae) => (
                      <div key={ae.inner_path} style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12, gap: 8 }}>
                        <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{ae.inner_path}</span>
                        {!ae.is_dir && <span style={{ color: 'var(--text-tertiary)', flexShrink: 0 }}>{formatSize(ae.size, settings.folders.size_unit_format)}</span>}
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {!loading && preview?.kind === 'shortcut' && (
                <div style={{ padding: 10, background: 'var(--card-bg)', border: '1px solid var(--border)', borderRadius: 6 }}>
                  <b>Shortcut Target:</b>
                  <div className="selectable" style={{ fontSize: 12, marginTop: 4, wordBreak: 'break-all', color: 'var(--text-secondary)' }}>
                    {preview.target || 'Unresolved'}
                  </div>
                </div>
              )}

              {!loading && preview?.kind === 'binary' && (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                  <div style={{ fontSize: 12, color: 'var(--text-secondary)' }}>
                    {preview.ext ? `${preview.ext.toUpperCase()} Binary` : 'Binary File'} · {formatSize(preview.size, settings.folders.size_unit_format)}
                  </div>
                  {preview.hex_preview && (
                    <pre className="selectable" style={{ margin: 0, fontSize: 10.5, fontFamily: 'Cascadia Mono, Consolas, monospace', whiteSpace: 'pre', overflowX: 'auto', background: 'var(--surface-bg)', padding: 8, borderRadius: 6, border: '1px solid var(--border)' }}>
                      {preview.hex_preview}
                    </pre>
                  )}
                </div>
              )}
            </div>
          )}
        </div>
      </div>
    </>
  );
};
