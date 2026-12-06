import React from 'react';
import { Columns2, GitBranch, Image, LayoutGrid, LayoutList, List, X } from 'lucide-react';
import { AppSettings, DriveInfo, LayoutMode, PaneState, TaskCard, formatSize } from '../types';

interface Props {
  pane: PaneState;
  settings: AppSettings;
  drives: DriveInfo[];
  activeTask: TaskCard | null;
  onSetLayout: (mode: LayoutMode) => void;
  onOpenStatusCenter: () => void;
  onCancelTask: (taskId: string) => void;
}

export const StatusBar: React.FC<Props> = ({
  pane,
  settings,
  drives,
  activeTask,
  onSetLayout,
  onOpenStatusCenter,
  onCancelTask,
}) => {
  if (!settings.appearance.show_status_bar || pane.location.type === 'Settings') return null;

  const selEntries = pane.entries.filter((e) => pane.selected.includes(e.path));
  const selBytes = selEntries.reduce((acc, e) => acc + (e.size_bytes ?? 0), 0);

  const curDrive = pane.location.type === 'Folder'
    ? drives.find((d) => pane.location.type === 'Folder' && pane.location.path.toLowerCase().startsWith(d.path.toLowerCase()))
    : undefined;

  return (
    <div className="status-bar">
      <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
        <span>{pane.entries.length} items</span>
        {selEntries.length > 0 && (
          <span>
            {selEntries.length} selected{selBytes > 0 ? ` (${formatSize(selBytes, settings.folders.size_unit_format)})` : ''}
          </span>
        )}
        {curDrive && curDrive.total_bytes > 0 && (
          <span style={{ color: 'var(--text-tertiary)' }}>
            {formatSize(curDrive.free_bytes, settings.folders.size_unit_format)} free
          </span>
        )}
        {pane.gitState && (
          <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4, color: 'var(--accent)' }}>
            <GitBranch size={12} /> {pane.gitState.branch}
          </span>
        )}
        {activeTask && (
          <div style={{ display: 'inline-flex', alignItems: 'center', gap: 6, background: 'var(--card-bg)', border: '1px solid var(--border)', borderRadius: 4, padding: '1px 6px' }}>
            <button className="icon-btn" style={{ height: 18, fontSize: 11.5, color: 'var(--accent)', padding: '0 4px' }} onClick={onOpenStatusCenter}>
              {activeTask.title} ({Math.round(activeTask.progress * 100)}%)
            </button>
            <button
              className="icon-btn"
              style={{ height: 18, minWidth: 18, padding: 0, color: 'var(--danger)' }}
              title="Cancel operation"
              onClick={() => onCancelTask(activeTask.taskId)}
            >
              <X size={12} />
            </button>
          </div>
        )}
      </div>

      <div style={{ display: 'flex', alignItems: 'center', gap: 2 }}>
        {([
          ['Details', <LayoutList size={13} />, 'Details (Ctrl+Shift+1)'],
          ['List', <List size={13} />, 'List (Ctrl+Shift+2)'],
          ['Cards', <LayoutGrid size={13} />, 'Cards (Ctrl+Shift+3)'],
          ['Grid', <LayoutGrid size={13} />, 'Grid (Ctrl+Shift+4)'],
          ['Columns', <Columns2 size={13} />, 'Columns (Ctrl+Shift+5)'],
          ['Gallery', <Image size={13} />, 'Gallery'],
        ] as [LayoutMode, React.ReactNode, string][]).map(([mode, icon, tip]) => (
          <button
            key={mode}
            className={`icon-btn ${pane.pref.layout === mode ? 'active' : ''}`}
            style={{ height: 22, minWidth: 24, padding: '0 4px' }}
            title={tip}
            onClick={() => onSetLayout(mode)}
          >
            {icon}
          </button>
        ))}
      </div>
    </div>
  );
};
