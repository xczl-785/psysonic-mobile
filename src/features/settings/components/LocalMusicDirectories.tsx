import { FolderOpen, Plus, RefreshCw, X } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import type { ServerProfile } from '@/store/authStoreTypes';
import {
  chooseLocalMusicDirectories,
  refreshLocalSource,
  useLocalSourceScans,
} from '@/store/localSourceSession';

export function LocalMusicDirectories({ source }: { source: ServerProfile }) {
  const { t } = useTranslation();
  const [choosing, setChoosing] = useState(false);
  const [pickerFailed, setPickerFailed] = useState(false);
  const scan = useLocalSourceScans(s => s[source.id]);
  const busy = scan?.phase === 'scanning' || choosing;
  const roots = source.localRoots ?? [];
  const addFolders = async () => {
    setChoosing(true);
    setPickerFailed(false);
    try {
      const selected = await chooseLocalMusicDirectories();
      if (selected.length) await refreshLocalSource(source.id, [...roots, ...selected]);
    } catch {
      setPickerFailed(true);
    } finally {
      setChoosing(false);
    }
  };

  return (
    <section className="settings-section">
      <div className="settings-section-header">
        <FolderOpen size={18} />
        <h2>{t('login.localLibrary', { defaultValue: 'Local library' })}</h2>
      </div>
      <div className="settings-card">
        {roots.length === 0 && (
          <div>{t('settings.noLocalMusicFolders', { defaultValue: 'No music folders' })}</div>
        )}
        {roots.map(path => (
          <div key={path} style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', marginBottom: '0.5rem' }}>
            <FolderOpen size={14} aria-hidden />
            <span className="truncate" title={source.localRootNames?.[path] ?? path} style={{ flex: 1 }}>{source.localRootNames?.[path] ?? path}</span>
            <button type="button" className="btn btn-surface" disabled={busy}
              aria-label={t('settings.removeLocalMusicFolder', { path, defaultValue: 'Remove {{path}} from the library' })}
              onClick={() => void refreshLocalSource(source.id, roots.filter(root => root !== path))}>
              <X size={14} aria-hidden />
            </button>
          </div>
        ))}
        <div style={{ display: 'flex', gap: '0.5rem' }}>
          <button type="button" className="btn btn-primary" onClick={() => void addFolders()} disabled={busy}>
            <Plus size={14} />{t('settings.addLocalMusicFolders', { defaultValue: 'Add music folders' })}
          </button>
          <button type="button" className="btn btn-surface" disabled={busy || roots.length === 0}
            onClick={() => void refreshLocalSource(source.id)}>
            <RefreshCw size={14} />{t('settings.refreshLocalMusicFolders', { defaultValue: 'Refresh library' })}
          </button>
        </div>
        <div role="status">
          {scan?.phase === 'scanning' && t('login.scanningLocalLibrary', { defaultValue: 'Scanning…' })}
          {scan?.phase === 'ready' && t('settings.localMusicScanResult', {
            defaultValue: '{{count}} tracks · {{skipped}} skipped', count: scan.trackCount, skipped: scan.skippedCount,
          })}
        </div>
        {(pickerFailed || scan?.phase === 'failed') && (
          <div role="alert">
            {t('settings.localMusicScanError', { defaultValue: 'Unable to read the selected music folders.' })}
          </div>
        )}
      </div>
    </section>
  );
}
