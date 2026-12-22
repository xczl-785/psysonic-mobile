import { useAuthStore } from '@/store/authStore';
import { useLocalSourceScans } from '@/store/localSourceSession';
import { useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router';
import { useTranslation } from 'react-i18next';
import { CloudOff, EyeOff, FolderOpen, Music2, Server, UserRound } from 'lucide-react';
import { MobileRewindRing } from '@/features/stats';
import { usePrivateModeStore } from '@/features/privateMode';
import { useDevOfflineBrowseStore } from '@/features/offline';
import type { ConnectionStatus } from '@/lib/hooks/useConnectionStatus';
import MobileProfileSheet from '@/features/mobileShell/components/MobileProfileSheet';
import MobileSourceSheet from '@/features/mobileShell/components/MobileSourceSheet';
import MobileLiveButton from '@/features/mobileShell/components/MobileLiveButton';
import { useMobileSourceScope } from '@/features/mobileShell/hooks/useMobileSourceScope';

export interface MobileHeaderActionsProps {
  serverName: string;
  connStatus: ConnectionStatus;
  isLan: boolean;
  /** More round buttons, between Live and the profile (the top bar's Orbit button). */
  children?: ReactNode;
}

/**
 * The server chip and the round buttons (private mode, Rewind, Live, profile) with their
 * sheets: on the phone beside the wordmark on the Mainstage, in the sidebar layouts in the
 * top bar beside the search field. The chip sits centred between what comes before it and
 * the round buttons.
 */
export default function MobileHeaderActions({ serverName, connStatus, isLan, children }: MobileHeaderActionsProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const privateMode = usePrivateModeStore(s => s.active);
  const activeId = useAuthStore(s => s.activeServerId);
  const scan = useLocalSourceScans(s => activeId ? s[activeId] : undefined);
  const local = useAuthStore(s => s.servers.some(server => server.id === s.activeServerId && server.kind === 'local'));
  const scanLabel = local && scan?.phase === 'scanning' ? t('login.scanningLocalLibrary')
    : local && scan?.phase === 'failed' ? t('login.localLibraryScanFailed') : null;
  const downloadsOnly = useDevOfflineBrowseStore(s => s.forceOffline) && !local;
  const [profileOpen, setProfileOpen] = useState(false);
  const [sourceOpen, setSourceOpen] = useState(false);
  const scope = useMobileSourceScope();
  // Nothing to choose (one server, at most one library): the chip leads to the server settings, as on desktop.
  const canChoose = scope.multiServer || scope.showLibraries;
  const openSource = () => {
    // "Downloaded music only" is switched off where it was switched on: in the profile sheet.
    if (downloadsOnly) setProfileOpen(true);
    else if (canChoose) setSourceOpen(true);
    else navigate('/settings', { state: { tab: 'servers' } });
  };
  // The chip shows only symbols (the name did not fit and was cut off); the name stays its label.
  const chipLabel = !scope.multiScope ? serverName : scope.unavailableSelection
    ? t('sidebar.serverAvailabilityCount', {
        total: scope.selectedServerIds.length,
        available: scope.effectiveServerIds.length,
      }).replace(/<\/?unavailable>/g, '')
    : t('sidebar.serverSelectionCount', { count: scope.selectedServerIds.length });

  return (
    <>
      {serverName && (downloadsOnly ? (
        <button
          type="button"
          className="mobile-server-chip mobile-server-chip--offline"
          aria-haspopup="dialog"
          onClick={openSource}
        >
          <CloudOff size={14} className="mobile-server-chip__icon" aria-hidden="true" />
          <span className="mobile-server-chip__name">{t('connection.offlineChip')}</span>
        </button>
      ) : (
        <button
          type="button"
          className="mobile-server-chip mobile-server-chip--compact"
          aria-haspopup={canChoose ? 'dialog' : undefined}
          aria-label={scanLabel ?? (scope.hasLibrarySelection ? `${chipLabel} · ${t('sidebar.libraryScope')}` : chipLabel)}
          onClick={openSource}
        >
          {local ? <FolderOpen size={14} className="mobile-server-chip__icon" aria-hidden="true" /> : <Server size={14} className="mobile-server-chip__icon" aria-hidden="true" />}
          {scanLabel && <span className="mobile-server-chip__name" role="status">{scanLabel}</span>}
          {scope.hasLibrarySelection && <Music2 size={13} className="mobile-server-chip__icon" aria-label={t('sidebar.libraryScope')} />}
          <span className="mobile-status-dot" data-status={connStatus} aria-hidden="true" />
        </button>
      ))}
      <span className="mobile-mainstage-header__spacer" />
      {privateMode && (
        <span className="mobile-round-btn mobile-round-btn--flag" role="img" aria-label={t('privateMode.label')}>
          <EyeOff size={19} aria-hidden="true" />
        </span>
      )}
      {!local && <MobileRewindRing />}
      {!local && <MobileLiveButton />}
      {!local && children}
      <button
        type="button"
        className="mobile-round-btn"
        aria-label={`${t('settings.servers')} · ${t('sidebar.settings')}`}
        aria-haspopup="dialog"
        onClick={() => setProfileOpen(true)}
      >
        <UserRound size={21} strokeWidth={1.8} aria-hidden="true" />
      </button>
      {sourceOpen && <MobileSourceSheet onClose={() => setSourceOpen(false)} />}
      {profileOpen && (
        <MobileProfileSheet
          serverName={serverName}
          connStatus={connStatus}
          isLan={isLan}
          onClose={() => setProfileOpen(false)}
        />
      )}
    </>
  );
}
