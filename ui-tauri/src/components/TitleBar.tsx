import React, { useState } from 'react';
import { Columns2, Copy, Home, Minus, Plus, Search, Settings, Square, Tag, Trash2, X } from 'lucide-react';
import { PaneLocation, TabItem, locationTitle } from '../types';
import { WinFolderSvg, WinHomeSvg } from './ShellIcon';

interface Props {
  tabs: TabItem[];
  activeTabIdx: number;
  showTabActions: boolean;
  isAlwaysOnTop: boolean;
  isMaximized: boolean;
  onSelectTab: (idx: number) => void;
  onCloseTab: (idx: number) => void;
  onNewTab: () => void;
  onSwapTabs: (a: number, b: number) => void;
  onTogglePinTab: (idx: number) => void;
  onTabCommand: (idx: number, cmd: string) => void;
  onWindowAction: (act: 'min' | 'max' | 'close' | 'drag' | 'newWindow' | 'overlay' | 'splitV' | 'splitH' | 'closePane') => void;
}

function tabIcon(loc: PaneLocation) {
  switch (loc.type) {
    case 'Home': return <WinHomeSvg size={14} />;
    case 'RecycleBin': return <Trash2 size={14} color="var(--accent)" />;
    case 'Settings': return <Settings size={14} />;
    case 'Tag': return <Tag size={14} color="#e8a826" />;
    case 'Search': return <Search size={14} color="var(--accent)" />;
    case 'Folder': return <WinFolderSvg size={15} />;
  }
}

export const TitleBar: React.FC<Props> = ({
  tabs,
  activeTabIdx,
  showTabActions,
  isAlwaysOnTop,
  isMaximized,
  onSelectTab,
  onCloseTab,
  onNewTab,
  onSwapTabs,
  onTogglePinTab,
  onTabCommand,
  onWindowAction,
}) => {
  const [menuOpen, setMenuOpen] = useState(false);
  const [tabCtx, setTabCtx] = useState<{ x: number; y: number; idx: number } | null>(null);
  const [dragIdx, setDragIdx] = useState<number | null>(null);

  return (
    <div className="titlebar" onClick={() => setTabCtx(null)}>
      <img
        src="/icon.svg"
        alt="Rust Files"
        width={18}
        height={18}
        draggable={false}
        style={{ alignSelf: 'center', margin: '0 6px 0 4px', flexShrink: 0 }}
      />
      {showTabActions && (
        <div style={{ position: 'relative', alignSelf: 'center', marginRight: 4 }}>
          <button
            className="icon-btn"
            title="Tab & Pane Actions"
            onClick={(e) => {
              e.stopPropagation();
              setMenuOpen((v) => !v);
            }}
          >
            <Columns2 size={14} />
          </button>
          {menuOpen && (
            <div
              className="fluent-menu"
              style={{ position: 'absolute', top: 32, left: 0 }}
              onClick={(e) => e.stopPropagation()}
            >
              <button className="menu-row" onClick={() => { onWindowAction('newWindow'); setMenuOpen(false); }}>
                <span>New window</span><span className="menu-shortcut">Ctrl+N</span>
              </button>
              <button className="menu-row" onClick={() => { onWindowAction('overlay'); setMenuOpen(false); }}>
                <span>{isAlwaysOnTop ? 'Exit compact overlay' : 'Compact overlay'}</span>
              </button>
              <div className="menu-divider" />
              <button className="menu-row" onClick={() => { onWindowAction('splitV'); setMenuOpen(false); }}>
                <span>Split pane vertically</span><span className="menu-shortcut">Ctrl+Shift+S</span>
              </button>
              <button className="menu-row" onClick={() => { onWindowAction('splitH'); setMenuOpen(false); }}>
                <span>Split pane horizontally</span>
              </button>
              <button className="menu-row" onClick={() => { onWindowAction('closePane'); setMenuOpen(false); }}>
                <span>Close active pane</span>
              </button>
            </div>
          )}
        </div>
      )}

      <div className="tab-strip">
        {tabs.map((tab, i) => {
          const active = i === activeTabIdx;
          const loc = tab.panes[tab.activePane].location;
          const title = tab.dualPane
            ? `${locationTitle(tab.panes[0].location)} | ${locationTitle(tab.panes[1].location)}`
            : locationTitle(loc);
          return (
            <div
              key={tab.id}
              className={`tab-item ${active ? 'active' : ''} ${tab.pinned ? 'pinned' : ''}`}
              draggable
              onDragStart={() => setDragIdx(i)}
              onDragOver={(e) => e.preventDefault()}
              onDrop={() => {
                if (dragIdx !== null && dragIdx !== i) onSwapTabs(dragIdx, i);
                setDragIdx(null);
              }}
              onClick={() => onSelectTab(i)}
              onAuxClick={(e) => {
                if (e.button === 1 && !tab.pinned) {
                  e.preventDefault();
                  onCloseTab(i);
                }
              }}
              onContextMenu={(e) => {
                e.preventDefault();
                e.stopPropagation();
                setTabCtx({ x: e.clientX, y: e.clientY, idx: i });
              }}
              title={title}
            >
              {tab.panes[tab.activePane].isLoading ? (
                <span className="spinner-dot" style={{ width: 13, height: 13, borderRadius: '50%', border: '2px solid var(--border)', borderTopColor: 'var(--accent)', display: 'inline-block' }} />
              ) : (
                tabIcon(loc)
              )}
              {!tab.pinned && <span className="tab-title">{title}</span>}
              {!tab.pinned && (
                <button
                  className="tab-close"
                  title="Close tab (Ctrl+W)"
                  onClick={(e) => {
                    e.stopPropagation();
                    onCloseTab(i);
                  }}
                >
                  <X size={11} />
                </button>
              )}
            </div>
          );
        })}
      </div>

      <button
        className="icon-btn"
        style={{ alignSelf: 'center', marginLeft: 4 }}
        title="New tab (Ctrl+T)"
        onClick={onNewTab}
      >
        <Plus size={14} />
      </button>

      <div
        className="titlebar-drag"
        onMouseDown={(e) => {
          if (e.button === 0 && e.detail === 1) onWindowAction('drag');
        }}
        onDoubleClick={() => onWindowAction('max')}
      />

      <div className="caption-controls">
        <button className="caption-btn" title="Minimize" onClick={() => onWindowAction('min')}>
          <Minus size={14} strokeWidth={1.5} />
        </button>
        <button
          className="caption-btn"
          title={isMaximized ? 'Restore Down' : 'Maximize'}
          onClick={() => onWindowAction('max')}
        >
          {isMaximized ? <Copy size={12} strokeWidth={1.6} /> : <Square size={12} strokeWidth={1.6} />}
        </button>
        <button className="caption-btn close" title="Close" onClick={() => onWindowAction('close')}>
          <X size={15} strokeWidth={1.6} />
        </button>
      </div>

      {tabCtx && (
        <div
          className="fluent-menu"
          style={{ left: Math.min(tabCtx.x, window.innerWidth - 220), top: tabCtx.y }}
          onClick={(e) => e.stopPropagation()}
        >
          <button className="menu-row" onClick={() => { onTabCommand(tabCtx.idx, 'NewTab'); setTabCtx(null); }}>
            <span>New tab</span><span className="menu-shortcut">Ctrl+T</span>
          </button>
          <button className="menu-row" onClick={() => { onTabCommand(tabCtx.idx, 'DuplicateTab'); setTabCtx(null); }}>
            <span>Duplicate tab</span>
          </button>
          <button className="menu-row" onClick={() => { onTogglePinTab(tabCtx.idx); setTabCtx(null); }}>
            <span>{tabs[tabCtx.idx]?.pinned ? 'Unpin tab' : 'Pin tab'}</span>
          </button>
          {!tabs[tabCtx.idx]?.pinned && (
            <button className="menu-row" onClick={() => { onCloseTab(tabCtx.idx); setTabCtx(null); }}>
              <span>Close tab</span><span className="menu-shortcut">Ctrl+W</span>
            </button>
          )}
          <button className="menu-row" onClick={() => { onTabCommand(tabCtx.idx, 'CloseOtherTabs'); setTabCtx(null); }}>
            <span>Close other tabs</span>
          </button>
          <button className="menu-row" onClick={() => { onTabCommand(tabCtx.idx, 'CloseTabsToLeft'); setTabCtx(null); }}>
            <span>Close tabs to left</span>
          </button>
          <button className="menu-row" onClick={() => { onTabCommand(tabCtx.idx, 'CloseTabsToRight'); setTabCtx(null); }}>
            <span>Close tabs to right</span>
          </button>
          <div className="menu-divider" />
          <button className="menu-row" onClick={() => { onTabCommand(tabCtx.idx, 'ReopenClosedTab'); setTabCtx(null); }}>
            <span>Reopen closed tab</span><span className="menu-shortcut">Ctrl+Shift+T</span>
          </button>
          <button className="menu-row" onClick={() => { onTabCommand(tabCtx.idx, 'MoveToNewWindow'); setTabCtx(null); }}>
            <span>Move to new window</span>
          </button>
        </div>
      )}
    </div>
  );
};
