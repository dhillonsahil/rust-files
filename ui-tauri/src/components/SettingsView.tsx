import React, { useState } from 'react';
import { api } from '../api';
import {
  ActionDto,
  AppSettings,
  BackdropMaterial,
  DeleteConfirmationPolicy,
  SizeUnitFormat,
  ThemeMode,
  UiDensity,
} from '../types';

type Cat = 'General' | 'Appearance' | 'Folders' | 'Layout' | 'Tags' | 'Actions' | 'Aliases' | 'Toolbar' | 'DevTools' | 'Privacy' | 'About';

interface Props {
  settings: AppSettings;
  allActions: ActionDto[];
  dataDir: string;
  onUpdateSettings: (next: AppSettings) => void;
  onToast: (msg: string) => void;
}

export const SettingsView: React.FC<Props> = ({
  settings,
  allActions,
  dataDir,
  onUpdateSettings,
  onToast,
}) => {
  const [cat, setCat] = useState<Cat>('General');
  const [newTagName, setNewTagName] = useState('');
  const [newTagColor, setNewTagColor] = useState('#2D7FF9');
  const [newAlias, setNewAlias] = useState('');
  const [newAliasPath, setNewAliasPath] = useState('');
  const [actionFilter, setActionFilter] = useState('');

  const patch = (fn: (draft: AppSettings) => void) => {
    const copy: AppSettings = JSON.parse(JSON.stringify(settings));
    fn(copy);
    onUpdateSettings(copy);
  };

  return (
    <div style={{ flex: 1, display: 'flex', minHeight: 0 }}>
      <div style={{ width: 205, background: 'var(--toolbar-bg)', borderRight: '1px solid var(--divider)', padding: 12, display: 'flex', flexDirection: 'column', gap: 3 }}>
        <div style={{ fontSize: 18, fontWeight: 600, marginBottom: 10, paddingLeft: 6 }}>Settings</div>
        {([
          ['General', 'General'],
          ['Appearance', 'Appearance'],
          ['Folders', 'Folders'],
          ['Layout', 'Layout & Columns'],
          ['Tags', 'Tags'],
          ['Actions', 'Actions & Keys'],
          ['Aliases', 'Folder Aliases'],
          ['Toolbar', 'Toolbar'],
          ['DevTools', 'Dev Tools & Git'],
          ['Privacy', 'Privacy & Data'],
          ['About', 'About'],
        ] as [Cat, string][]).map(([c, lbl]) => (
          <button
            key={c}
            className={`sidebar-row ${cat === c ? 'active' : ''}`}
            onClick={() => setCat(c)}
          >
            <span>{lbl}</span>
          </button>
        ))}
      </div>

      <div style={{ flex: 1, overflowY: 'auto', padding: '22px 28px', display: 'flex', flexDirection: 'column', gap: 14 }}>
        {cat === 'General' && (
          <>
            <h2 style={{ margin: 0 }}>General</h2>
            <label><input type="checkbox" checked={settings.general.continue_last_session} onChange={(e) => patch((d) => { d.general.continue_last_session = e.target.checked; })} /> Continue last session on startup</label>
            <label><input type="checkbox" checked={settings.general.open_specific_page_on_startup} onChange={(e) => patch((d) => { d.general.open_specific_page_on_startup = e.target.checked; })} /> Open specific folder on startup</label>
            {settings.general.open_specific_page_on_startup && (
              <div style={{ display: 'flex', gap: 8 }}>
                <input value={settings.general.startup_path} onChange={(e) => patch((d) => { d.general.startup_path = e.target.value; })} style={{ width: 300 }} />
                <button className="btn-secondary" onClick={async () => { const p = await api.pickFolderDialog(); if (p) patch((d) => { d.general.startup_path = p; }); }}>Browse...</button>
              </div>
            )}
            <label><input type="checkbox" checked={settings.general.always_switch_to_new_tab} onChange={(e) => patch((d) => { d.general.always_switch_to_new_tab = e.target.checked; })} /> Always switch to newly opened tab</label>
            <div style={{ fontWeight: 600, marginTop: 8 }}>Home Page Widgets</div>
            <label><input type="checkbox" checked={settings.general.show_quick_access_widget} onChange={(e) => patch((d) => { d.general.show_quick_access_widget = e.target.checked; })} /> Quick access</label>
            <label><input type="checkbox" checked={settings.general.show_drives_widget} onChange={(e) => patch((d) => { d.general.show_drives_widget = e.target.checked; })} /> Drives</label>
            <label><input type="checkbox" checked={settings.general.show_file_tags_widget} onChange={(e) => patch((d) => { d.general.show_file_tags_widget = e.target.checked; })} /> Tags</label>
            <label><input type="checkbox" checked={settings.general.show_recent_files_widget} onChange={(e) => patch((d) => { d.general.show_recent_files_widget = e.target.checked; })} /> Recent files</label>
          </>
        )}

        {cat === 'Appearance' && (
          <>
            <h2 style={{ margin: 0 }}>Appearance & Themes</h2>
            <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
              <span>Theme:</span>
              {(['System', 'Light', 'Dark'] as ThemeMode[]).map((m) => (
                <button key={m} className={settings.appearance.theme_mode === m ? 'btn-primary' : 'btn-secondary'} onClick={() => patch((d) => { d.appearance.theme_mode = m; })}>{m}</button>
              ))}
            </div>
            <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
              <span>Backdrop:</span>
              {(['Mica', 'MicaAlt', 'Acrylic', 'Solid'] as BackdropMaterial[]).map((b) => (
                <button key={b} className={settings.appearance.backdrop_material === b ? 'btn-primary' : 'btn-secondary'} onClick={() => patch((d) => { d.appearance.backdrop_material = b; })}>{b}</button>
              ))}
            </div>
            <label><input type="checkbox" checked={settings.appearance.use_windows_accent} onChange={(e) => patch((d) => { d.appearance.use_windows_accent = e.target.checked; })} /> Use Windows system accent color</label>
            {!settings.appearance.use_windows_accent && (
              <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                <span>Custom accent color:</span>
                <input value={settings.appearance.accent_color_hex} onChange={(e) => patch((d) => { d.appearance.accent_color_hex = e.target.value; })} />
              </div>
            )}
            <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
              <span>Density:</span>
              {(['Compact', 'Comfortable'] as UiDensity[]).map((den) => (
                <button key={den} className={settings.appearance.ui_density === den ? 'btn-primary' : 'btn-secondary'} onClick={() => patch((d) => { d.appearance.ui_density = den; })}>{den}</button>
              ))}
            </div>
            <div style={{ display: 'flex', gap: 10, alignItems: 'center' }}>
              <span>Font size ({settings.appearance.font_size}px):</span>
              <input type="range" min={11} max={18} value={settings.appearance.font_size} onChange={(e) => patch((d) => { d.appearance.font_size = Number(e.target.value); })} />
            </div>
            <label><input type="checkbox" checked={settings.appearance.show_toolbar} onChange={(e) => patch((d) => { d.appearance.show_toolbar = e.target.checked; })} /> Show action toolbar</label>
            <label><input type="checkbox" checked={settings.appearance.show_toolbar_labels} onChange={(e) => patch((d) => { d.appearance.show_toolbar_labels = e.target.checked; })} /> Show action toolbar button labels</label>
            <label><input type="checkbox" checked={settings.appearance.show_tab_actions} onChange={(e) => patch((d) => { d.appearance.show_tab_actions = e.target.checked; })} /> Show Tab Actions menu button</label>
            <label><input type="checkbox" checked={settings.appearance.show_status_bar} onChange={(e) => patch((d) => { d.appearance.show_status_bar = e.target.checked; })} /> Show status bar</label>
            <label><input type="checkbox" checked={settings.appearance.show_shelf_pane_button} onChange={(e) => patch((d) => { d.appearance.show_shelf_pane_button = e.target.checked; })} /> Show Shelf pane button</label>
          </>
        )}

        {cat === 'Folders' && (
          <>
            <h2 style={{ margin: 0 }}>Folders & Navigation</h2>
            <label><input type="checkbox" checked={settings.folders.show_hidden_items} onChange={(e) => patch((d) => { d.folders.show_hidden_items = e.target.checked; })} /> Show hidden files and folders</label>
            <label><input type="checkbox" checked={settings.folders.show_protected_system_files} onChange={(e) => patch((d) => { d.folders.show_protected_system_files = e.target.checked; })} /> Show protected operating system files</label>
            <label><input type="checkbox" checked={settings.folders.show_dot_files} onChange={(e) => patch((d) => { d.folders.show_dot_files = e.target.checked; })} /> Show dotfiles (.*)</label>
            <label><input type="checkbox" checked={settings.folders.show_file_extensions} onChange={(e) => patch((d) => { d.folders.show_file_extensions = e.target.checked; })} /> Show file extensions</label>
            <label><input type="checkbox" checked={settings.folders.show_thumbnails} onChange={(e) => patch((d) => { d.folders.show_thumbnails = e.target.checked; })} /> Show thumbnails</label>
            <label><input type="checkbox" checked={settings.folders.open_files_single_click} onChange={(e) => patch((d) => { d.folders.open_files_single_click = e.target.checked; })} /> Open files with single click</label>
            <label><input type="checkbox" checked={settings.folders.open_folders_single_click} onChange={(e) => patch((d) => { d.folders.open_folders_single_click = e.target.checked; })} /> Open folders with single click</label>
            <label><input type="checkbox" checked={settings.folders.show_checkboxes_when_selecting} onChange={(e) => patch((d) => { d.folders.show_checkboxes_when_selecting = e.target.checked; })} /> Show selection checkboxes</label>
            <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
              <span>Delete confirmation:</span>
              {(['Always', 'PermanentOnly', 'Never'] as DeleteConfirmationPolicy[]).map((p) => (
                <button key={p} className={settings.folders.delete_confirmation_policy === p ? 'btn-primary' : 'btn-secondary'} onClick={() => patch((d) => { d.folders.delete_confirmation_policy = p; })}>{p}</button>
              ))}
            </div>
            <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
              <span>Size units:</span>
              {(['Binary', 'Decimal'] as SizeUnitFormat[]).map((u) => (
                <button key={u} className={settings.folders.size_unit_format === u ? 'btn-primary' : 'btn-secondary'} onClick={() => patch((d) => { d.folders.size_unit_format = u; })}>{u}</button>
              ))}
            </div>
          </>
        )}

        {cat === 'Layout' && (
          <>
            <h2 style={{ margin: 0 }}>Layout & Columns</h2>
            <label><input type="checkbox" checked={settings.layout.sync_preferences_across_directories} onChange={(e) => patch((d) => { d.layout.sync_preferences_across_directories = e.target.checked; })} /> Sync layout preferences across directories</label>
            <label><input type="checkbox" checked={settings.layout.show_date_modified_col} onChange={(e) => patch((d) => { d.layout.show_date_modified_col = e.target.checked; })} /> Date modified column</label>
            <label><input type="checkbox" checked={settings.layout.show_type_col} onChange={(e) => patch((d) => { d.layout.show_type_col = e.target.checked; })} /> Type column</label>
            <label><input type="checkbox" checked={settings.layout.show_size_col} onChange={(e) => patch((d) => { d.layout.show_size_col = e.target.checked; })} /> Size column</label>
            <label><input type="checkbox" checked={settings.layout.show_file_tag_col} onChange={(e) => patch((d) => { d.layout.show_file_tag_col = e.target.checked; })} /> Tags column</label>
            <label><input type="checkbox" checked={settings.layout.show_git_status_col} onChange={(e) => patch((d) => { d.layout.show_git_status_col = e.target.checked; })} /> Git status column</label>
          </>
        )}

        {cat === 'Tags' && (
          <>
            <h2 style={{ margin: 0 }}>Tags Manager</h2>
            {settings.file_tags.map((t, idx) => (
              <div key={t.uid} style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                <span style={{ color: t.color_hex, fontSize: 18 }}>●</span>
                <input value={t.name} onChange={(e) => patch((d) => { d.file_tags[idx].name = e.target.value; })} />
                <input value={t.color_hex} onChange={(e) => patch((d) => { d.file_tags[idx].color_hex = e.target.value; })} style={{ width: 90 }} />
                <button className="btn-secondary" onClick={() => patch((d) => { d.file_tags.splice(idx, 1); })}>Delete</button>
              </div>
            ))}
            <div style={{ display: 'flex', gap: 8 }}>
              <input value={newTagName} onChange={(e) => setNewTagName(e.target.value)} placeholder="New tag name" />
              <input value={newTagColor} onChange={(e) => setNewTagColor(e.target.value)} style={{ width: 90 }} />
              <button className="btn-primary" onClick={() => {
                if (!newTagName.trim()) return;
                patch((d) => { d.file_tags.push({ uid: crypto.randomUUID(), name: newTagName.trim(), color_hex: newTagColor.trim() }); });
                setNewTagName('');
              }}>Add Tag</button>
            </div>
          </>
        )}

        {cat === 'Actions' && (
          <>
            <h2 style={{ margin: 0 }}>Actions & Shortcuts</h2>
            <input value={actionFilter} onChange={(e) => setActionFilter(e.target.value)} placeholder="Filter actions..." style={{ width: 280 }} />
            {allActions.filter((a) => !actionFilter || a.label.toLowerCase().includes(actionFilter.toLowerCase())).map((a) => (
              <div key={a.id} style={{ display: 'flex', justifyContent: 'space-between', padding: '4px 0', borderBottom: '1px solid var(--divider)' }}>
                <div><b>{a.label}</b> <span style={{ color: 'var(--text-secondary)' }}>— {a.description}</span></div>
                <span className="menu-shortcut">{settings.custom_keybindings[a.id] || a.defaultHotkey}</span>
              </div>
            ))}
          </>
        )}

        {cat === 'Aliases' && (
          <>
            <h2 style={{ margin: 0 }}>Folder Aliases (@alias)</h2>
            {settings.folders.folder_aliases.map((al, idx) => (
              <div key={al.alias} style={{ display: 'flex', gap: 10, alignItems: 'center' }}>
                <code>@{al.alias}</code><span>→</span><span style={{ flex: 1 }}>{al.path}</span>
                <button className="btn-secondary" onClick={() => patch((d) => { d.folders.folder_aliases.splice(idx, 1); })}>Remove</button>
              </div>
            ))}
            <div style={{ display: 'flex', gap: 8 }}>
              <input value={newAlias} onChange={(e) => setNewAlias(e.target.value)} placeholder="alias" style={{ width: 100 }} />
              <input value={newAliasPath} onChange={(e) => setNewAliasPath(e.target.value)} placeholder="C:\path" style={{ width: 240 }} />
              <button className="btn-primary" onClick={() => {
                if (!newAlias.trim() || !newAliasPath.trim()) return;
                patch((d) => { d.folders.folder_aliases.push({ alias: newAlias.trim().replace(/^@/, ''), path: newAliasPath.trim() }); });
                setNewAlias(''); setNewAliasPath('');
              }}>Add Alias</button>
            </div>
          </>
        )}

        {cat === 'Toolbar' && (
          <>
            <h2 style={{ margin: 0 }}>Toolbar Customization</h2>
            {allActions.slice(0, 32).map((a) => {
              const on = settings.appearance.visible_toolbar_commands.includes(a.id);
              return (
                <label key={a.id}>
                  <input
                    type="checkbox"
                    checked={on}
                    onChange={(e) => patch((d) => {
                      if (e.target.checked) d.appearance.visible_toolbar_commands.push(a.id);
                      else d.appearance.visible_toolbar_commands = d.appearance.visible_toolbar_commands.filter((x) => x !== a.id);
                    })}
                  /> {a.label} — {a.description}
                </label>
              );
            })}
          </>
        )}

        {cat === 'DevTools' && (
          <>
            <h2 style={{ margin: 0 }}>Dev Tools & Git</h2>
            <label><input type="checkbox" checked={settings.dev_tools.enable_git_integration} onChange={(e) => patch((d) => { d.dev_tools.enable_git_integration = e.target.checked; })} /> Enable Git integration</label>
            <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
              <span style={{ width: 110 }}>IDE Command:</span>
              <input value={settings.dev_tools.ide_path} onChange={(e) => patch((d) => { d.dev_tools.ide_path = e.target.value; })} style={{ width: 260 }} />
            </div>
            <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
              <span style={{ width: 110 }}>Terminal App:</span>
              <input value={settings.dev_tools.terminal_app} onChange={(e) => patch((d) => { d.dev_tools.terminal_app = e.target.value; })} style={{ width: 260 }} />
            </div>
          </>
        )}

        {cat === 'Privacy' && (
          <>
            <h2 style={{ margin: 0 }}>Privacy & Data</h2>
            <div>Local data directory: <code>{dataDir}</code></div>
            <button className="btn-secondary" style={{ alignSelf: 'flex-start' }} onClick={async () => { await api.clearRecents(); onToast('Cleared recent folders & search history'); }}>
              Clear Recent Folders & Search History
            </button>
          </>
        )}

        {cat === 'About' && (
          <>
            <h2 style={{ margin: 0 }}>About Rust Files</h2>
            <div>Rust Files v0.2.0 — Native Win32 + Tauri v2 File Manager</div>
            <div>Data Directory: <code>{dataDir}</code></div>
            <div style={{ display: 'flex', gap: 10 }}>
              <button className="btn-primary" onClick={async () => { if (await api.exportSettings()) onToast('Settings exported'); }}>Export Settings...</button>
              <button className="btn-secondary" onClick={async () => { const s = await api.importSettings(); if (s) { onUpdateSettings(s); onToast('Settings imported'); } }}>Import Settings...</button>
              <button className="btn-secondary" onClick={async () => { onUpdateSettings(await api.resetSettings()); onToast('Reset to defaults'); }}>Reset to Defaults</button>
            </div>
          </>
        )}
      </div>
    </div>
  );
};
