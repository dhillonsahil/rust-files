import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { X } from 'lucide-react';
import { api, win } from './api';
import { ActionToolbar } from './components/ActionToolbar';
import { ContextMenu, ContextMenuState, HomeContextMenu } from './components/ContextMenu';
import { ActiveModal, Dialogs } from './components/Dialogs';
import { FileViews } from './components/FileViews';
import { HomeCtxTarget, HomePage } from './components/HomePage';
import { InfoPane } from './components/InfoPane';
import { Omnibar } from './components/Omnibar';
import { SettingsView } from './components/SettingsView';
import { Sidebar } from './components/Sidebar';
import { StatusBar } from './components/StatusBar';
import { TitleBar } from './components/TitleBar';
import {
  ActionDto,
  AppSettings,
  CloudDriveInfo,
  ConflictResolution,
  DriveInfo,
  FileEntry,
  FolderLayoutPref,
  FolderSortPlacement,
  GroupOption,
  LayoutMode,
  LibraryInfo,
  MillerColumn,
  PaneLocation,
  PaneState,
  PinnedFolder,
  SavedColWidths,
  SavedSession,
  SearchScope,
  SortOption,
  TabItem,
  TaskCard,
  ViewSizePreset,
  WslDistroInfo,
  fromSavedLocation,
  formatSize,
  isArchiveExt,
  isDirEntry,
  locationAddress,
  locationKey,
  sortEntries,
  toSavedLocation,
} from './types';

function makeDefaultPref(settings: AppSettings, loc: PaneLocation): FolderLayoutPref {
  if (settings.layout.sync_preferences_across_directories) return { ...settings.layout.default_pref };
  const key = locationKey(loc);
  return { ...(settings.layout.per_folder_prefs[key] ?? settings.layout.default_pref) };
}

function makeDefaultCols(): SavedColWidths {
  return { name: 290, tags: 85, git: 60, date_modified: 155, file_type: 130, size: 95 };
}

function makePane(loc: PaneLocation, settings: AppSettings): PaneState {
  return {
    id: crypto.randomUUID(),
    location: loc,
    rawEntries: [],
    entries: [],
    selected: [],
    anchorPath: null,
    history: [loc],
    historyIdx: 0,
    isLoading: false,
    isMissingFolder: false,
    error: null,
    gitState: null,
    filterText: '',
    searchInput: '',
    searchScope: 'CurrentAndSubfolders',
    pref: makeDefaultPref(settings, loc),
    colWidths: makeDefaultCols(),
    millerColumns: [],
    activeColumnPath: loc.type === 'Folder' ? loc.path : null,
    activeSearchId: null,
    inlineRename: null,
  };
}

function makeTab(loc: PaneLocation, settings: AppSettings): TabItem {
  return {
    id: crypto.randomUUID(),
    pinned: false,
    dualPane: false,
    splitOrientation: 'Vertical',
    splitRatio: 0.5,
    activePane: 0,
    panes: [makePane(loc, settings), makePane({ type: 'Home' }, settings)],
  };
}

function applyFilterSort(raw: FileEntry[], filterText: string, pref: FolderLayoutPref): FileEntry[] {
  const f = filterText.trim().toLowerCase();
  const filtered = f ? raw.filter((e) => e.name.toLowerCase().includes(f)) : raw;
  return sortEntries(filtered, pref);
}

function getSearchableEntries(p: PaneState): FileEntry[] {
  if (p.pref.layout !== 'Columns' || p.millerColumns.length === 0) return p.entries;
  const seen = new Set<string>();
  const out: FileEntry[] = [];
  for (const col of p.millerColumns) {
    for (const e of col.entries) {
      if (!seen.has(e.path)) {
        seen.add(e.path);
        out.push(e);
      }
    }
  }
  return out;
}

export const App: React.FC = () => {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [tabs, setTabs] = useState<TabItem[]>([]);
  const [activeTabIdx, setActiveTabIdx] = useState(0);
  const [closedTabs, setClosedTabs] = useState<TabItem[]>([]);
  const [shelfItems, setShelfItems] = useState<string[]>([]);
  const [showShelfPane, setShowShelfPane] = useState(false);
  const [showStatusCenter, setShowStatusCenter] = useState(false);
  const [statusCards, setStatusCards] = useState<TaskCard[]>([]);
  const [drives, setDrives] = useState<DriveInfo[]>([]);
  const [cloudDrives, setCloudDrives] = useState<CloudDriveInfo[]>([]);
  const [wslDistros, setWslDistros] = useState<WslDistroInfo[]>([]);
  const [libraries, setLibraries] = useState<LibraryInfo[]>([]);
  const [quickAccess, setQuickAccess] = useState<PinnedFolder[]>([]);
  const [recentFiles, setRecentFiles] = useState<string[]>([]);
  const [recentFolders, setRecentFolders] = useState<string[]>([]);
  const [recentSearches, setRecentSearches] = useState<string[]>([]);
  const [recycleBinCount, setRecycleBinCount] = useState(0);
  const [allActions, setAllActions] = useState<ActionDto[]>([]);
  const [dataDir, setDataDir] = useState('');
  const [cutPaths, setCutPaths] = useState<string[]>([]);
  const [canUndo, setCanUndo] = useState(false);
  const [canRedo, setCanRedo] = useState(false);
  const [isFullscreen, setIsFullscreen] = useState(false);
  const [isAlwaysOnTop, setIsAlwaysOnTop] = useState(false);
  const [isMaximized, setIsMaximized] = useState(false);
  const [modal, setModal] = useState<ActiveModal | null>(null);
  const [ctxMenu, setCtxMenu] = useState<ContextMenuState | null>(null);
  const [homeCtx, setHomeCtx] = useState<HomeCtxTarget | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const [focusPathNonce, setFocusPathNonce] = useState(0);
  const [focusSearchNonce, setFocusSearchNonce] = useState(0);

  const settingsRef = useRef(settings);
  settingsRef.current = settings;
  const tabsRef = useRef(tabs);
  tabsRef.current = tabs;
  const activeTabIdxRef = useRef(activeTabIdx);
  activeTabIdxRef.current = activeTabIdx;
  const closedTabsRef = useRef(closedTabs);
  closedTabsRef.current = closedTabs;
  const shelfItemsRef = useRef(shelfItems);
  shelfItemsRef.current = shelfItems;
  const showShelfPaneRef = useRef(showShelfPane);
  showShelfPaneRef.current = showShelfPane;
  const quickAccessRef = useRef(quickAccess);
  quickAccessRef.current = quickAccess;

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 2800);
  }, []);

  const syncTheme = useCallback(async (s: AppSettings) => {
    try {
      const [dark, winAccent] = await api.applyDwmTheme(s.appearance.theme_mode, s.appearance.backdrop_material);
      document.documentElement.setAttribute('data-theme', dark ? 'dark' : 'light');
      const accent = s.appearance.use_windows_accent ? winAccent : s.appearance.accent_color_hex;
      if (accent) document.documentElement.style.setProperty('--accent', accent);
      document.documentElement.style.setProperty('--font-size', `${s.appearance.font_size}px`);
    } catch {
      // ignore on shutdown
    }
  }, []);

  const updateHistoryFlags = useCallback(() => {
    api.getHistoryFlags().then(([u, r]) => {
      setCanUndo(u);
      setCanRedo(r);
    }).catch(() => {});
  }, []);

  const loadPaneLocation = useCallback(async (paneId: string, loc: PaneLocation, recordVisit = true) => {
    if (loc.type === 'Home' || loc.type === 'Settings') {
      setTabs((prev) =>
        prev.map((t) => ({
          ...t,
          panes: t.panes.map((p) =>
            p.id === paneId ? { ...p, isLoading: false, isMissingFolder: false, error: null, rawEntries: [], entries: [] } : p
          ) as [PaneState, PaneState],
        }))
      );
      return;
    }

    if (loc.type === 'Search') {
      const sid = crypto.randomUUID();
      setTabs((prev) =>
        prev.map((t) => ({
          ...t,
          panes: t.panes.map((p) =>
            p.id === paneId ? { ...p, isLoading: true, isMissingFolder: false, error: null, rawEntries: [], entries: [], activeSearchId: sid } : p
          ) as [PaneState, PaneState],
        }))
      );
      await api.startSearch(sid, loc.root, loc.query, loc.scope);
      return;
    }

    const locStr = loc.type === 'Folder' ? loc.path : loc.type === 'RecycleBin' ? 'RecycleBin' : `tag://${loc.uid}`;
    setTabs((prev) =>
      prev.map((t) => ({
        ...t,
        panes: t.panes.map((p) => (p.id === paneId ? { ...p, isLoading: true, error: null } : p)) as [PaneState, PaneState],
      }))
    );

    try {
      const res = await api.readDirectory(locStr, recordVisit);
      setTabs((prev) =>
        prev.map((t) => ({
          ...t,
          panes: t.panes.map((p) => {
            if (p.id !== paneId) return p;
            const sorted = applyFilterSort(res.entries, p.filterText, p.pref);
            const cols: MillerColumn[] = loc.type === 'Folder'
              ? [{ folder: loc.path, entries: sorted, selectedChild: null, isLoading: false }]
              : [];
            return {
              ...p,
              isLoading: false,
              isMissingFolder: res.isMissing,
              error: res.error,
              rawEntries: res.entries,
              entries: sorted,
              gitState: res.gitState,
              millerColumns: p.pref.layout === 'Columns' ? cols : p.millerColumns,
              activeColumnPath: loc.type === 'Folder' ? loc.path : p.activeColumnPath,
            };
          }) as [PaneState, PaneState],
        }))
      );
      if (loc.type === 'Folder' && !res.isMissing) {
        api.watchFolder(loc.path);
        if (recordVisit) {
          setRecentFolders((prev) => [loc.path, ...prev.filter((x) => x.toLowerCase() !== loc.path.toLowerCase())].slice(0, 18));
        }
      }
      updateHistoryFlags();
    } catch (e) {
      setTabs((prev) =>
        prev.map((t) => ({
          ...t,
          panes: t.panes.map((p) => (p.id === paneId ? { ...p, isLoading: false, error: String(e) } : p)) as [PaneState, PaneState],
        }))
      );
    }
  }, [updateHistoryFlags]);

  const serializeSession = useCallback((): SavedSession | null => {
    const s = settingsRef.current;
    if (!s) return null;
    const toSavedPane = (p: PaneState) => ({
      location: toSavedLocation(p.location),
      history: p.history.map(toSavedLocation),
      history_index: p.historyIdx,
      pref: p.pref,
      col_widths: p.colWidths,
      filter_text: p.filterText,
      search_input: p.searchInput,
      search_scope: p.searchScope,
      selected_paths: p.selected,
    });
    const toSavedTab = (t: TabItem) => ({
      pinned: t.pinned,
      dual_pane: t.dualPane,
      split_orientation: t.splitOrientation,
      split_ratio: t.splitRatio,
      active_pane: t.activePane,
      panes: [toSavedPane(t.panes[0]), toSavedPane(t.panes[1])] as [ReturnType<typeof toSavedPane>, ReturnType<typeof toSavedPane>],
    });
    return {
      schema_version: 1,
      active_tab_index: activeTabIdxRef.current,
      tabs: tabsRef.current.map(toSavedTab),
      closed_tabs: closedTabsRef.current.map(toSavedTab),
      shelf_items: shelfItemsRef.current,
      show_shelf_pane: showShelfPaneRef.current,
      last_previewed_path: null,
      info_pane_enabled: s.info_pane.is_enabled,
      info_pane_tab: s.info_pane.selected_tab,
      info_pane_pos: s.info_pane.position,
      info_pane_width: s.info_pane.width_px,
      info_pane_height: s.info_pane.height_px,
    };
  }, []);

  // Initial bootstrap + Tauri event wiring
  useEffect(() => {
    let disposed = false;
    api.bootstrap().then((b) => {
      if (disposed) return;
      setSettings(b.settings);
      setDrives(b.drives);
      setCloudDrives(b.cloudDrives);
      setWslDistros(b.wslDistros);
      setLibraries(b.libraries);
      setQuickAccess(b.quickAccess);
      setRecentFiles(b.recentFiles);
      setRecentFolders(b.recentFolders);
      setRecentSearches(b.recentSearches);
      setRecycleBinCount(b.recycleBinCount);
      setAllActions(b.allActions);
      setDataDir(b.dataDir);
      syncTheme(b.settings);
      win.isMaximized().then(setIsMaximized).catch(() => {});

      const restorePane = (sp: SavedSession['tabs'][0]['panes'][0]): PaneState => {
        const loc = fromSavedLocation(sp.location);
        const hist = sp.history.length > 0 ? sp.history.map(fromSavedLocation) : [loc];
        return {
          id: crypto.randomUUID(),
          location: loc,
          rawEntries: [],
          entries: [],
          selected: sp.selected_paths,
          anchorPath: sp.selected_paths[0] ?? null,
          history: hist,
          historyIdx: Math.min(sp.history_index, hist.length - 1),
          isLoading: false,
          isMissingFolder: false,
          error: null,
          gitState: null,
          filterText: sp.filter_text,
          searchInput: sp.search_input,
          searchScope: sp.search_scope,
          pref: sp.pref,
          colWidths: sp.col_widths,
          millerColumns: [],
          activeColumnPath: loc.type === 'Folder' ? loc.path : null,
          activeSearchId: null,
          inlineRename: null,
        };
      };

      let initialTabs: TabItem[] = [];
      let initIdx = 0;
      if (b.initialPath) {
        initialTabs = [makeTab({ type: 'Folder', path: b.initialPath }, b.settings)];
      } else if (b.settings.general.continue_last_session && b.savedSession && b.savedSession.tabs.length > 0) {
        initialTabs = b.savedSession.tabs.map((st) => ({
          id: crypto.randomUUID(),
          pinned: st.pinned,
          dualPane: st.dual_pane,
          splitOrientation: st.split_orientation,
          splitRatio: st.split_ratio,
          activePane: st.active_pane === 1 ? 1 : 0,
          panes: [restorePane(st.panes[0]), restorePane(st.panes[1])],
        }));
        initIdx = Math.min(b.savedSession.active_tab_index, initialTabs.length - 1);
        setShelfItems(b.savedSession.shelf_items);
        setShowShelfPane(b.savedSession.show_shelf_pane);
      } else if (b.settings.general.open_specific_page_on_startup && b.settings.general.startup_path) {
        initialTabs = [makeTab({ type: 'Folder', path: b.settings.general.startup_path }, b.settings)];
      } else {
        initialTabs = [makeTab({ type: 'Home' }, b.settings)];
      }

      setTabs(initialTabs);
      setActiveTabIdx(initIdx);

      for (const t of initialTabs) {
        loadPaneLocation(t.panes[0].id, t.panes[0].location, false);
        if (t.dualPane) loadPaneLocation(t.panes[1].id, t.panes[1].location, false);
      }
    });

    const unlistenSearch = listen<{ searchId: string; entries: FileEntry[]; done: boolean }>('search-chunk', (ev) => {
      const { searchId, entries, done } = ev.payload;
      setTabs((prev) =>
        prev.map((t) => ({
          ...t,
          panes: t.panes.map((p) => {
            if (p.activeSearchId !== searchId) return p;
            const nextRaw = entries.length > 0 ? [...p.rawEntries, ...entries] : p.rawEntries;
            return {
              ...p,
              rawEntries: nextRaw,
              entries: applyFilterSort(nextRaw, p.filterText, p.pref),
              isLoading: !done,
            };
          }) as [PaneState, PaneState],
        }))
      );
    });

    const unlistenTasks = listen<TaskCard>('task-update', (ev) => {
      const card = ev.payload;
      setStatusCards((prev) => {
        const idx = prev.findIndex((c) => c.taskId === card.taskId);
        const prevStatus = idx >= 0 ? prev[idx].status : null;
        if (card.status === 'Failed' && prevStatus !== 'Failed') {
          showToast(card.error ? `${card.title}: ${card.error}` : `${card.title} failed`);
        } else if (card.status === 'Success' && prevStatus === 'InProgress' && (card.kind === 'Extract' || card.kind === 'Archive')) {
          showToast(`${card.title} complete`);
        }
        if (idx >= 0) {
          const copy = [...prev];
          copy[idx] = card;
          return copy;
        }
        return [card, ...prev].slice(0, 20);
      });
    });

    const unlistenFs = listen<string>('folder-changed', (ev) => {
      const changed = ev.payload.toLowerCase();
      const curTab = tabsRef.current[activeTabIdxRef.current];
      if (!curTab) return;
      for (const p of curTab.panes) {
        if (p.location.type === 'Folder' && p.location.path.toLowerCase() === changed) {
          loadPaneLocation(p.id, p.location, false);
        }
      }
    });

    const timer = setInterval(() => {
      const s = serializeSession();
      if (s) api.saveSession(s);
    }, 10000);

    const onUnload = () => {
      const s = serializeSession();
      if (s) api.saveSession(s);
    };
    window.addEventListener('beforeunload', onUnload);
    const onGlobalCtx = (e: MouseEvent) => {
      const target = e.target as HTMLElement | null;
      const isTextInput = target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);
      const hasSel = !!(window.getSelection()?.toString() && target?.closest('.selectable'));
      if (!isTextInput && !hasSel) {
        e.preventDefault();
      }
    };
    window.addEventListener('contextmenu', onGlobalCtx);

    return () => {
      disposed = true;
      unlistenSearch.then((f) => f());
      unlistenTasks.then((f) => f());
      unlistenFs.then((f) => f());
      clearInterval(timer);
      window.removeEventListener('beforeunload', onUnload);
      window.removeEventListener('contextmenu', onGlobalCtx);
    };
  }, [loadPaneLocation, serializeSession, syncTheme]);

  // Helper getters
  const activeTab = tabs[activeTabIdx];
  const activePane = activeTab ? activeTab.panes[activeTab.activePane] : null;

  const updateActivePane = useCallback((fn: (p: PaneState) => PaneState) => {
    setTabs((prev) =>
      prev.map((t, ti) => {
        if (ti !== activeTabIdxRef.current) return t;
        const ap = t.activePane;
        const nextPanes: [PaneState, PaneState] = ap === 0 ? [fn(t.panes[0]), t.panes[1]] : [t.panes[0], fn(t.panes[1])];
        return { ...t, panes: nextPanes };
      })
    );
  }, []);

  const navigateTo = useCallback((loc: PaneLocation, paneOverride?: 0 | 1) => {
    const s = settingsRef.current;
    const t = tabsRef.current[activeTabIdxRef.current];
    if (!s || !t) return;
    const targetIdx = paneOverride ?? t.activePane;
    const pane = t.panes[targetIdx];
    const nextHist = pane.history.slice(0, pane.historyIdx + 1);
    nextHist.push(loc);
    const nextPref = makeDefaultPref(s, loc);

    setTabs((prev) =>
      prev.map((tb, ti) => {
        if (ti !== activeTabIdxRef.current) return tb;
        const updated: PaneState = {
          ...tb.panes[targetIdx],
          location: loc,
          history: nextHist,
          historyIdx: nextHist.length - 1,
          selected: [],
          anchorPath: null,
          pref: nextPref,
          inlineRename: null,
          activeColumnPath: loc.type === 'Folder' ? loc.path : null,
        };
        const panes: [PaneState, PaneState] = targetIdx === 0 ? [updated, tb.panes[1]] : [tb.panes[0], updated];
        return { ...tb, panes };
      })
    );
    loadPaneLocation(pane.id, loc, true);
  }, [loadPaneLocation]);

  const openNewTab = useCallback((loc: PaneLocation) => {
    const s = settingsRef.current;
    if (!s) return;
    const newTab = makeTab(loc, s);
    setTabs((prev) => [...prev, newTab]);
    if (s.general.always_switch_to_new_tab) {
      setActiveTabIdx(tabsRef.current.length);
    }
    loadPaneLocation(newTab.panes[0].id, loc, true);
  }, [loadPaneLocation]);

  const closeTabAt = useCallback((idx: number) => {
    if (tabsRef.current.length <= 1) {
      navigateTo({ type: 'Home' });
      return;
    }
    const removed = tabsRef.current[idx];
    if (removed) setClosedTabs((prev) => [removed, ...prev].slice(0, 20));
    setTabs((prev) => prev.filter((_, i) => i !== idx));
    setActiveTabIdx((cur) => (cur >= tabsRef.current.length - 1 ? Math.max(0, tabsRef.current.length - 2) : cur));
  }, [navigateTo]);

  const refreshActivePane = useCallback(async () => {
    const t = tabsRef.current[activeTabIdxRef.current];
    if (!t) return;
    const p = t.panes[t.activePane];
    if (p.pref.layout === 'Columns' && p.millerColumns.length > 0) {
      const updatedCols: MillerColumn[] = await Promise.all(
        p.millerColumns.map(async (col) => {
          const res = await api.readDirectory(col.folder, false);
          return {
            ...col,
            entries: applyFilterSort(res.entries, '', p.pref),
          };
        })
      );
      updateActivePane((cur) => ({ ...cur, millerColumns: updatedCols }));
    } else {
      loadPaneLocation(p.id, p.location, false);
    }
    api.refreshCatalogs().then((cat: Record<string, unknown>) => {
      if (Array.isArray(cat.drives)) setDrives(cat.drives as DriveInfo[]);
      if (typeof cat.recycleBinCount === 'number') setRecycleBinCount(cat.recycleBinCount);
    });
  }, [loadPaneLocation, updateActivePane]);

  const performTransfer = useCallback(async (sources: string[], destDir: string, isMove: boolean, policy?: ConflictResolution) => {
    if (!sources.length || !destDir) return;
    if (!policy) {
      const conflicts = await api.checkConflicts(sources, destDir);
      if (conflicts.length > 0) {
        setModal({ kind: 'conflict', sources, destDir, isMove, conflicts });
        return;
      }
      policy = 'KeepBoth';
    }
    if (isMove) setCutPaths([]);
    await api.transferItems(sources, destDir, isMove, policy);
    setTimeout(refreshActivePane, 300);
  }, [refreshActivePane]);

  const openEntry = useCallback(async (entry: FileEntry) => {
    if (isDirEntry(entry) || entry.is_archive || isArchiveExt(entry.extension)) {
      if (settingsRef.current?.folders.open_folders_in_new_tab) {
        openNewTab({ type: 'Folder', path: entry.path });
      } else {
        navigateTo({ type: 'Folder', path: entry.path });
      }
    } else {
      try {
        const resolved = await api.openItem(entry.path);
        if (resolved) navigateTo({ type: 'Folder', path: resolved });
      } catch (e) {
        showToast(String(e));
      }
    }
  }, [navigateTo, openNewTab, showToast]);

  // Miller Column click -> keeps activeColumnPath & updates pane.selected so Cut/Copy/Rename/New work cleanly!
  const handleMillerClick = useCallback(async (colIdx: number, entry: FileEntry) => {
    const t = tabsRef.current[activeTabIdxRef.current];
    if (!t) return;
    const p = t.panes[t.activePane];
    const colFolder = p.millerColumns[colIdx]?.folder ?? null;
    updateActivePane((cur) => ({
      ...cur,
      selected: [entry.path],
      anchorPath: entry.path,
      activeColumnPath: isDirEntry(entry) ? entry.path : colFolder,
      millerColumns: cur.millerColumns.slice(0, colIdx + 1).map((c, idx) =>
        idx === colIdx ? { ...c, selectedChild: entry.path } : c
      ),
    }));

    if (isDirEntry(entry)) {
      const res = await api.readDirectory(entry.path, false);
      updateActivePane((cur) => {
        const nextCols = cur.millerColumns.slice(0, colIdx + 1);
        nextCols.push({
          folder: entry.path,
          entries: applyFilterSort(res.entries, '', cur.pref),
          selectedChild: null,
          isLoading: false,
        });
        return { ...cur, millerColumns: nextCols, activeColumnPath: entry.path };
      });
    }
  }, [updateActivePane]);

  const updateSettings = useCallback((next: AppSettings) => {
    setSettings(next);
    api.saveSettings(next);
    syncTheme(next);
  }, [syncTheme]);

  const isPinnedPath = useCallback((path: string) => {
    const s = settingsRef.current;
    if (!s) return false;
    const low = path.toLowerCase();
    const isDefault = quickAccessRef.current.some((q) => q.path.toLowerCase() === low);
    const unpinned = (s.general.unpinned_default_paths ?? []).some((p) => p.toLowerCase() === low);
    if (isDefault && !unpinned) return true;
    return s.general.pinned_folders.some((p) => p.path.toLowerCase() === low);
  }, []);

  const togglePinPath = useCallback((path: string, customName?: string) => {
    const s = settingsRef.current;
    if (!s) return;
    const low = path.toLowerCase();
    const isDefault = quickAccessRef.current.some((q) => q.path.toLowerCase() === low);
    const unpinned = [...(s.general.unpinned_default_paths ?? [])];
    const pinned = [...s.general.pinned_folders];
    const currentlyPinned = isPinnedPath(path);

    if (currentlyPinned) {
      if (isDefault && !unpinned.some((p) => p.toLowerCase() === low)) {
        unpinned.push(path);
      }
      const nextPinned = pinned.filter((p) => p.path.toLowerCase() !== low);
      updateSettings({ ...s, general: { ...s.general, pinned_folders: nextPinned, unpinned_default_paths: unpinned } });
      showToast('Unpinned from Quick Access & Sidebar');
    } else {
      const nextUnpinned = unpinned.filter((p) => p.toLowerCase() !== low);
      if (!isDefault && !pinned.some((p) => p.path.toLowerCase() === low)) {
        const cleanName = customName || path.replace(/[\\/]+$/, '').split(/[\\/]/).pop() || path;
        pinned.push({ name: cleanName, path, icon_hint: null });
      }
      updateSettings({ ...s, general: { ...s.general, pinned_folders: pinned, unpinned_default_paths: nextUnpinned } });
      showToast('Pinned to Quick Access & Sidebar');
    }
  }, [isPinnedPath, showToast, updateSettings]);

  // Unified command executor (works across Toolbar, Context Menus, Command Palette & Keyboard Shortcuts!)
  const executeCommand = useCallback(async (cmd: string, targetDirOverride?: string) => {
    const t = tabsRef.current[activeTabIdxRef.current];
    const s = settingsRef.current;
    if (!t || !s) return;
    const p = t.panes[t.activePane];
    const dirTarget =
      targetDirOverride ||
      (p.pref.layout === 'Columns' && p.activeColumnPath ? p.activeColumnPath : null) ||
      (p.location.type === 'Folder' ? p.location.path : null);
    const selPaths = p.selected;
    const selEntries = getSearchableEntries(p).filter((e) => selPaths.includes(e.path));

    switch (cmd) {
      case 'NewTab': openNewTab({ type: 'Home' }); break;
      case 'CloseSelectedTab': closeTabAt(activeTabIdxRef.current); break;
      case 'DuplicateTab': openNewTab(p.location); break;
      case 'ReopenClosedTab': {
        const last = closedTabs[0];
        if (last) {
          setClosedTabs((c) => c.slice(1));
          setTabs((prev) => [...prev, last]);
          setActiveTabIdx(tabsRef.current.length);
        }
        break;
      }
      case 'NextTab': if (tabs.length > 1) setActiveTabIdx((i) => (i + 1) % tabs.length); break;
      case 'PreviousTab': if (tabs.length > 1) setActiveTabIdx((i) => (i + tabs.length - 1) % tabs.length); break;
      case 'CloseOtherTabs': setTabs([t]); setActiveTabIdx(0); break;
      case 'CloseTabsToLeft': setTabs((prev) => prev.slice(activeTabIdxRef.current)); setActiveTabIdx(0); break;
      case 'CloseTabsToRight': setTabs((prev) => prev.slice(0, activeTabIdxRef.current + 1)); break;
      case 'NewWindow': api.spawnNewWindow(dirTarget); break;
      case 'NavigateBack': {
        if (p.historyIdx > 0) {
          const ni = p.historyIdx - 1;
          const loc = p.history[ni];
          updateActivePane((cur) => ({ ...cur, historyIdx: ni, location: loc, selected: [] }));
          loadPaneLocation(p.id, loc, false);
        }
        break;
      }
      case 'NavigateForward': {
        if (p.historyIdx + 1 < p.history.length) {
          const ni = p.historyIdx + 1;
          const loc = p.history[ni];
          updateActivePane((cur) => ({ ...cur, historyIdx: ni, location: loc, selected: [] }));
          loadPaneLocation(p.id, loc, false);
        }
        break;
      }
      case 'NavigateUp': {
        if (p.location.type === 'Folder') {
          const clean = p.location.path.replace(/[\\]+$/, '');
          if (!/^[A-Za-z]:$/.test(clean)) {
            const par = clean.replace(/[\\/][^\\/]+$/, '');
            if (par) navigateTo({ type: 'Folder', path: /^[A-Za-z]:$/.test(par) ? par + '\\' : par });
          }
        } else if (p.location.type === 'Search') {
          navigateTo({ type: 'Folder', path: p.location.root });
        } else if (p.location.type === 'Tag') {
          navigateTo({ type: 'Home' });
        }
        break;
      }
      case 'NavigateHome': navigateTo({ type: 'Home' }); break;
      case 'RefreshItems': refreshActivePane(); break;
      case 'EditPath': setFocusPathNonce((n) => n + 1); break;
      case 'FocusSearch': setFocusSearchNonce((n) => n + 1); break;
      case 'OpenCommandPalette': setModal({ kind: 'commandPalette', query: '' }); break;
      case 'OpenSettings': openNewTab({ type: 'Settings' }); break;
      case 'ToggleSidebar': {
        const nextOpen = !s.appearance.is_sidebar_open;
        updateSettings({
          ...s,
          appearance: {
            ...s.appearance,
            is_sidebar_open: nextOpen,
            sidebar_mode: nextOpen ? 'Expanded' : 'Hidden',
          },
        });
        break;
      }
      case 'ToggleInfoPane':
        updateSettings({ ...s, info_pane: { ...s.info_pane, is_enabled: !s.info_pane.is_enabled } });
        break;
      case 'TogglePreviewPane':
        updateSettings({ ...s, info_pane: { ...s.info_pane, is_enabled: true, selected_tab: 'Preview' } });
        break;
      case 'ToggleShelfPane': setShowShelfPane((v) => !v); break;
      case 'ToggleDualPane':
        setTabs((prev) =>
          prev.map((tb, i) => (i === activeTabIdxRef.current ? { ...tb, dualPane: !tb.dualPane, activePane: !tb.dualPane ? tb.activePane : 0 } : tb))
        );
        break;
      case 'FocusOtherPane':
        setTabs((prev) =>
          prev.map((tb, i) => (i === activeTabIdxRef.current && tb.dualPane ? { ...tb, activePane: tb.activePane === 0 ? 1 : 0 } : tb))
        );
        break;
      case 'ToggleFilterHeader':
        updateSettings({ ...s, appearance: { ...s.appearance, show_filter_header: !s.appearance.show_filter_header } });
        break;
      case 'ToggleHiddenItems': {
        const next = { ...s, folders: { ...s.folders, show_hidden_items: !s.folders.show_hidden_items } };
        updateSettings(next);
        setTimeout(refreshActivePane, 60);
        break;
      }
      case 'ToggleFileExtensions':
        updateSettings({ ...s, folders: { ...s.folders, show_file_extensions: !s.folders.show_file_extensions } });
        break;
      case 'ToggleAppTheme': {
        const nextMode = s.appearance.theme_mode === 'Dark' ? 'Light' : 'Dark';
        updateSettings({ ...s, appearance: { ...s.appearance, theme_mode: nextMode } });
        break;
      }
      case 'ToggleFullScreen': {
        const next = !isFullscreen;
        setIsFullscreen(next);
        win.setFullscreen(next);
        break;
      }
      case 'OpenItem': if (selEntries[0]) openEntry(selEntries[0]); break;
      case 'OpenSelectionInNewTab': if (selEntries[0] && isDirEntry(selEntries[0])) openNewTab({ type: 'Folder', path: selEntries[0].path }); break;
      case 'OpenSelectionInNewWindow': if (selEntries[0]) api.spawnNewWindow(selEntries[0].path); break;
      case 'OpenSelectionInOtherPane':
        if (selEntries[0] && isDirEntry(selEntries[0])) {
          const other: 0 | 1 = t.activePane === 0 ? 1 : 0;
          setTabs((prev) => prev.map((tb, i) => (i === activeTabIdxRef.current ? { ...tb, dualPane: true } : tb)));
          navigateTo({ type: 'Folder', path: selEntries[0].path }, other);
        }
        break;
      case 'SelectAll': updateActivePane((cur) => ({ ...cur, selected: cur.entries.map((e) => e.path) })); break;
      case 'ClearSelection': updateActivePane((cur) => ({ ...cur, selected: [], inlineRename: null })); break;
      case 'CopyItem':
        if (selPaths.length > 0) {
          setCutPaths([]);
          await api.clipboardCopy(selPaths, false);
          showToast(`Copied ${selPaths.length} item(s)`);
        }
        break;
      case 'CutItem':
        if (selPaths.length > 0) {
          setCutPaths(selPaths);
          await api.clipboardCopy(selPaths, true);
          showToast(`Cut ${selPaths.length} item(s)`);
        }
        break;
      case 'PasteItem':
        if (dirTarget) {
          const clip = await api.clipboardPasteRead();
          if (clip && clip[0].length > 0) {
            await performTransfer(clip[0], dirTarget, clip[1]);
          }
        }
        break;
      case 'PasteItemAsShortcut':
        if (dirTarget) {
          await api.pasteAsShortcut(dirTarget);
          refreshActivePane();
        }
        break;
      case 'CopyPath': {
        const txt = selPaths.length > 0 ? selPaths.join('\n') : locationAddress(p.location);
        await api.copyText(txt);
        showToast('Path copied to clipboard');
        break;
      }
      case 'Rename':
        if (selEntries.length === 1) {
          updateActivePane((cur) => ({ ...cur, inlineRename: { path: selEntries[0].path, name: selEntries[0].name } }));
        } else if (selEntries.length > 1) {
          setModal({ kind: 'bulkRename', items: selEntries.map((e) => [e.path, isDirEntry(e)]) });
        }
        break;
      case 'BulkRename':
        if (selEntries.length > 0) {
          setModal({ kind: 'bulkRename', items: selEntries.map((e) => [e.path, isDirEntry(e)]) });
        }
        break;
      case 'CreateFolder': if (dirTarget) setModal({ kind: 'addItem', parentDir: dirTarget, itemKind: 'folder', name: 'New folder', target: '', args: '' }); break;
      case 'CreateFile': if (dirTarget) setModal({ kind: 'addItem', parentDir: dirTarget, itemKind: 'file', name: 'New file.txt', target: '', args: '' }); break;
      case 'CreateShortcut': if (dirTarget) setModal({ kind: 'addItem', parentDir: dirTarget, itemKind: 'shortcut', name: 'New Shortcut', target: '', args: '' }); break;
      case 'CreateFolderWithSelection':
        if (dirTarget && selPaths.length > 0) {
          await api.createFolderWithSelection(dirTarget, selPaths);
          setTimeout(refreshActivePane, 300);
        }
        break;
      case 'DeleteItem':
      case 'DeleteItemPermanently': {
        if (selPaths.length === 0) break;
        const forcePerm = cmd === 'DeleteItemPermanently' || p.location.type === 'RecycleBin';
        if (s.folders.delete_confirmation_policy === 'Always' || (s.folders.delete_confirmation_policy === 'PermanentOnly' && forcePerm)) {
          setModal({ kind: 'confirmDelete', paths: selPaths, permanent: forcePerm });
        } else {
          await api.deleteItems(selPaths, forcePerm);
          refreshActivePane();
        }
        break;
      }
      case 'RestoreRecycleBin': {
        const pairs: [string, string][] = selEntries.filter((e) => e.shortcut_target).map((e) => [e.path, e.shortcut_target!]);
        if (pairs.length > 0) {
          await api.restoreRecycleItems(pairs);
          refreshActivePane();
        }
        break;
      }
      case 'RestoreAllRecycleBin': {
        const pairs: [string, string][] = p.entries.filter((e) => e.shortcut_target).map((e) => [e.path, e.shortcut_target!]);
        if (pairs.length > 0) {
          await api.restoreRecycleItems(pairs);
          refreshActivePane();
        }
        break;
      }
      case 'EmptyRecycleBin': await api.emptyRecycleBin(); refreshActivePane(); break;
      case 'Undo': if (await api.undo()) { refreshActivePane(); showToast('Undid last action'); } break;
      case 'Redo': if (await api.redo()) { refreshActivePane(); showToast('Redid action'); } break;
      case 'OpenProperties': {
        const target = selPaths[0] || dirTarget;
        if (target) setModal({ kind: 'properties', path: target });
        break;
      }
      case 'PropertiesForDir': if (dirTarget) setModal({ kind: 'properties', path: dirTarget }); break;
      case 'OpenClassicProperties': {
        const target = selPaths[0] || dirTarget;
        if (target) api.openClassicProperties(target);
        break;
      }
      case 'ShowMoreOptions': if (selPaths[0]) api.showNativeShellMenu(selPaths[0]); break;
      case 'RunAsAdmin': if (selPaths[0]) api.runAsAdmin(selPaths[0]); break;
      case 'OpenWith': if (selPaths[0]) api.openWith(selPaths[0]); break;
      case 'EditInNotepad': if (selPaths[0]) api.editNotepad(selPaths[0]); break;
      case 'RunWithPowerShell': if (selPaths[0]) api.runPs1(selPaths[0]); break;
      case 'OpenTerminal': if (dirTarget) api.openTerminal(dirTarget, false); break;
      case 'OpenInIDE': if (dirTarget) api.openIde(dirTarget); break;
      case 'OpenInExplorer': {
        const target = selPaths[0] || dirTarget;
        if (target) api.openInExplorer(target);
        break;
      }
      case 'AddToShelf':
        setShelfItems((prev) => [...new Set([...prev, ...selPaths])]);
        setShowShelfPane(true);
        break;
      case 'PinToSidebar': {
        const dirs = selEntries.filter(isDirEntry).map((e) => e.path);
        const toPin = dirs.length > 0 ? dirs : dirTarget ? [dirTarget] : [];
        for (const d of toPin) {
          togglePinPath(d);
        }
        break;
      }
      case 'RotateLeft':
      case 'RotateRight':
        if (selPaths.length > 0) {
          await api.rotateImages(selPaths, cmd === 'RotateLeft');
          refreshActivePane();
        }
        break;
      case 'SetAsWallpaper':
        if (selPaths[0]) {
          await api.setWallpaper(selPaths[0]);
          showToast('Desktop wallpaper updated');
        }
        break;
      case 'CompressIntoArchive':
        if (dirTarget && selPaths.length > 0) {
          setModal({
            kind: 'createArchive',
            sources: selPaths,
            destDir: dirTarget,
            defaultName: selEntries.length === 1 ? selEntries[0].name.replace(/\.[^.]+$/, '') : 'Archive',
          });
        }
        break;
      case 'CompressIntoZip':
      case 'CompressIntoSevenZip':
        if (dirTarget && selPaths.length > 0) {
          const ext = cmd === 'CompressIntoSevenZip' ? '7z' : 'zip';
          const fmt = cmd === 'CompressIntoSevenZip' ? 'SevenZip' : 'Zip';
          const base = selEntries.length === 1 ? selEntries[0].name.replace(/\.[^.]+$/, '') : 'Archive';
          await api.compressArchive(selPaths, `${dirTarget}\\${base}.${ext}`, fmt, 'Normal', '');
        }
        break;
      case 'DecompressArchive':
        if (selPaths[0]) {
          const par = selPaths[0].replace(/[\\/][^\\/]+$/, '');
          const stem = selPaths[0].split(/[\\/]/).pop()?.replace(/\.[^.]+$/, '') || 'Extracted';
          setModal({ kind: 'extractArchive', archivePath: selPaths[0], destDir: `${par}\\${stem}` });
        }
        break;
      case 'DecompressArchiveHere':
        if (selPaths[0]) await api.extractArchive(selPaths[0], selPaths[0].replace(/[\\/][^\\/]+$/, ''), false, '');
        break;
      case 'DecompressArchiveHereSmart':
        if (selPaths[0]) await api.extractArchive(selPaths[0], '', true, '');
        break;
      case 'GitNewBranch':
        if (p.gitState) setModal({ kind: 'gitBranch', repoRoot: p.gitState.root });
        break;
      case 'GitClone':
        if (dirTarget) setModal({ kind: 'gitClone', destParent: dirTarget });
        break;
      case 'RemoveTags':
        if (selPaths.length > 0) {
          await api.setFileTags(selPaths, []);
          refreshActivePane();
        }
        break;
      case 'LayoutDetails': setActiveLayout('Details'); break;
      case 'LayoutList': setActiveLayout('List'); break;
      case 'LayoutCards': setActiveLayout('Cards'); break;
      case 'LayoutGrid': setActiveLayout('Grid'); break;
      case 'LayoutColumns': setActiveLayout('Columns'); break;
      case 'LayoutGallery': setActiveLayout('Gallery'); break;
    }
  }, [closedTabs, isFullscreen, loadPaneLocation, navigateTo, openEntry, openNewTab, performTransfer, refreshActivePane, showToast, tabs.length, togglePinPath, updateActivePane, updateSettings]);

  const setActiveLayout = useCallback((mode: LayoutMode) => {
    const s = settingsRef.current;
    const t = tabsRef.current[activeTabIdxRef.current];
    if (!s || !t) return;
    const p = t.panes[t.activePane];
    const nextPref = { ...p.pref, layout: mode };
    const key = locationKey(p.location);
    const nextSettings: AppSettings = {
      ...s,
      layout: {
        ...s.layout,
        default_pref: s.layout.sync_preferences_across_directories ? nextPref : s.layout.default_pref,
        per_folder_prefs: { ...s.layout.per_folder_prefs, [key]: nextPref },
      },
    };
    updateSettings(nextSettings);
    updateActivePane((cur) => ({
      ...cur,
      pref: nextPref,
      millerColumns:
        mode === 'Columns' && cur.location.type === 'Folder' && cur.millerColumns.length === 0
          ? [{ folder: cur.location.path, entries: cur.entries, selectedChild: null, isLoading: false }]
          : cur.millerColumns,
    }));
  }, [updateActivePane, updateSettings]);

  // Complete Windows + Files keyboard shortcuts handler
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const inInput = target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);

      if (e.key === 'Escape') {
        if (ctxMenu) { setCtxMenu(null); return; }
        if (homeCtx) { setHomeCtx(null); return; }
        if (modal) { setModal(null); return; }
        if (!inInput) { executeCommand('ClearSelection'); return; }
      }
      if (inInput || modal) return;

      const ctrl = e.ctrlKey || e.metaKey;
      const alt = e.altKey;
      const shift = e.shiftKey;

      if (ctrl && shift && (e.key === 'P' || e.key === 'p')) { e.preventDefault(); executeCommand('OpenCommandPalette'); }
      else if (ctrl && !shift && (e.key === 'k' || e.key === 'K')) { e.preventDefault(); executeCommand('OpenCommandPalette'); }
      else if (ctrl && !shift && (e.key === 't' || e.key === 'T')) { e.preventDefault(); executeCommand('NewTab'); }
      else if (ctrl && shift && (e.key === 'T' || e.key === 't')) { e.preventDefault(); executeCommand('ReopenClosedTab'); }
      else if (ctrl && !shift && (e.key === 'w' || e.key === 'W')) { e.preventDefault(); executeCommand('CloseSelectedTab'); }
      else if (ctrl && !shift && (e.key === 'n' || e.key === 'N')) { e.preventDefault(); executeCommand('NewWindow'); }
      else if (ctrl && shift && (e.key === 'N' || e.key === 'n')) { e.preventDefault(); executeCommand('CreateFolder'); }
      else if (ctrl && !shift && (e.key === 'l' || e.key === 'L')) { e.preventDefault(); executeCommand('EditPath'); }
      else if (ctrl && !shift && (e.key === 'e' || e.key === 'E')) { e.preventDefault(); executeCommand('FocusSearch'); }
      else if (ctrl && shift && (e.key === 'E' || e.key === 'e')) { e.preventDefault(); executeCommand('OpenInExplorer'); }
      else if (ctrl && (e.key === 'f' || e.key === 'F')) { e.preventDefault(); executeCommand('ToggleFilterHeader'); }
      else if (ctrl && !shift && (e.key === 'b' || e.key === 'B')) { e.preventDefault(); executeCommand('ToggleSidebar'); }
      else if (ctrl && shift && (e.key === 'B' || e.key === 'b')) { e.preventDefault(); executeCommand('ToggleShelfPane'); }
      else if (ctrl && !shift && (e.key === 'p' || e.key === 'P')) { e.preventDefault(); executeCommand('ToggleInfoPane'); }
      else if (alt && (e.key === 'p' || e.key === 'P')) { e.preventDefault(); executeCommand('TogglePreviewPane'); }
      else if (ctrl && shift && (e.key === 'S' || e.key === 's')) { e.preventDefault(); executeCommand('ToggleDualPane'); }
      else if (ctrl && !shift && (e.key === 'h' || e.key === 'H')) { e.preventDefault(); executeCommand('ToggleHiddenItems'); }
      else if (ctrl && !shift && (e.key === 'a' || e.key === 'A')) { e.preventDefault(); executeCommand('SelectAll'); }
      else if (ctrl && !shift && (e.key === 'c' || e.key === 'C')) { e.preventDefault(); executeCommand('CopyItem'); }
      else if (ctrl && shift && (e.key === 'C' || e.key === 'c')) { e.preventDefault(); executeCommand('CopyPath'); }
      else if (ctrl && !shift && (e.key === 'x' || e.key === 'X')) { e.preventDefault(); executeCommand('CutItem'); }
      else if (ctrl && !shift && (e.key === 'v' || e.key === 'V')) { e.preventDefault(); executeCommand('PasteItem'); }
      else if (ctrl && !shift && (e.key === 'z' || e.key === 'Z')) { e.preventDefault(); executeCommand('Undo'); }
      else if (ctrl && !shift && (e.key === 'y' || e.key === 'Y')) { e.preventDefault(); executeCommand('Redo'); }
      else if (ctrl && e.key === ',') { e.preventDefault(); executeCommand('OpenSettings'); }
      else if (ctrl && e.key === '`') { e.preventDefault(); executeCommand('OpenTerminal'); }
      else if (alt && e.key === 'ArrowLeft') { e.preventDefault(); executeCommand('NavigateBack'); }
      else if (alt && e.key === 'ArrowRight') { e.preventDefault(); executeCommand('NavigateForward'); }
      else if (alt && e.key === 'ArrowUp') { e.preventDefault(); executeCommand('NavigateUp'); }
      else if (alt && e.key === 'Enter') { e.preventDefault(); executeCommand('OpenProperties'); }
      else if (e.key === 'F5') { e.preventDefault(); executeCommand('RefreshItems'); }
      else if (e.key === 'F6') { e.preventDefault(); executeCommand('FocusOtherPane'); }
      else if (e.key === 'F11') { e.preventDefault(); executeCommand('ToggleFullScreen'); }
      else if (ctrl && e.key === 'F2') { e.preventDefault(); executeCommand('BulkRename'); }
      else if (e.key === 'F2') { e.preventDefault(); executeCommand('Rename'); }
      else if (shift && e.key === 'Delete') { e.preventDefault(); executeCommand('DeleteItemPermanently'); }
      else if (e.key === 'Delete') { e.preventDefault(); executeCommand('DeleteItem'); }
      else if (e.key === 'Backspace') { e.preventDefault(); executeCommand('NavigateUp'); }
      else if (e.key === 'Enter') { e.preventDefault(); executeCommand('OpenItem'); }
      else if (ctrl && shift && ['1', '2', '3', '4', '5'].includes(e.key)) {
        e.preventDefault();
        const modes: LayoutMode[] = ['Details', 'List', 'Cards', 'Grid', 'Columns'];
        setActiveLayout(modes[Number(e.key) - 1]);
      } else if (ctrl && !shift && /^[1-9]$/.test(e.key)) {
        const idx = Number(e.key) - 1;
        if (idx < tabsRef.current.length) setActiveTabIdx(idx);
      } else if (!ctrl && !alt && (e.key === 'ArrowDown' || e.key === 'ArrowUp' || e.key === 'ArrowLeft' || e.key === 'ArrowRight' || e.key === 'Home' || e.key === 'End')) {
        const p = tabsRef.current[activeTabIdxRef.current]?.panes[tabsRef.current[activeTabIdxRef.current].activePane];
        if (!p || p.entries.length === 0) return;
        e.preventDefault();
        const curIdx = p.selected.length > 0 ? p.entries.findIndex((x) => x.path === p.selected[p.selected.length - 1]) : -1;
        let nextIdx = 0;
        if (e.key === 'Home') nextIdx = 0;
        else if (e.key === 'End') nextIdx = p.entries.length - 1;
        else if (e.key === 'ArrowDown' || e.key === 'ArrowRight') nextIdx = curIdx < 0 ? 0 : Math.min(p.entries.length - 1, curIdx + 1);
        else nextIdx = curIdx < 0 ? 0 : Math.max(0, curIdx - 1);
        const nextEntry = p.entries[nextIdx];
        if (shift && p.anchorPath) {
          const a = p.entries.findIndex((x) => x.path === p.anchorPath);
          const [lo, hi] = a <= nextIdx ? [a, nextIdx] : [nextIdx, a];
          updateActivePane((cur) => ({ ...cur, selected: cur.entries.slice(lo, hi + 1).map((x) => x.path) }));
        } else {
          updateActivePane((cur) => ({ ...cur, selected: [nextEntry.path], anchorPath: nextEntry.path }));
        }
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [ctxMenu, executeCommand, homeCtx, modal, setActiveLayout, updateActivePane]);

  const activeTask = useMemo(() => statusCards.find((c) => c.status === 'InProgress') ?? null, [statusCards]);

  if (!settings || !activeTab || !activePane) {
    return <div className="app-shell" />;
  }

  const updatePanePref = (fn: (pref: FolderLayoutPref) => FolderLayoutPref) => {
    const nextPref = fn(activePane.pref);
    const key = locationKey(activePane.location);
    updateSettings({
      ...settings,
      layout: {
        ...settings.layout,
        default_pref: settings.layout.sync_preferences_across_directories ? nextPref : settings.layout.default_pref,
        per_folder_prefs: { ...settings.layout.per_folder_prefs, [key]: nextPref },
      },
    });
    updateActivePane((cur) => ({
      ...cur,
      pref: nextPref,
      entries: applyFilterSort(cur.rawEntries, cur.filterText, nextPref),
    }));
  };

  const activeSearchable = getSearchableEntries(activePane);
  const selectedEntryForInfo = activeSearchable.find((e) => e.path === activePane.selected[0]) ?? null;

  return (
    <div className="app-shell" onClick={() => { setCtxMenu(null); setHomeCtx(null); }}>
      <TitleBar
        tabs={tabs}
        activeTabIdx={activeTabIdx}
        showTabActions={settings.appearance.show_tab_actions}
        isAlwaysOnTop={isAlwaysOnTop}
        isMaximized={isMaximized}
        onSelectTab={setActiveTabIdx}
        onCloseTab={closeTabAt}
        onNewTab={() => openNewTab({ type: 'Home' })}
        onSwapTabs={(a, b) => {
          setTabs((prev) => {
            const copy = [...prev];
            [copy[a], copy[b]] = [copy[b], copy[a]];
            return copy;
          });
          if (activeTabIdx === a) setActiveTabIdx(b);
          else if (activeTabIdx === b) setActiveTabIdx(a);
        }}
        onTogglePinTab={(idx) =>
          setTabs((prev) => prev.map((t, i) => (i === idx ? { ...t, pinned: !t.pinned } : t)))
        }
        onTabCommand={(idx, cmd) => {
          setActiveTabIdx(idx);
          setTimeout(() => executeCommand(cmd), 0);
        }}
        onWindowAction={async (act) => {
          if (act === 'min') win.minimize();
          else if (act === 'max') {
            await win.toggleMaximize();
            setIsMaximized(await win.isMaximized());
          } else if (act === 'close') {
            const sess = serializeSession();
            if (sess) await api.saveSession(sess);
            win.close();
          } else if (act === 'drag') win.startDragging();
          else if (act === 'newWindow') executeCommand('NewWindow');
          else if (act === 'overlay') {
            const nxt = !isAlwaysOnTop;
            setIsAlwaysOnTop(nxt);
            win.setAlwaysOnTop(nxt);
          } else if (act === 'splitV') {
            setTabs((prev) => prev.map((t, i) => (i === activeTabIdx ? { ...t, dualPane: true, splitOrientation: 'Vertical' } : t)));
          } else if (act === 'splitH') {
            setTabs((prev) => prev.map((t, i) => (i === activeTabIdx ? { ...t, dualPane: true, splitOrientation: 'Horizontal' } : t)));
          } else if (act === 'closePane') {
            setTabs((prev) => prev.map((t, i) => (i === activeTabIdx ? { ...t, dualPane: false, activePane: 0 } : t)));
          }
        }}
      />

      <Omnibar
        pane={activePane}
        aliases={settings.folders.folder_aliases}
        recentFolders={recentFolders}
        recentSearches={recentSearches}
        activeTasksCount={statusCards.filter((c) => c.status === 'InProgress').length}
        focusPathNonce={focusPathNonce}
        focusSearchNonce={focusSearchNonce}
        showStatusCenter={showStatusCenter}
        onNavigate={(loc) => navigateTo(loc)}
        onBack={() => executeCommand('NavigateBack')}
        onForward={() => executeCommand('NavigateForward')}
        onUp={() => executeCommand('NavigateUp')}
        onRefresh={refreshActivePane}
        onJumpHistory={(hi) => {
          const loc = activePane.history[hi];
          updateActivePane((cur) => ({ ...cur, historyIdx: hi, location: loc, selected: [] }));
          loadPaneLocation(activePane.id, loc, false);
        }}
        onOpenNewTab={openNewTab}
        onOpenCommandPalette={(q = '') => setModal({ kind: 'commandPalette', query: q })}
        onToggleStatusCenter={() => setShowStatusCenter((v) => !v)}
        onSearch={(query, scope) => {
          const root = activePane.location.type === 'Folder' ? activePane.location.path : 'C:\\';
          navigateTo({ type: 'Search', root, query, scope });
        }}
        onSetSearchScope={(scope) => updateActivePane((cur) => ({ ...cur, searchScope: scope }))}
        onDropFilesIntoPath={(srcs, dst, mv) => performTransfer(srcs, dst, mv)}
        onToast={showToast}
      />

      <div className="workspace-body">
        <Sidebar
          settings={settings}
          curLocation={activePane.location}
          quickAccess={quickAccess}
          drives={drives}
          cloudDrives={cloudDrives}
          wslDistros={wslDistros}
          libraries={libraries}
          recycleBinCount={recycleBinCount}
          onNavigate={(loc) => navigateTo(loc)}
          onSidebarContextMenu={setHomeCtx}
          onResizeWidth={(w, commit) => {
            const next = { ...settings, appearance: { ...settings.appearance, sidebar_width: w } };
            setSettings(next);
            if (commit) api.saveSettings(next);
          }}
          onToggleCompact={() => {
            const nextMode = settings.appearance.sidebar_mode === 'Compact' ? 'Expanded' : 'Compact';
            updateSettings({ ...settings, appearance: { ...settings.appearance, sidebar_mode: nextMode, is_sidebar_open: true } });
          }}
          onDropFilesIntoPath={(srcs, dst, mv) => performTransfer(srcs, dst, mv)}
        />

        <div className="center-col">
          <ActionToolbar
            pane={activePane}
            settings={settings}
            dualPane={activeTab.dualPane}
            showShelfPane={showShelfPane}
            canUndo={canUndo}
            canRedo={canRedo}
            onCommand={(cmd) => executeCommand(cmd)}
            onSetLayout={setActiveLayout}
            onSetViewSize={(sz: ViewSizePreset) => updatePanePref((p) => ({ ...p, view_size: sz }))}
            onSetSort={(opt: SortOption) =>
              updatePanePref((p) => ({
                ...p,
                sort_option: opt,
                sort_direction: p.sort_option === opt ? (p.sort_direction === 'Ascending' ? 'Descending' : 'Ascending') : 'Ascending',
              }))
            }
            onSetSortDir={(asc) => updatePanePref((p) => ({ ...p, sort_direction: asc ? 'Ascending' : 'Descending' }))}
            onSetPlacement={(pl: FolderSortPlacement) => updatePanePref((p) => ({ ...p, folder_sort_placement: pl }))}
            onSetGroup={(g: GroupOption) => updatePanePref((p) => ({ ...p, group_option: g }))}
            onFilterChange={(txt) =>
              updateActivePane((cur) => ({ ...cur, filterText: txt, entries: applyFilterSort(cur.rawEntries, txt, cur.pref) }))
            }
            onGitAction={async (args) => {
              if (!activePane.gitState) return;
              try {
                await api.gitAction(activePane.gitState.root, args);
                refreshActivePane();
                showToast('Git operation completed');
              } catch (e) {
                showToast(String(e));
              }
            }}
          />

          <div style={{ flex: 1, minHeight: 0, minWidth: 0, display: 'flex', flexDirection: settings.info_pane.position === 'Bottom' ? 'column' : 'row' }}>
            <div className={`panes-wrap ${activeTab.dualPane && activeTab.splitOrientation === 'Horizontal' ? 'horizontal' : ''}`}>
            {(activeTab.dualPane ? ([0, 1] as const) : ([activeTab.activePane] as const)).map((pIdx) => {
              const p = activeTab.panes[pIdx];
              const isDualActive = activeTab.dualPane && activeTab.activePane === pIdx;
              return (
                <div
                  key={p.id}
                  className={`pane-surface ${isDualActive ? 'dual-active' : ''}`}
                  onMouseDown={() => {
                    if (activeTab.dualPane && activeTab.activePane !== pIdx) {
                      setTabs((prev) => prev.map((tb, i) => (i === activeTabIdx ? { ...tb, activePane: pIdx } : tb)));
                    }
                  }}
                >
                  {p.location.type === 'Home' ? (
                    <HomePage
                      settings={settings}
                      quickAccess={quickAccess}
                      drives={drives}
                      recentFiles={recentFiles}
                      isPinnedPath={isPinnedPath}
                      onNavigate={(loc) => navigateTo(loc, pIdx)}
                      onOpenFile={(fp) => api.openItem(fp)}
                      onHomeContextMenu={setHomeCtx}
                      onDropFilesIntoPath={(srcs, dst, mv) => performTransfer(srcs, dst, mv)}
                    />
                  ) : p.location.type === 'Settings' ? (
                    <SettingsView
                      settings={settings}
                      allActions={allActions}
                      dataDir={dataDir}
                      onUpdateSettings={updateSettings}
                      onToast={showToast}
                    />
                  ) : (
                    <FileViews
                      pane={p}
                      paneIndex={pIdx}
                      settings={settings}
                      cutPaths={cutPaths}
                      canRemoveTab={tabs.length > 1}
                      onActivatePane={() => {
                        if (activeTab.activePane !== pIdx) {
                          setTabs((prev) => prev.map((tb, i) => (i === activeTabIdx ? { ...tb, activePane: pIdx } : tb)));
                        }
                      }}
                      onSelectPaths={(paths, anchor) => {
                        setTabs((prev) =>
                          prev.map((tb, i) => {
                            if (i !== activeTabIdx) return tb;
                            const updated = { ...tb.panes[pIdx], selected: paths, anchorPath: anchor };
                            const panes: [PaneState, PaneState] = pIdx === 0 ? [updated, tb.panes[1]] : [tb.panes[0], updated];
                            return { ...tb, panes };
                          })
                        );
                      }}
                      onOpenEntry={openEntry}
                      onMillerClick={handleMillerClick}
                      onFocusColumn={(folderPath, clearSel) => {
                        updateActivePane((cur) => ({
                          ...cur,
                          activeColumnPath: folderPath,
                          selected: clearSel ? [] : cur.selected,
                        }));
                      }}
                      onCommitInlineRename={async (oldPath, newName) => {
                        updateActivePane((cur) => ({ ...cur, inlineRename: null }));
                        const trimmed = newName.trim();
                        if (trimmed) {
                          try {
                            const renamed = await api.renameItem(oldPath, trimmed);
                            updateActivePane((cur) => ({ ...cur, selected: [renamed], anchorPath: renamed }));
                            refreshActivePane();
                            updateHistoryFlags();
                          } catch (e) {
                            showToast(String(e));
                          }
                        }
                      }}
                      onCancelInlineRename={() => updateActivePane((cur) => ({ ...cur, inlineRename: null }))}
                      onColumnHeaderSort={(opt) =>
                        updatePanePref((pr) => ({
                          ...pr,
                          sort_option: opt,
                          sort_direction: pr.sort_option === opt ? (pr.sort_direction === 'Ascending' ? 'Descending' : 'Ascending') : 'Ascending',
                        }))
                      }
                      onResizeColumns={(cw) => updateActivePane((cur) => ({ ...cur, colWidths: cw }))}
                      onItemContextMenu={(x, y, dir) => setCtxMenu({ mode: 'item', x, y, targetDir: dir ?? '' })}
                      onBackgroundContextMenu={(x, y, dir) => setCtxMenu({ mode: 'background', x, y, targetDir: dir })}
                      onDropFilesIntoPath={(srcs, dst, mv) => performTransfer(srcs, dst, mv)}
                      onCancelSearch={() => {
                        if (p.activeSearchId) api.cancelSearch(p.activeSearchId);
                        updateActivePane((cur) => ({ ...cur, isLoading: false }));
                      }}
                      onRecoverNavigate={(loc) => navigateTo(loc, pIdx)}
                      onRecoverBrowse={async () => {
                        const picked = await api.pickFolderDialog();
                        if (picked) navigateTo({ type: 'Folder', path: picked }, pIdx);
                      }}
                      onRecoverRemoveTab={() => closeTabAt(activeTabIdx)}
                    />
                  )}
                </div>
              );
            })}
            </div>

            <InfoPane
              settings={settings}
              selectedEntry={selectedEntryForInfo}
              onChangeTab={(tab) => updateSettings({ ...settings, info_pane: { ...settings.info_pane, selected_tab: tab } })}
              onTogglePosition={() =>
                updateSettings({
                  ...settings,
                  info_pane: { ...settings.info_pane, position: settings.info_pane.position === 'Right' ? 'Bottom' : 'Right' },
                })
              }
              onResizeWidth={(w, commit) => {
                const next = { ...settings, info_pane: { ...settings.info_pane, width_px: w } };
                setSettings(next);
                if (commit) api.saveSettings(next);
              }}
              onResizeHeight={(h, commit) => {
                const next = { ...settings, info_pane: { ...settings.info_pane, height_px: h } };
                setSettings(next);
                if (commit) api.saveSettings(next);
              }}
              onToggleTag={async (fp, uid) => {
                const entry = getSearchableEntries(activePane).find((e) => e.path === fp);
                if (!entry) return;
                const next = entry.tags.includes(uid) ? entry.tags.filter((x) => x !== uid) : [...entry.tags, uid];
                await api.setFileTags([fp], next);
                refreshActivePane();
              }}
              onRotateRight={async (fp) => {
                await api.rotateImages([fp], false);
                refreshActivePane();
              }}
            />
          </div>
        </div>

        {showShelfPane && (
          <div style={{ width: 240, background: 'var(--mica-bg)', borderLeft: '1px solid var(--divider)', padding: 12, display: 'flex', flexDirection: 'column', gap: 8 }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <b>Shelf ({shelfItems.length})</b>
              <button className="icon-btn" onClick={() => setShelfItems([])}>Clear</button>
            </div>
            <div style={{ flex: 1, overflowY: 'auto', display: 'flex', flexDirection: 'column', gap: 4 }}>
              {shelfItems.length === 0 ? (
                <div style={{ color: 'var(--text-tertiary)', fontSize: 12 }}>Add items from right-click menu to copy or move across folders.</div>
              ) : shelfItems.map((sp) => (
                <div key={sp} style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: 12.5 }}>
                  <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{sp.split(/[\\/]/).pop()}</span>
                  <button className="icon-btn" onClick={() => setShelfItems((prev) => prev.filter((x) => x !== sp))}><X size={12} /></button>
                </div>
              ))}
            </div>
            {shelfItems.length > 0 && activePane.location.type === 'Folder' && (
              <div style={{ display: 'flex', gap: 6 }}>
                <button className="btn-primary" style={{ flex: 1, minWidth: 0 }} onClick={() => performTransfer(shelfItems, (activePane.location as { type: 'Folder'; path: string }).path, false)}>Copy here</button>
                <button className="btn-secondary" style={{ flex: 1, minWidth: 0 }} onClick={() => { performTransfer(shelfItems, (activePane.location as { type: 'Folder'; path: string }).path, true); setShelfItems([]); }}>Move here</button>
              </div>
            )}
          </div>
        )}
      </div>

      <StatusBar
        pane={activePane}
        settings={settings}
        drives={drives}
        activeTask={activeTask}
        onSetLayout={setActiveLayout}
        onOpenStatusCenter={() => setShowStatusCenter((v) => !v)}
        onCancelTask={(id) => {
          api.cancelTask(id);
          showToast('Cancelling task...');
        }}
      />

      {ctxMenu && (
        <ContextMenu
          menu={ctxMenu}
          selectedEntries={getSearchableEntries(activePane).filter((e) => activePane.selected.includes(e.path))}
          settings={settings}
          curLayout={activePane.pref.layout}
          curSort={activePane.pref.sort_option}
          isPinnedPath={isPinnedPath}
          onClose={() => setCtxMenu(null)}
          onCommand={(cmd, dir) => executeCommand(cmd, dir)}
          onToggleTag={async (uid) => {
            const sel = getSearchableEntries(activePane).filter((e) => activePane.selected.includes(e.path));
            if (!sel.length) return;
            const hasAll = sel.every((e) => e.tags.includes(uid));
            for (const e of sel) {
              const next = hasAll ? e.tags.filter((x) => x !== uid) : [...new Set([...e.tags, uid])];
              await api.setFileTags([e.path], next);
            }
            refreshActivePane();
          }}
          onSetLayout={setActiveLayout}
          onSetSort={(opt) => updatePanePref((pr) => ({ ...pr, sort_option: opt }))}
        />
      )}

      {homeCtx && (
        <HomeContextMenu
          target={homeCtx}
          isPinnedPath={isPinnedPath}
          onClose={() => setHomeCtx(null)}
          onNavigate={(loc) => navigateTo(loc)}
          onOpenNewTab={(loc) => openNewTab(loc)}
          onOpenOtherPane={(folderPath) => {
            const other: 0 | 1 = activeTab.activePane === 0 ? 1 : 0;
            setTabs((prev) => prev.map((tb, i) => (i === activeTabIdx ? { ...tb, dualPane: true } : tb)));
            navigateTo({ type: 'Folder', path: folderPath }, other);
          }}
          onTogglePin={togglePinPath}
          onInspectProperties={(p) => setModal({ kind: 'properties', path: p })}
          onRefreshHome={() => {
            api.refreshCatalogs().then((cat: Record<string, unknown>) => {
              if (Array.isArray(cat.drives)) setDrives(cat.drives as DriveInfo[]);
              if (typeof cat.recycleBinCount === 'number') setRecycleBinCount(cat.recycleBinCount);
            });
          }}
          onToast={showToast}
        />
      )}

      {showStatusCenter && (
        <div className="fluent-menu" style={{ top: 84, right: 14, width: 355, padding: 14 }} onClick={(e) => e.stopPropagation()}>
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 8 }}>
            <b style={{ fontSize: 15 }}>Status Center</b>
            <div style={{ display: 'flex', gap: 6 }}>
              <button className="btn-secondary" style={{ height: 26, minWidth: 55, padding: '0 8px' }} onClick={() => setStatusCards((c) => c.filter((x) => x.status === 'InProgress'))}>Clear</button>
              <button className="btn-secondary" style={{ height: 26, minWidth: 55, padding: '0 8px' }} onClick={() => setShowStatusCenter(false)}>Close</button>
            </div>
          </div>
          <div className="menu-divider" />
          <div style={{ maxHeight: 320, overflowY: 'auto', display: 'flex', flexDirection: 'column', gap: 8, marginTop: 8 }}>
            {statusCards.length === 0 ? <div style={{ color: 'var(--text-tertiary)' }}>No active or recent operations</div> : statusCards.map((c) => (
              <div key={c.taskId} style={{ padding: 10, borderRadius: 6, border: '1px solid var(--border)', background: 'var(--toolbar-bg)', display: 'flex', flexDirection: 'column', gap: 6 }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: 12.5, gap: 8 }}>
                  <b>{c.title}</b>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                    <span style={{ color: c.status === 'Success' ? 'var(--success)' : c.status === 'Failed' || c.status === 'Cancelled' ? 'var(--danger)' : 'var(--accent)' }}>{c.status}</span>
                    {c.status === 'InProgress' && (
                      <button
                        className="btn-secondary"
                        style={{ height: 22, minWidth: 54, padding: '0 8px', fontSize: 11.5, color: 'var(--danger)', borderColor: 'var(--danger)' }}
                        onClick={() => {
                          api.cancelTask(c.taskId);
                          showToast('Cancelling task...');
                        }}
                      >
                        Cancel
                      </button>
                    )}
                  </div>
                </div>
                <div style={{ fontSize: 11.5, color: 'var(--text-secondary)', wordBreak: 'break-all' }}>{c.subtitle}</div>
                {c.status === 'InProgress' && (
                  <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                    <div className="drive-bar-track" style={{ flex: 1, margin: 0 }}>
                      <div className="drive-bar-fill" style={{ width: `${Math.round(c.progress * 100)}%` }} />
                    </div>
                    <span style={{ fontSize: 11, color: 'var(--text-tertiary)', flexShrink: 0 }}>
                      {Math.round(c.progress * 100)}%{c.speedBps > 0 ? ` · ${formatSize(c.speedBps, settings.folders.size_unit_format)}/s` : ''}
                    </span>
                  </div>
                )}
                {c.error && <div style={{ fontSize: 11.5, color: 'var(--danger)' }}>{c.error}</div>}
              </div>
            ))}
          </div>
        </div>
      )}

      {modal && (
        <Dialogs
          modal={modal}
          settings={settings}
          allActions={allActions}
          onClose={() => setModal(null)}
          onConfirmDelete={async (paths, perm) => { await api.deleteItems(paths, perm); refreshActivePane(); }}
          onResolveConflict={(srcs, dst, mv, pol) => performTransfer(srcs, dst, mv, pol)}
          onCreateItem={async (par, k, n, tgt, args) => {
            await api.createItem(par, k, n, tgt, args);
            refreshActivePane();
          }}
          onCompressArchive={async (srcs, dst, fmt, lvl, pass) => { await api.compressArchive(srcs, dst, fmt, lvl, pass); }}
          onExtractArchive={async (arch, dst, pass) => { await api.extractArchive(arch, dst, false, pass); }}
          onExecuteCommand={(code) => executeCommand(code)}
          onRefresh={refreshActivePane}
          onToast={showToast}
        />
      )}

      {toast && <div className="toast-pill">{toast}</div>}
    </div>
  );
};
