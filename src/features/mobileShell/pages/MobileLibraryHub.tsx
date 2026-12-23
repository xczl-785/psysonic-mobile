import { useEffect } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { usePlaylistStore, playlistDetailPath } from '@/features/playlist';
import { useOfflineBrowseActive } from '@/features/offline';
import { AlbumCoverArtImage } from '@/cover/AlbumCoverArtImage';
import { coverServerScopeForServerId } from '@/cover/serverScope';
import { deriveEffectiveLibraryBrowseServerIds } from '@/lib/library/libraryBrowseScope';
import { ownedEntityKey } from '@/lib/util/ownedEntityKey';
import { useAuthStore } from '@/store/authStore';
import { useNavigate } from 'react-router';
import { useTranslation } from 'react-i18next';
import { AlarmClock, ChevronRight, Clock3, Disc3, FolderCog, HardDriveDownload, Heart, ListMusic, Music2, UserRound, type LucideIcon } from 'lucide-react';
import { useMobileNavItems } from '@/features/sidebar';
import { NOT_IN_TOUCH_LIBRARY as NOT_IN_LIBRARY } from '@/config/navRoutes';
import { IS_ANDROID } from '@/lib/util/platform';
import { ANDROID_ALARM_AVAILABLE } from '@/features/mobileShell/alarm/alarmAvailability';
import { nextAlarmTime, useAlarmStore } from '@/features/mobileShell/alarm/alarmStore';
import { alarmClock } from '@/features/mobileShell/alarm/alarmFormat';

function HubRow({ icon: Icon, label, detail, onClick }: {
  icon: LucideIcon; label: string; detail?: string; onClick: () => void;
}) {
  return (
    <button type="button" className="mobile-list-row mobile-list-row--plain" onClick={onClick}>
      <Icon className="mobile-list-row__icon" size={24} strokeWidth={1.8} aria-hidden="true" />
      <span className="mobile-list-row__label">{label}</span>
      {detail && <span className="mobile-list-row__detail">{detail}</span>}
      <ChevronRight className="mobile-list-row__chevron" size={18} aria-hidden="true" />
    </button>
  );
}

/**
 * Library hub: core shortcuts and owned playlists first, other configured
 * browse routes remain reachable below in their existing order.
 */
export default function MobileLibraryHub() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { items } = useMobileNavItems(NOT_IN_LIBRARY);
  const local=useAuthStore(s=>s.servers.some(server=>server.id===s.activeServerId && server.kind==='local'));
  const playlists = usePlaylistStore(s => s.playlists);
  const fetchPlaylists = usePlaylistStore(s => s.fetchPlaylists);
  const playlistsLoading = usePlaylistStore(s => s.playlistsLoading);
  const scopeVersion = useAuthStore(s => s.libraryBrowseScopeVersion);
  const offlineBrowseActive = useOfflineBrowseActive();
  const auth = useAuthStore(useShallow(s => ({ servers: s.servers, activeServerId: s.activeServerId, libraryBrowseServerIds: s.libraryBrowseServerIds })));
  const scope = new Set(offlineBrowseActive && auth.activeServerId ? [auth.activeServerId] : deriveEffectiveLibraryBrowseServerIds(auth));
  const ownedPlaylists = playlists.filter(playlist => playlist.serverId && scope.has(playlist.serverId));
  useEffect(() => { void fetchPlaylists(); }, [fetchPlaylists, scopeVersion, offlineBrowseActive]);
  const shortcutItems = [
    { key: '/tracks', icon: Music2, label: t(local ? 'login.localLibrary' : 'sidebar.tracks'), onClick: () => navigate('/tracks') },
    ...(local ? [{ key: 'manage', icon: FolderCog, label: t('settings.addLocalMusicFolders'), onClick: () => navigate('/settings', { state: { tab: 'servers', localSourceId: auth.activeServerId } }) }] : []),
    { key: '/statistics', icon: Clock3, label: t('home.recentlyPlayed'), onClick: () => navigate('/statistics') },
    { key: '/albums', icon: Disc3, label: t('sidebar.allAlbums'), onClick: () => navigate('/albums') },
    { key: '/artists', icon: UserRound, label: t('sidebar.artists'), onClick: () => navigate('/artists') },
  ].filter(item => item.key === 'manage' || item.key === '/statistics' || items.some(nav => nav.to === item.key));
  const primaryRoutes = new Set(shortcutItems.map(item => item.key).concat('/favorites'));

  // Android: the music alarm, with the next one that rings.
  const nextAlarm = useAlarmStore(s => s.alarms
    .map(alarm => ({ alarm, at: nextAlarmTime(alarm) }))
    .filter(entry => entry.at)
    .sort((a, b) => a.at!.getTime() - b.at!.getTime())[0]?.alarm);

  return (
    <div className="mobile-page mobile-library-hub">
      <h1 className="mobile-large-title">{t('sidebar.library')}</h1>
      <nav className="mobile-library-hub__shortcuts" aria-label={t('sidebar.library')}>
        {shortcutItems.map(({ key, icon: Icon, label, onClick }) => (
          <button key={key} type="button" onClick={onClick} className="mobile-library-hub__shortcut">
            <span className="mobile-library-hub__shortcut-icon"><Icon size={24} strokeWidth={1.8} aria-hidden="true" /></span>
            <span>{label}</span>
          </button>
        ))}
      </nav>
      <button type="button" className="mobile-library-hub__liked" onClick={() => navigate('/favorites')}>
        <span className="mobile-library-hub__liked-cover"><Heart size={30} fill="currentColor" aria-hidden="true" /></span>
        <strong>{t('favorites.likedMusic')}</strong>
        <ChevronRight size={20} aria-hidden="true" />
      </button>
      <section className="mobile-library-hub__playlists">
        <button className="mobile-library-hub__section-title" type="button" onClick={() => navigate('/playlists')}>
          <h2>{t('playlists.title')}</h2><ChevronRight size={18} aria-hidden="true" />
        </button>
        {ownedPlaylists.map(playlist => (
          <button type="button" className="mobile-library-hub__playlist" key={ownedEntityKey(playlist)}
            onClick={() => navigate(playlistDetailPath(playlist))}>
            <span className="mobile-library-hub__playlist-cover">
              {playlist.coverArt ? <AlbumCoverArtImage albumId={playlist.coverArt} coverArt={playlist.coverArt}
                displayCssPx={52} surface="dense" serverScope={coverServerScopeForServerId(playlist.serverId)}
                libraryResolve={false} alt="" /> : <ListMusic size={25} aria-hidden="true" />}
            </span>
            <span className="mobile-library-hub__playlist-label">
              <strong>{playlist.name}</strong><small>{t('playlists.songs', { count: playlist.songCount })}</small>
            </span>
            <ChevronRight size={18} aria-hidden="true" />
          </button>
        ))}
        {!playlistsLoading && ownedPlaylists.length === 0 &&
          <p className="mobile-library-hub__empty">{t('playlists.empty')}</p>}
      </section>
      <nav className="mobile-hub-list" aria-label={t('sidebar.more')}>
        {!local && <HubRow icon={HardDriveDownload} label={t('connection.downloaded')} onClick={() => navigate('/offline')} />}
        {IS_ANDROID && ANDROID_ALARM_AVAILABLE && (
          <HubRow
            icon={AlarmClock}
            label={t('alarm.titlePlural')}
            detail={nextAlarm ? alarmClock(nextAlarm) : undefined}
            onClick={() => navigate('/alarm')}
          />
        )}
        {items.filter(item => !primaryRoutes.has(item.to)).map(item => (
          <HubRow
            key={item.to}
            icon={item.icon as LucideIcon}
            label={t(item.labelKey, { defaultValue: item.defaultLabel })}
            onClick={() => navigate(item.to)}
          />
        ))}
      </nav>
    </div>
  );
}
