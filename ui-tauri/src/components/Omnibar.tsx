import React, { useEffect, useRef, useState } from 'react';
import {
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  ChevronRight,
  ClipboardList,
  History,
  RotateCw,
  Search,
  Settings,
  Tag,
  Terminal,
  Trash2,
  X,
} from 'lucide-react';
import { api } from '../api';
import { clearDragPaths, extractDragPaths } from '../drag';
import {
  FolderAlias,
  PaneLocation,
  PaneState,
  SearchScope,
  locationAddress,
  locationTitle,
} from '../types';
import { WinHomeSvg } from './ShellIcon';

interface Props {
  pane: PaneState;
  aliases: FolderAlias[];
  recentFolders: string[];
  recentSearches: string[];
  activeTasksCount: number;
  focusPathNonce: number;
  focusSearchNonce: number;
  showStatusCenter: boolean;
  onNavigate: (loc: PaneLocation) => void;
  onBack: () => void;
  onForward: () => void;
  onUp: () => void;
  onRefresh: () => void;
  onJumpHistory: (idx: number) => void;
  onOpenNewTab: (loc: PaneLocation) => void;
  onOpenCommandPalette: (initialQuery?: string) => void;
  onToggleStatusCenter: () => void;
  onSearch: (query: string, scope: SearchScope) => void;
  onSetSearchScope: (scope: SearchScope) => void;
  onDropFilesIntoPath: (sources: string[], dest: string, isMove: boolean) => void;
  onToast: (msg: string) => void;
}

function buildSegments(pathStr: string): { label: string; path: string }[] {
  const clean = pathStr.replace(/\//g, '\\').replace(/[\\]+$/, '');
  if (!clean) return [];
  const parts = clean.split('\\').filter(Boolean);
  const segs: { label: string; path: string }[] = [];
  let acc = '';
  for (let i = 0; i < parts.length; i++) {
    const p = parts[i];
    if (i === 0 && /^[A-Za-z]:$/.test(p)) {
      acc = p + '\\';
      segs.push({ label: `Local Disk (${p})`, path: acc });
    } else {
      acc = acc.endsWith('\\') ? acc + p : acc + '\\' + p;
      segs.push({ label: p, path: acc });
    }
  }
  return segs;
}

export const Omnibar: React.FC<Props> = ({
  pane,
  aliases,
  recentFolders,
  recentSearches,
  activeTasksCount,
  focusPathNonce,
  focusSearchNonce,
  showStatusCenter,
  onNavigate,
  onBack,
  onForward,
  onUp,
  onRefresh,
  onJumpHistory,
  onOpenNewTab,
  onOpenCommandPalette,
  onToggleStatusCenter,
  onSearch,
  onSetSearchScope,
  onDropFilesIntoPath,
  onToast,
}) => {
  const [editingPath, setEditingPath] = useState(false);
  const [pathBuf, setPathBuf] = useState('');
  const [searchOpen, setSearchOpen] = useState(false);
  const [searchBuf, setSearchBuf] = useState('');
  const [scopeMenuOpen, setScopeMenuOpen] = useState(false);
  const [backHistOpen, setBackHistOpen] = useState(false);
  const [subMenu, setSubMenu] = useState<{ idx: number; items: [string, string][] } | null>(null);
  const [crumbCtx, setCrumbCtx] = useState<{ x: number; y: number; path: string } | null>(null);
  const [suggestions, setSuggestions] = useState<{ title: string; sub: string; loc: PaneLocation }[]>([]);

  const pathInputRef = useRef<HTMLInputElement>(null);
  const searchInputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (focusPathNonce > 0) {
      setPathBuf(locationAddress(pane.location));
      setEditingPath(true);
      setTimeout(() => {
        pathInputRef.current?.focus();
        pathInputRef.current?.select();
      }, 10);
    }
  }, [focusPathNonce]);

  useEffect(() => {
    if (focusSearchNonce > 0) {
      setSearchOpen(true);
      setTimeout(() => {
        searchInputRef.current?.focus();
        searchInputRef.current?.select();
      }, 10);
    }
  }, [focusSearchNonce]);

  useEffect(() => {
    if (!editingPath) {
      setSuggestions([]);
      return;
    }
    const q = pathBuf.trim();
    const ql = q.toLowerCase();
    const out: { title: string; sub: string; loc: PaneLocation }[] = [];

    for (const al of aliases) {
      const k = '@' + al.alias;
      if (!ql || k.toLowerCase().includes(ql)) {
        out.push({ title: k, sub: al.path, loc: { type: 'Folder', path: al.path } });
      }
    }
    for (const rf of recentFolders) {
      if (out.length >= 9) break;
      if (!ql || rf.toLowerCase().includes(ql)) {
        out.push({ title: rf.split(/[\\/]/).pop() || rf, sub: rf, loc: { type: 'Folder', path: rf } });
      }
    }
    setSuggestions(out.slice(0, 10));

    const sep = Math.max(q.lastIndexOf('\\'), q.lastIndexOf('/'));
    if (sep >= 2) {
      const parent = q.slice(0, sep + 1);
      const prefix = q.slice(sep + 1).toLowerCase();
      api.listSubfolders(parent).then((subs) => {
        const matched = subs
          .filter(([name]) => !prefix || name.toLowerCase().startsWith(prefix))
          .slice(0, 8)
          .map(([name, path]) => ({
            title: name,
            sub: path,
            loc: { type: 'Folder' as const, path },
          }));
        if (matched.length > 0) {
          setSuggestions((prev) => [...matched, ...prev.filter((x) => !matched.some((m) => m.sub === x.sub))].slice(0, 10));
        }
      });
    }
  }, [editingPath, pathBuf, aliases, recentFolders]);

  const submitPath = async (raw: string) => {
    const trimmed = raw.trim();
    setEditingPath(false);
    if (!trimmed) return;
    if (trimmed.startsWith('>')) {
      onOpenCommandPalette(trimmed.slice(1).trim());
      return;
    }
    const expanded = await api.expandEnvVars(trimmed);
    const aliasMatch = aliases.find((a) => '@' + a.alias.toLowerCase() === expanded.toLowerCase());
    if (aliasMatch) {
      onNavigate({ type: 'Folder', path: aliasMatch.path });
      return;
    }
    const low = expanded.toLowerCase();
    if (low === 'home') onNavigate({ type: 'Home' });
    else if (low === 'recyclebin' || low === 'shell:recyclebinfolder') onNavigate({ type: 'RecycleBin' });
    else if (low === 'files://settings') onNavigate({ type: 'Settings' });
    else if (expanded.startsWith('tag://')) {
      const uid = expanded.slice(6);
      onNavigate({ type: 'Tag', uid, name: uid });
    } else {
      onNavigate({ type: 'Folder', path: expanded });
    }
  };

  const canBack = pane.historyIdx > 0;
  const canFwd = pane.historyIdx + 1 < pane.history.length;
  const canUp =
    pane.location.type === 'Search' ||
    pane.location.type === 'Tag' ||
    (pane.location.type === 'Folder' && !/^[A-Za-z]:\\?$/.test(pane.location.path));

  const segs = pane.location.type === 'Folder' ? buildSegments(pane.location.path) : [];

  return (
    <div className="omnibar" onClick={() => { setBackHistOpen(false); setSubMenu(null); setCrumbCtx(null); setScopeMenuOpen(false); }}>
      <div style={{ position: 'relative' }}>
        <button
          className="icon-btn"
          disabled={!canBack}
          title="Back (Alt+Left) — Right-click for history"
          onClick={onBack}
          onContextMenu={(e) => {
            e.preventDefault();
            e.stopPropagation();
            if (canBack) setBackHistOpen((v) => !v);
          }}
        >
          <ArrowLeft size={15} />
        </button>
        {backHistOpen && (
          <div className="fluent-menu" style={{ position: 'absolute', top: 32, left: 0, minWidth: 200 }} onClick={(e) => e.stopPropagation()}>
            {pane.history.slice(0, pane.historyIdx).reverse().map((h, revIdx) => {
              const actualIdx = pane.historyIdx - 1 - revIdx;
              return (
                <button key={actualIdx} className="menu-row" onClick={() => { onJumpHistory(actualIdx); setBackHistOpen(false); }}>
                  <span style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                    <History size={13} /> {locationTitle(h)}
                  </span>
                </button>
              );
            })}
          </div>
        )}
      </div>

      <button className="icon-btn" disabled={!canFwd} title="Forward (Alt+Right)" onClick={onForward}>
        <ArrowRight size={15} />
      </button>
      <button className="icon-btn" disabled={!canUp} title="Up (Alt+Up)" onClick={onUp}>
        <ArrowUp size={15} />
      </button>
      <button className="icon-btn" title="Refresh (F5)" onClick={onRefresh}>
        <RotateCw size={14} />
      </button>

      <div
        className="address-pill"
        onClick={(e) => {
          if (!editingPath && e.target === e.currentTarget) {
            setPathBuf(locationAddress(pane.location));
            setEditingPath(true);
            setTimeout(() => { pathInputRef.current?.focus(); pathInputRef.current?.select(); }, 10);
          }
        }}
      >
        {editingPath ? (
          <input
            ref={pathInputRef}
            className="path-input"
            value={pathBuf}
            placeholder="Path, %ENV%, @alias, or > command..."
            onChange={(e) => setPathBuf(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') submitPath(pathBuf);
              else if (e.key === 'Escape') setEditingPath(false);
            }}
            onBlur={() => setTimeout(() => setEditingPath(false), 160)}
          />
        ) : (
          <div
            className="breadcrumb-row"
            onClick={(e) => {
              if (e.target === e.currentTarget) {
                setPathBuf(locationAddress(pane.location));
                setEditingPath(true);
                setTimeout(() => { pathInputRef.current?.focus(); pathInputRef.current?.select(); }, 10);
              }
            }}
          >
            <button className="crumb-btn" onClick={() => onNavigate({ type: 'Home' })} title="Home">
              <WinHomeSvg size={14} />
            </button>
            <ChevronRight size={13} color="var(--text-tertiary)" />

            {pane.location.type === 'Home' && <span style={{ fontSize: 13 }}>Home</span>}
            {pane.location.type === 'RecycleBin' && (
              <span style={{ display: 'flex', alignItems: 'center', gap: 5, fontSize: 13 }}>
                <Trash2 size={13} color="var(--accent)" /> Recycle Bin
              </span>
            )}
            {pane.location.type === 'Settings' && (
              <span style={{ display: 'flex', alignItems: 'center', gap: 5, fontSize: 13 }}>
                <Settings size={13} /> Settings
              </span>
            )}
            {pane.location.type === 'Tag' && (
              <span style={{ display: 'flex', alignItems: 'center', gap: 5, fontSize: 13 }}>
                <Tag size={13} color="#e8a826" /> {pane.location.name}
              </span>
            )}
            {pane.location.type === 'Search' && (
              <span style={{ display: 'flex', alignItems: 'center', gap: 5, fontSize: 13 }}>
                <Search size={13} color="var(--accent)" /> Search "{pane.location.query}" in {pane.location.root}
              </span>
            )}
            {pane.location.type === 'Folder' &&
              segs.map((seg, i) => (
                <React.Fragment key={seg.path}>
                  <button
                    className="crumb-btn"
                    onClick={() => onNavigate({ type: 'Folder', path: seg.path })}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      setCrumbCtx({ x: e.clientX, y: e.clientY, path: seg.path });
                    }}
                    onDragOver={(e) => e.preventDefault()}
                    onDrop={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      const paths = extractDragPaths(e);
                      clearDragPaths();
                      if (paths.length) {
                        onDropFilesIntoPath(paths, seg.path, !e.ctrlKey);
                      }
                    }}
                  >
                    {seg.label}
                  </button>
                  <div style={{ position: 'relative' }}>
                    <button
                      className="crumb-sep"
                      onClick={async (e) => {
                        e.stopPropagation();
                        if (subMenu?.idx === i) {
                          setSubMenu(null);
                        } else {
                          const items = await api.listSubfolders(seg.path);
                          setSubMenu({ idx: i, items });
                        }
                      }}
                    >
                      <ChevronRight size={13} />
                    </button>
                    {subMenu?.idx === i && subMenu.items.length > 0 && (
                      <div
                        className="fluent-menu"
                        style={{ position: 'absolute', top: 26, left: 0, maxHeight: 300, overflowY: 'auto', minWidth: 200 }}
                        onClick={(e) => e.stopPropagation()}
                      >
                        {subMenu.items.map(([name, path]) => (
                          <button
                            key={path}
                            className="menu-row"
                            onClick={() => {
                              onNavigate({ type: 'Folder', path });
                              setSubMenu(null);
                            }}
                          >
                            <span>{name}</span>
                          </button>
                        ))}
                      </div>
                    )}
                  </div>
                </React.Fragment>
              ))}
          </div>
        )}

        {editingPath && suggestions.length > 0 && (
          <div className="autocomplete-popup" onMouseDown={(e) => e.preventDefault()}>
            {suggestions.map((s, idx) => (
              <div
                key={idx}
                className="autocomplete-item"
                onClick={() => {
                  setEditingPath(false);
                  onNavigate(s.loc);
                }}
              >
                <span>{s.title}</span>
                <span style={{ color: 'var(--text-tertiary)', fontSize: 11.5 }}>{s.sub}</span>
              </div>
            ))}
          </div>
        )}
      </div>

      <button className="icon-btn" title="Command Palette (Ctrl+K)" onClick={() => onOpenCommandPalette('')}>
        <Terminal size={14} />
      </button>

      {searchOpen ? (
        <div className="search-pill" style={{ position: 'relative' }}>
          <Search size={13} color="var(--text-secondary)" />
          <input
            ref={searchInputRef}
            value={searchBuf}
            placeholder="Search (ext:, size:, tag:)..."
            onChange={(e) => setSearchBuf(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter' && searchBuf.trim()) {
                onSearch(searchBuf.trim(), pane.searchScope);
              } else if (e.key === 'Escape') {
                setSearchOpen(false);
              }
            }}
          />
          <button
            className="icon-btn"
            style={{ height: 22, padding: '0 4px', fontSize: 11 }}
            onClick={(e) => {
              e.stopPropagation();
              setScopeMenuOpen((v) => !v);
            }}
            title="Search scope & history"
          >
            {pane.searchScope === 'CurrentFolderOnly' ? 'Folder' : pane.searchScope === 'EntireDrive' ? 'Drive' : pane.searchScope === 'Home' ? 'Home' : 'Sub'}
          </button>
          <button
            className="icon-btn"
            style={{ height: 22, minWidth: 20, padding: 0 }}
            onClick={() => { setSearchBuf(''); setSearchOpen(false); }}
          >
            <X size={12} />
          </button>
          {scopeMenuOpen && (
            <div className="fluent-menu" style={{ position: 'absolute', top: 34, right: 0, minWidth: 220 }} onClick={(e) => e.stopPropagation()}>
              {([
                ['CurrentFolderOnly', 'Current folder only'],
                ['CurrentAndSubfolders', 'Current folder & subfolders'],
                ['EntireDrive', 'Entire drive'],
                ['Home', 'Home (Quick Access)'],
              ] as [SearchScope, string][]).map(([sc, lbl]) => (
                <button
                  key={sc}
                  className="menu-row"
                  style={{ fontWeight: pane.searchScope === sc ? 600 : 400 }}
                  onClick={() => { onSetSearchScope(sc); setScopeMenuOpen(false); }}
                >
                  <span>{lbl}</span>
                </button>
              ))}
              {recentSearches.length > 0 && (
                <>
                  <div className="menu-divider" />
                  <div style={{ padding: '4px 10px', fontSize: 11, color: 'var(--text-tertiary)' }}>Recent searches</div>
                  {recentSearches.slice(0, 6).map((q) => (
                    <button key={q} className="menu-row" onClick={() => { setSearchBuf(q); onSearch(q, pane.searchScope); setScopeMenuOpen(false); }}>
                      <span>{q}</span>
                    </button>
                  ))}
                </>
              )}
            </div>
          )}
        </div>
      ) : (
        <button
          className="icon-btn"
          title="Search (Ctrl+E)"
          onClick={() => {
            setSearchOpen(true);
            setTimeout(() => searchInputRef.current?.focus(), 10);
          }}
        >
          <Search size={14} />
        </button>
      )}

      <button
        className={`icon-btn ${showStatusCenter ? 'active' : ''}`}
        title={activeTasksCount > 0 ? `Status Center (${activeTasksCount} running)` : 'Status Center'}
        onClick={onToggleStatusCenter}
      >
        <ClipboardList size={15} />
        {activeTasksCount > 0 && <span style={{ fontSize: 11, fontWeight: 600 }}>{activeTasksCount}</span>}
      </button>

      {crumbCtx && (
        <div
          className="fluent-menu"
          style={{ left: crumbCtx.x, top: crumbCtx.y, minWidth: 190 }}
          onClick={(e) => e.stopPropagation()}
        >
          <button className="menu-row" onClick={() => { onOpenNewTab({ type: 'Folder', path: crumbCtx.path }); setCrumbCtx(null); }}>
            <span>Open in new tab</span>
          </button>
          <button className="menu-row" onClick={() => { api.copyText(crumbCtx.path); onToast('Path copied'); setCrumbCtx(null); }}>
            <span>Copy path</span>
          </button>
          <button className="menu-row" onClick={() => { api.openTerminal(crumbCtx.path); setCrumbCtx(null); }}>
            <span>Open in Windows Terminal</span>
          </button>
          <button className="menu-row" onClick={() => { api.openInExplorer(crumbCtx.path); setCrumbCtx(null); }}>
            <span>Open in File Explorer</span>
          </button>
        </div>
      )}
    </div>
  );
};
