import React, { useEffect, useState } from 'react';
import { api } from '../api';
import {
  ActionDto,
  AppSettings,
  ArchiveFormat,
  BulkRenamePreview,
  BulkRenameSpec,
  CompressionLevel,
  ConflictResolution,
  FileEntry,
  FileHashes,
  PropertiesPayload,
  RenameCaseMode,
  formatDateTime,
  formatSize,
  isDirEntry,
} from '../types';
import { ShellIcon } from './ShellIcon';

export type ActiveModal =
  | { kind: 'confirmDelete'; paths: string[]; permanent: boolean }
  | { kind: 'conflict'; sources: string[]; destDir: string; isMove: boolean; conflicts: string[] }
  | { kind: 'addItem'; parentDir: string; itemKind: 'folder' | 'file' | 'shortcut'; name: string; target: string; args: string }
  | { kind: 'bulkRename'; items: [string, boolean][] }
  | { kind: 'properties'; path: string }
  | { kind: 'createArchive'; sources: string[]; destDir: string; defaultName: string }
  | { kind: 'extractArchive'; archivePath: string; destDir: string }
  | { kind: 'gitClone'; destParent: string }
  | { kind: 'gitBranch'; repoRoot: string }
  | { kind: 'commandPalette'; query: string };

interface Props {
  modal: ActiveModal;
  settings: AppSettings;
  allActions: ActionDto[];
  onClose: () => void;
  onConfirmDelete: (paths: string[], permanent: boolean) => void;
  onResolveConflict: (sources: string[], destDir: string, isMove: boolean, policy: ConflictResolution) => void;
  onCreateItem: (parentDir: string, kind: 'folder' | 'file' | 'shortcut', name: string, target: string, args: string) => void;
  onCompressArchive: (sources: string[], destPath: string, format: ArchiveFormat, level: CompressionLevel, password: string) => void;
  onExtractArchive: (archivePath: string, destDir: string, password: string) => void;
  onExecuteCommand: (code: string) => void;
  onRefresh: () => void;
  onToast: (msg: string) => void;
}

export const Dialogs: React.FC<Props> = ({
  modal,
  settings,
  allActions,
  onClose,
  onConfirmDelete,
  onResolveConflict,
  onCreateItem,
  onCompressArchive,
  onExtractArchive,
  onExecuteCommand,
  onRefresh,
  onToast,
}) => {
  const [permDel, setPermDel] = useState(modal.kind === 'confirmDelete' ? modal.permanent : false);
  const [addKind, setAddKind] = useState<'folder' | 'file' | 'shortcut'>(modal.kind === 'addItem' ? modal.itemKind : 'folder');
  const [addName, setAddName] = useState(modal.kind === 'addItem' ? modal.name : 'New folder');
  const [addTarget, setAddTarget] = useState('');
  const [addArgs, setAddArgs] = useState('');

  const [cmdQuery, setCmdQuery] = useState(modal.kind === 'commandPalette' ? modal.query : '');
  const [cmdIdx, setCmdIdx] = useState(0);

  const [propData, setPropData] = useState<PropertiesPayload | null>(null);
  const [propTab, setPropTab] = useState<'general' | 'security' | 'details' | 'hashes' | 'signatures' | 'tags' | 'shortcut'>('general');
  const [propName, setPropName] = useState('');
  const [propReadonly, setPropReadonly] = useState(false);
  const [propHidden, setPropHidden] = useState(false);
  const [hashes, setHashes] = useState<FileHashes | null>(null);
  const [hashesBusy, setHashesBusy] = useState(false);
  const [hashVerify, setHashVerify] = useState('');

  const [brSpec, setBrSpec] = useState<BulkRenameSpec>({
    pattern: '{name}',
    find: '',
    replace: '',
    use_regex: false,
    case_sensitive: false,
    prefix: '',
    suffix: '',
    start_index: 1,
    step: 1,
    case_mode: 'Keep',
    include_extension: false,
  });
  const [brPreviews, setBrPreviews] = useState<BulkRenamePreview[]>([]);

  const [archName, setArchName] = useState(modal.kind === 'createArchive' ? modal.defaultName : 'Archive');
  const [archFmt, setArchFmt] = useState<ArchiveFormat>('Zip');
  const [archLvl, setArchLvl] = useState<CompressionLevel>('Normal');
  const [archPass, setArchPass] = useState('');
  const [extractDest, setExtractDest] = useState(modal.kind === 'extractArchive' ? modal.destDir : '');
  const [extractPass, setExtractPass] = useState('');
  const [gitUrl, setGitUrl] = useState('');
  const [gitFolder, setGitFolder] = useState('');
  const [branchName, setBranchName] = useState('');

  useEffect(() => {
    if (modal.kind === 'properties') {
      api.inspectProperties(modal.path).then((p) => {
        setPropData(p);
        setPropName(p.entry.name);
        setPropReadonly(p.entry.attributes.readonly);
        setPropHidden(p.entry.attributes.hidden);
      }).catch((e) => onToast(String(e)));
    }
    if (modal.kind === 'bulkRename') {
      api.previewBulkRename(modal.items, brSpec).then(setBrPreviews);
    }
  }, [modal]);

  useEffect(() => {
    if (modal.kind === 'bulkRename') {
      api.previewBulkRename(modal.items, brSpec).then(setBrPreviews);
    }
  }, [brSpec]);

  if (modal.kind === 'confirmDelete') {
    const first = modal.paths[0] ?? '';
    const itemName = first.split(/[\\/]/).pop() || first;
    const count = modal.paths.length;
    return (
      <div className="modal-backdrop" onClick={onClose}>
        <div className="winui-dialog" style={{ width: 395 }} onClick={(e) => e.stopPropagation()}>
          <div className="winui-dialog-body">
            <div style={{ fontSize: 20, fontWeight: 600, marginBottom: 6 }}>
              {count === 1 ? 'Delete item' : 'Delete items'}
            </div>
            <div style={{ fontSize: 13.5, color: 'var(--warning)', marginBottom: 14 }}>
              {count === 1 ? 'One item will be deleted' : `${count} items will be deleted`}
            </div>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, cursor: 'pointer', marginBottom: 16 }}>
              <input type="checkbox" checked={permDel} onChange={(e) => setPermDel(e.target.checked)} />
              <span>Permanently delete</span>
            </label>
            {first && (
              <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
                <ShellIcon path={first} size={36} isDir />
                <div style={{ minWidth: 0 }}>
                  <div style={{ fontSize: 13.5, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{itemName}</div>
                  <div style={{ fontSize: 12, color: 'var(--text-secondary)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{first}</div>
                  {count > 1 && <div style={{ fontSize: 11.5, color: 'var(--text-tertiary)' }}>and {count - 1} more item(s)</div>}
                </div>
              </div>
            )}
          </div>
          <div className="winui-dialog-footer">
            <button className="btn-primary" style={{ flex: 1 }} onClick={() => { onConfirmDelete(modal.paths, permDel); onClose(); }}>
              Delete
            </button>
            <button className="btn-secondary" style={{ flex: 1 }} onClick={onClose}>
              Cancel
            </button>
          </div>
        </div>
      </div>
    );
  }

  if (modal.kind === 'commandPalette') {
    const q = cmdQuery.trim().toLowerCase();
    const filtered = allActions
      .filter((a) => !q || a.label.toLowerCase().includes(q) || a.description.toLowerCase().includes(q) || a.category.toLowerCase().includes(q))
      .slice(0, 14);
    return (
      <div className="modal-backdrop" onClick={onClose}>
        <div className="winui-dialog" style={{ width: 560, alignSelf: 'flex-start', marginTop: 84 }} onClick={(e) => e.stopPropagation()}>
          <div className="winui-dialog-body" style={{ padding: 16 }}>
            <div style={{ fontWeight: 600, fontSize: 15, marginBottom: 8 }}>Command Palette</div>
            <input
              autoFocus
              value={cmdQuery}
              placeholder="Type a command (e.g. 'dual pane', 'bulk rename', 'columns', 'theme')..."
              onChange={(e) => { setCmdQuery(e.target.value); setCmdIdx(0); }}
              onKeyDown={(e) => {
                if (e.key === 'ArrowDown' && filtered.length > 0) {
                  e.preventDefault();
                  setCmdIdx((i) => (i + 1) % filtered.length);
                } else if (e.key === 'ArrowUp' && filtered.length > 0) {
                  e.preventDefault();
                  setCmdIdx((i) => (i - 1 + filtered.length) % filtered.length);
                } else if (e.key === 'Enter' && filtered[cmdIdx]) {
                  onExecuteCommand(filtered[cmdIdx].code);
                  onClose();
                } else if (e.key === 'Escape') {
                  onClose();
                }
              }}
              style={{ width: '100%', padding: '7px 10px', borderRadius: 6, border: '1px solid var(--border)', background: 'var(--surface-bg)', color: 'var(--text-primary)' }}
            />
            <div style={{ marginTop: 10, maxHeight: 290, overflowY: 'auto' }}>
              {filtered.map((a, idx) => (
                <div
                  key={a.id}
                  onClick={() => { onExecuteCommand(a.code); onClose(); }}
                  style={{
                    display: 'flex',
                    justifyContent: 'space-between',
                    alignItems: 'center',
                    padding: '7px 10px',
                    borderRadius: 5,
                    cursor: 'pointer',
                    background: idx === cmdIdx ? 'var(--selected-bg)' : 'transparent',
                  }}
                >
                  <div>
                    <span style={{ fontWeight: 500 }}>{a.label}</span>
                    <span style={{ color: 'var(--text-secondary)', marginLeft: 8, fontSize: 12 }}>— {a.description}</span>
                  </div>
                  {a.defaultHotkey && <span className="menu-shortcut">{a.defaultHotkey}</span>}
                </div>
              ))}
            </div>
          </div>
          <div className="winui-dialog-footer">
            <button className="btn-secondary" onClick={onClose}>Close (Esc)</button>
          </div>
        </div>
      </div>
    );
  }

  if (modal.kind === 'conflict') {
    return (
      <div className="modal-backdrop" onClick={onClose}>
        <div className="winui-dialog" style={{ width: 460 }} onClick={(e) => e.stopPropagation()}>
          <div className="winui-dialog-body">
            <div style={{ fontSize: 18, fontWeight: 600, marginBottom: 6 }}>File Name Conflict</div>
            <div style={{ color: 'var(--warning)', marginBottom: 10 }}>
              {modal.conflicts.length} item(s) already exist in {modal.destDir}:
            </div>
            <div style={{ maxHeight: 130, overflowY: 'auto', fontSize: 12.5 }}>
              {modal.conflicts.map((c) => <div key={c}>• {c}</div>)}
            </div>
          </div>
          <div className="winui-dialog-footer">
            <button className="btn-primary" onClick={() => { onResolveConflict(modal.sources, modal.destDir, modal.isMove, 'Replace'); onClose(); }}>Replace</button>
            <button className="btn-secondary" onClick={() => { onResolveConflict(modal.sources, modal.destDir, modal.isMove, 'KeepBoth'); onClose(); }}>Keep both</button>
            <button className="btn-secondary" onClick={() => { onResolveConflict(modal.sources, modal.destDir, modal.isMove, 'Skip'); onClose(); }}>Skip</button>
            <button className="btn-secondary" onClick={onClose}>Cancel</button>
          </div>
        </div>
      </div>
    );
  }

  if (modal.kind === 'addItem') {
    return (
      <div className="modal-backdrop" onClick={onClose}>
        <div className="winui-dialog" style={{ width: 420 }} onClick={(e) => e.stopPropagation()}>
          <div className="winui-dialog-body">
            <div style={{ fontSize: 18, fontWeight: 600, marginBottom: 10 }}>Create New Item</div>
            <div style={{ display: 'flex', gap: 6, marginBottom: 12 }}>
              {([['folder', 'Folder', 'New folder'], ['file', 'File', 'New file.txt'], ['shortcut', 'Shortcut', 'New Shortcut']] as const).map(([k, lbl, defName]) => (
                <button
                  key={k}
                  className={addKind === k ? 'btn-primary' : 'btn-secondary'}
                  style={{ height: 28, minWidth: 80 }}
                  onClick={() => { setAddKind(k); setAddName(defName); }}
                >
                  {lbl}
                </button>
              ))}
            </div>
            <div style={{ fontSize: 12, color: 'var(--text-secondary)', marginBottom: 4 }}>Location: {modal.parentDir}</div>
            <input
              autoFocus
              value={addName}
              onChange={(e) => setAddName(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && addName.trim()) {
                  onCreateItem(modal.parentDir, addKind, addName.trim(), addTarget, addArgs);
                  onClose();
                } else if (e.key === 'Escape') onClose();
              }}
              style={{ width: '100%', padding: '7px 10px', borderRadius: 5, border: '1px solid var(--border)', background: 'var(--surface-bg)', color: 'var(--text-primary)' }}
            />
            {addKind === 'shortcut' && (
              <div style={{ marginTop: 10, display: 'flex', flexDirection: 'column', gap: 8 }}>
                <input value={addTarget} placeholder="Target path (e.g. C:\Windows\notepad.exe)" onChange={(e) => setAddTarget(e.target.value)} style={{ width: '100%', padding: '6px 8px', borderRadius: 5, border: '1px solid var(--border)' }} />
                <input value={addArgs} placeholder="Arguments (optional)" onChange={(e) => setAddArgs(e.target.value)} style={{ width: '100%', padding: '6px 8px', borderRadius: 5, border: '1px solid var(--border)' }} />
              </div>
            )}
          </div>
          <div className="winui-dialog-footer">
            <button className="btn-primary" disabled={!addName.trim()} onClick={() => { onCreateItem(modal.parentDir, addKind, addName.trim(), addTarget, addArgs); onClose(); }}>Create</button>
            <button className="btn-secondary" onClick={onClose}>Cancel</button>
          </div>
        </div>
      </div>
    );
  }

  if (modal.kind === 'bulkRename') {
    const validAll = brPreviews.every((p) => p.is_valid && !p.has_conflict);
    return (
      <div className="modal-backdrop" onClick={onClose}>
        <div className="winui-dialog" style={{ width: 620 }} onClick={(e) => e.stopPropagation()}>
          <div className="winui-dialog-body">
            <div style={{ fontSize: 18, fontWeight: 600, marginBottom: 10 }}>Bulk Rename ({modal.items.length} items)</div>
            <div style={{ display: 'grid', gridTemplateColumns: '150px 1fr', gap: 8, alignItems: 'center' }}>
              <span>Pattern ({'{name}, {n:03}'})</span>
              <input value={brSpec.pattern} onChange={(e) => setBrSpec({ ...brSpec, pattern: e.target.value })} />
              <span>Find</span>
              <input value={brSpec.find} onChange={(e) => setBrSpec({ ...brSpec, find: e.target.value })} />
              <span>Replace</span>
              <input value={brSpec.replace} onChange={(e) => setBrSpec({ ...brSpec, replace: e.target.value })} />
              <span>Prefix / Suffix</span>
              <div style={{ display: 'flex', gap: 6 }}>
                <input placeholder="Prefix" value={brSpec.prefix} onChange={(e) => setBrSpec({ ...brSpec, prefix: e.target.value })} />
                <input placeholder="Suffix" value={brSpec.suffix} onChange={(e) => setBrSpec({ ...brSpec, suffix: e.target.value })} />
              </div>
              <span>Options</span>
              <div style={{ display: 'flex', gap: 12 }}>
                <label><input type="checkbox" checked={brSpec.use_regex} onChange={(e) => setBrSpec({ ...brSpec, use_regex: e.target.checked })} /> Regex</label>
                <label><input type="checkbox" checked={brSpec.case_sensitive} onChange={(e) => setBrSpec({ ...brSpec, case_sensitive: e.target.checked })} /> Case sensitive</label>
                <label><input type="checkbox" checked={brSpec.include_extension} onChange={(e) => setBrSpec({ ...brSpec, include_extension: e.target.checked })} /> Ext</label>
              </div>
              <span>Case</span>
              <div style={{ display: 'flex', gap: 6 }}>
                {(['Keep', 'Lowercase', 'Uppercase', 'TitleCase'] as RenameCaseMode[]).map((cm) => (
                  <button key={cm} className={brSpec.case_mode === cm ? 'btn-primary' : 'btn-secondary'} style={{ height: 26, minWidth: 68 }} onClick={() => setBrSpec({ ...brSpec, case_mode: cm })}>{cm}</button>
                ))}
              </div>
            </div>
            <div className="menu-divider" style={{ margin: '12px 0' }} />
            <div style={{ fontWeight: 600, marginBottom: 6 }}>Preview</div>
            <div style={{ maxHeight: 190, overflowY: 'auto', fontSize: 12.5 }}>
              {brPreviews.map((p) => (
                <div key={p.original_path} style={{ display: 'flex', gap: 8, padding: '2px 0' }}>
                  <span>{p.original_name}</span>
                  <span>→</span>
                  <span style={{ fontWeight: 600, color: !p.is_valid || p.has_conflict ? 'var(--danger)' : 'var(--success)' }}>{p.new_name}</span>
                  {p.has_conflict && <span style={{ color: 'var(--danger)' }}>(conflict)</span>}
                </div>
              ))}
            </div>
          </div>
          <div className="winui-dialog-footer">
            <button
              className="btn-primary"
              disabled={!validAll}
              onClick={async () => {
                try {
                  const n = await api.executeBulkRename(modal.items, brSpec);
                  onToast(`Renamed ${n} item(s)`);
                  onRefresh();
                  onClose();
                } catch (e) {
                  onToast(String(e));
                }
              }}
            >
              Rename All
            </button>
            <button className="btn-secondary" onClick={onClose}>Cancel</button>
          </div>
        </div>
      </div>
    );
  }

  if (modal.kind === 'properties') {
    const e = propData?.entry;
    return (
      <div className="modal-backdrop" onClick={onClose}>
        <div className="winui-dialog" style={{ width: 550 }} onClick={(ev) => ev.stopPropagation()}>
          <div className="winui-dialog-body">
            <div style={{ fontSize: 18, fontWeight: 600, marginBottom: 10 }}>
              Properties {e ? `— ${e.name}` : ''}
            </div>
            <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap', marginBottom: 12 }}>
              {([
                ['general', 'General'],
                ['security', 'Security'],
                ['details', 'Details'],
                ['hashes', 'Hashes'],
                ['signatures', 'Signatures'],
                ['tags', 'Tags'],
                ['shortcut', 'Shortcut'],
              ] as const).map(([k, lbl]) => (
                <button
                  key={k}
                  className={propTab === k ? 'btn-primary' : 'btn-secondary'}
                  style={{ height: 28, minWidth: 66, padding: '0 10px' }}
                  onClick={() => setPropTab(k)}
                >
                  {lbl}
                </button>
              ))}
            </div>

            {!propData ? (
              <div>Loading properties...</div>
            ) : (
              <div style={{ maxHeight: 330, overflowY: 'auto' }}>
                {propTab === 'general' && e && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                    <div style={{ display: 'flex', gap: 10, alignItems: 'center' }}>
                      <ShellIcon path={e.path} size={36} isDir={isDirEntry(e)} />
                      <input value={propName} onChange={(ev) => setPropName(ev.target.value)} style={{ flex: 1, padding: '6px 8px', border: '1px solid var(--border)', borderRadius: 5 }} />
                    </div>
                    <div><b>Type:</b> {e.type_name}</div>
                    <div><b>Location:</b> {e.path}</div>
                    {propData.folderStats ? (
                      <div><b>Size:</b> {formatSize(propData.folderStats[0], settings.folders.size_unit_format)} ({propData.folderStats[1]} files, {propData.folderStats[2]} folders)</div>
                    ) : e.size_bytes !== null ? (
                      <div><b>Size:</b> {formatSize(e.size_bytes, settings.folders.size_unit_format)} ({e.size_bytes} bytes)</div>
                    ) : null}
                    <div><b>Created:</b> {formatDateTime(e.created, settings.general.date_time_format)}</div>
                    <div><b>Modified:</b> {formatDateTime(e.modified, settings.general.date_time_format)}</div>
                    <div style={{ display: 'flex', gap: 14, marginTop: 4 }}>
                      <label><input type="checkbox" checked={propReadonly} onChange={(ev) => setPropReadonly(ev.target.checked)} /> Read-only</label>
                      <label><input type="checkbox" checked={propHidden} onChange={(ev) => setPropHidden(ev.target.checked)} /> Hidden</label>
                    </div>
                    <button
                      className="btn-secondary"
                      style={{ alignSelf: 'flex-start' }}
                      onClick={async () => {
                        await api.applyProperties(e.path, propName, propReadonly, propHidden);
                        onToast('Properties updated');
                        onRefresh();
                      }}
                    >
                      Apply Name & Attributes
                    </button>
                  </div>
                )}

                {propTab === 'security' && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                    {propData.acls.length === 0 ? <div>No ACL entries readable.</div> : propData.acls.map((a, i) => (
                      <div key={i} style={{ display: 'flex', gap: 8, fontSize: 12.5 }}>
                        <span style={{ color: a.kind === 'Allow' ? 'var(--success)' : 'var(--danger)', fontWeight: 600 }}>{a.kind}</span>
                        <b>{a.principal}</b>
                        <span>— {a.rights}</span>
                      </div>
                    ))}
                  </div>
                )}

                {propTab === 'details' && e && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                    <div><b>Full Path:</b> {e.path}</div>
                    <div><b>Extension:</b> {e.extension || 'None'}</div>
                    <div><b>Compressed:</b> {String(e.attributes.compressed)} | <b>Encrypted:</b> {String(e.attributes.encrypted)}</div>
                    <div style={{ fontWeight: 600, marginTop: 8 }}>Alternate Data Streams</div>
                    {propData.streams.length === 0 ? <div>No alternate streams found.</div> : propData.streams.map(([name, sz]) => (
                      <div key={name}>{name} ({sz} B)</div>
                    ))}
                  </div>
                )}

                {propTab === 'hashes' && e && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                    {isDirEntry(e) ? <div>Hashes apply to files only.</div> : (
                      <>
                        {!hashes && !hashesBusy && (
                          <button className="btn-primary" style={{ alignSelf: 'flex-start' }} onClick={async () => {
                            setHashesBusy(true);
                            try {
                              setHashes(await api.computeHashes(e.path));
                            } finally {
                              setHashesBusy(false);
                            }
                          }}>
                            Compute MD5 / SHA-1 / SHA-256 / SHA-512 / CRC32
                          </button>
                        )}
                        {hashesBusy && <div>Computing hashes...</div>}
                        {hashes && (
                          <>
                            {([['MD5', hashes.md5], ['SHA-1', hashes.sha1], ['SHA-256', hashes.sha256], ['SHA-512', hashes.sha512], ['CRC32', hashes.crc32]] as const).map(([lbl, val]) => (
                              <div key={lbl} style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 12 }}>
                                <b style={{ width: 65 }}>{lbl}:</b>
                                <code style={{ flex: 1, wordBreak: 'break-all' }}>{val}</code>
                                <button className="btn-secondary" style={{ height: 24, minWidth: 50 }} onClick={() => { api.copyText(val); onToast(`${lbl} copied`); }}>Copy</button>
                              </div>
                            ))}
                            <input placeholder="Paste expected hash to verify..." value={hashVerify} onChange={(ev) => setHashVerify(ev.target.value)} style={{ padding: '6px 8px', border: '1px solid var(--border)', borderRadius: 5 }} />
                            {hashVerify.trim() && (
                              <div style={{ fontWeight: 600, color: [hashes.md5, hashes.sha1, hashes.sha256, hashes.sha512, hashes.crc32].some((v) => v.toLowerCase() === hashVerify.trim().toLowerCase()) ? 'var(--success)' : 'var(--danger)' }}>
                                {[hashes.md5, hashes.sha1, hashes.sha256, hashes.sha512, hashes.crc32].some((v) => v.toLowerCase() === hashVerify.trim().toLowerCase()) ? '✓ Hash matches!' : '✗ Does not match'}
                              </div>
                            )}
                          </>
                        )}
                      </>
                    )}
                  </div>
                )}

                {propTab === 'signatures' && (
                  <div>
                    {propData.signature ? (
                      <>
                        <div><b>Signed:</b> {String(propData.signature.is_signed)}</div>
                        <div><b>Valid:</b> {String(propData.signature.is_valid)}</div>
                        <div><b>Status:</b> {propData.signature.status_message}</div>
                      </>
                    ) : <div>Signature verification applies to files only.</div>}
                  </div>
                )}

                {propTab === 'tags' && e && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                    {settings.file_tags.map((t) => {
                      const has = e.tags.includes(t.uid);
                      return (
                        <label key={t.uid} style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                          <input
                            type="checkbox"
                            checked={has}
                            onChange={async (ev) => {
                              const next = ev.target.checked ? [...e.tags, t.uid] : e.tags.filter((u) => u !== t.uid);
                              await api.setFileTags([e.path], next);
                              setPropData({ ...propData, entry: { ...e, tags: next } });
                              onRefresh();
                            }}
                          />
                          <span style={{ color: t.color_hex }}>● {t.name}</span>
                        </label>
                      );
                    })}
                  </div>
                )}

                {propTab === 'shortcut' && (
                  <div>{propData.shortcutTarget ? `Target: ${propData.shortcutTarget}` : 'Not a shortcut (.lnk).'}</div>
                )}
              </div>
            )}
          </div>
          <div className="winui-dialog-footer" style={{ justifyContent: 'space-between' }}>
            <button className="btn-secondary" onClick={() => propData && api.openClassicProperties(propData.entry.path)}>Windows Properties</button>
            <button className="btn-primary" onClick={onClose}>Close</button>
          </div>
        </div>
      </div>
    );
  }

  if (modal.kind === 'createArchive') {
    return (
      <div className="modal-backdrop" onClick={onClose}>
        <div className="winui-dialog" style={{ width: 440 }} onClick={(e) => e.stopPropagation()}>
          <div className="winui-dialog-body">
            <div style={{ fontSize: 18, fontWeight: 600, marginBottom: 8 }}>Create Archive ({modal.sources.length} item(s))</div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
              <input value={archName} onChange={(e) => setArchName(e.target.value)} placeholder="Archive name" />
              <div style={{ display: 'flex', gap: 6 }}>
                {(['Zip', 'SevenZip', 'Tar', 'TarGz'] as ArchiveFormat[]).map((f) => (
                  <button key={f} className={archFmt === f ? 'btn-primary' : 'btn-secondary'} style={{ height: 28, minWidth: 65 }} onClick={() => setArchFmt(f)}>{f}</button>
                ))}
              </div>
              <div style={{ display: 'flex', gap: 6 }}>
                {(['Store', 'Fast', 'Normal', 'Ultra'] as CompressionLevel[]).map((l) => (
                  <button key={l} className={archLvl === l ? 'btn-primary' : 'btn-secondary'} style={{ height: 28, minWidth: 65 }} onClick={() => setArchLvl(l)}>{l}</button>
                ))}
              </div>
              <input type="password" value={archPass} onChange={(e) => setArchPass(e.target.value)} placeholder="Password (optional)" />
            </div>
          </div>
          <div className="winui-dialog-footer">
            <button
              className="btn-primary"
              onClick={() => {
                const ext = archFmt === 'SevenZip' ? '7z' : archFmt === 'Tar' ? 'tar' : archFmt === 'TarGz' ? 'tar.gz' : 'zip';
                onCompressArchive(modal.sources, `${modal.destDir}\\${archName.trim()}.${ext}`, archFmt, archLvl, archPass);
                onClose();
              }}
            >
              Create
            </button>
            <button className="btn-secondary" onClick={onClose}>Cancel</button>
          </div>
        </div>
      </div>
    );
  }

  if (modal.kind === 'extractArchive') {
    return (
      <div className="modal-backdrop" onClick={onClose}>
        <div className="winui-dialog" style={{ width: 440 }} onClick={(e) => e.stopPropagation()}>
          <div className="winui-dialog-body">
            <div style={{ fontSize: 18, fontWeight: 600, marginBottom: 8 }}>Extract Archive</div>
            <div style={{ fontSize: 12, color: 'var(--text-secondary)', marginBottom: 8 }}>{modal.archivePath}</div>
            <input value={extractDest} onChange={(e) => setExtractDest(e.target.value)} style={{ width: '100%', marginBottom: 8 }} />
            <input type="password" value={extractPass} onChange={(e) => setExtractPass(e.target.value)} placeholder="Password (if encrypted)" style={{ width: '100%' }} />
          </div>
          <div className="winui-dialog-footer">
            <button className="btn-primary" onClick={() => { onExtractArchive(modal.archivePath, extractDest, extractPass); onClose(); }}>Extract</button>
            <button className="btn-secondary" onClick={onClose}>Cancel</button>
          </div>
        </div>
      </div>
    );
  }

  if (modal.kind === 'gitClone') {
    return (
      <div className="modal-backdrop" onClick={onClose}>
        <div className="winui-dialog" style={{ width: 420 }} onClick={(e) => e.stopPropagation()}>
          <div className="winui-dialog-body">
            <div style={{ fontSize: 18, fontWeight: 600, marginBottom: 8 }}>Clone Git Repository</div>
            <input value={gitUrl} onChange={(e) => setGitUrl(e.target.value)} placeholder="Repository URL" style={{ width: '100%', marginBottom: 8 }} />
            <input value={gitFolder} onChange={(e) => setGitFolder(e.target.value)} placeholder="Folder name (optional)" style={{ width: '100%' }} />
          </div>
          <div className="winui-dialog-footer">
            <button className="btn-primary" onClick={async () => { try { await api.gitClone(gitUrl, modal.destParent, gitFolder); onRefresh(); } catch (e) { onToast(String(e)); } onClose(); }}>Clone</button>
            <button className="btn-secondary" onClick={onClose}>Cancel</button>
          </div>
        </div>
      </div>
    );
  }

  if (modal.kind === 'gitBranch') {
    return (
      <div className="modal-backdrop" onClick={onClose}>
        <div className="winui-dialog" style={{ width: 380 }} onClick={(e) => e.stopPropagation()}>
          <div className="winui-dialog-body">
            <div style={{ fontSize: 18, fontWeight: 600, marginBottom: 8 }}>Create Git Branch</div>
            <input value={branchName} onChange={(e) => setBranchName(e.target.value)} placeholder="New branch name" style={{ width: '100%' }} />
          </div>
          <div className="winui-dialog-footer">
            <button className="btn-primary" onClick={async () => { try { await api.gitAction(modal.repoRoot, ['checkout', '-b', branchName.trim()]); onRefresh(); } catch (e) { onToast(String(e)); } onClose(); }}>Create</button>
            <button className="btn-secondary" onClick={onClose}>Cancel</button>
          </div>
        </div>
      </div>
    );
  }

  return null;
};
