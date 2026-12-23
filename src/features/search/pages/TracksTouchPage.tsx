import TracksPageChrome from '@/features/search/components/TracksPageChrome';
import TracksOfflineTouch, { TracksTouchSongList } from '@/features/search/components/TracksOfflineTouch';
import { useOfflineBrowseContext } from '@/features/offline';
import { useAuthStore } from '@/store/authStore';
import { deriveLibraryBrowseServerIdsWithFallback } from '@/lib/library/libraryBrowseScope';
import { useSongBrowseList } from '@/features/search/hooks/useSongBrowseList';
import { useInpageScrollSentinel } from '@/lib/hooks/useInpageScrollSentinel';
import { APP_MAIN_SCROLL_VIEWPORT_ID } from '@/constants/appScroll';
import { useTranslation } from 'react-i18next';
import { Music2 } from 'lucide-react';
import { MobileCollectionHeader } from '@/features/mobileShell';

const getScrollRoot = () => document.getElementById(APP_MAIN_SCROLL_VIEWPORT_ID);

function TracksIndexedTouch() {
  const { t } = useTranslation();
  const { songs, hasMore, loading, hasSearched, loadMore } = useSongBrowseList({
    enabled: true, searchQuery: '', indexedOnly: true,
  });
  const bindSentinel = useInpageScrollSentinel({
    active: hasSearched && hasMore && !loading && songs.length > 0,
    getScrollRoot,
    onIntersect: () => { void loadMore(); },
    drainSignal: songs.length,
  });
  return (
    <>
      <MobileCollectionHeader title={t('login.localLibrary')}
        cover={<Music2 size={35} aria-hidden="true" />} coverClassName="mobile-collection-header__symbol"
        meta={hasSearched && !hasMore ? t('playlists.songs', { count: songs.length }) : undefined} />
      {songs.length > 0 && <TracksTouchSongList songs={songs} partial={hasMore} />}
      {loading && <p className="mobile-downloads__empty">{t('common.loading')}</p>}
      {!loading && hasSearched && songs.length === 0 && (
        <p className="mobile-downloads__empty">{t('tracks.count', { count: 0 })}</p>
      )}
      {/* Touch shell hides empty direct content-body children. Keep an observable
          non-empty box so native WebViews actually report the next-page intersection. */}
      {hasMore && <div ref={bindSentinel} aria-hidden="true" data-tracks-pagination-sentinel style={{ minHeight: 1, flexShrink: 0 }}><span /></div>}
    </>
  );
}

/**
 * Touch Tracks: retain remote discovery and downloaded-cache offline browse.
 * Native music folders use the indexed catalogue (including a selected mixed
 * scope), with no dependency on download state or network discovery.
 */
export default function TracksTouchPage() {
  const { active: offlineBrowseActive } = useOfflineBrowseContext();
  const nativeCatalog = useAuthStore(state => deriveLibraryBrowseServerIdsWithFallback(state)
    .some(id => state.servers.some(server => server.id === id && server.kind === 'local')));
  return (
    <div className="content-body animate-fade-in tracks-page tracks-page--touch">
      {!nativeCatalog && <TracksPageChrome hideDiscoveryChrome={offlineBrowseActive} />}
      {nativeCatalog ? <TracksIndexedTouch /> : offlineBrowseActive && <TracksOfflineTouch />}
    </div>
  );
}
