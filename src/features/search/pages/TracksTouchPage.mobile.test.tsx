import { beforeEach, describe, expect, it, vi } from 'vitest';
import { act, fireEvent, screen, waitFor } from '@testing-library/react';
import { renderWithProviders } from '@/test/helpers/renderWithProviders';
import { resetAllStores } from '@/test/helpers/storeReset';
import { makeSubsonicSong } from '@/test/helpers/factories';
import { useAuthStore } from '@/store/authStore';
import { usePlayerStore } from '@/features/playback/store/playerStore';
import { bumpLibrarySyncRevision } from '@/store/offlineLocalLibrarySyncRevision';
import { clearSongBrowsePageCache } from '@/features/search/hooks/songBrowsePageCache';
import type { SubsonicSong } from '@/lib/api/subsonicTypes';
import TracksTouchPage from './TracksTouchPage';
import { latestIntersectionObserver } from '@/test/mocks/browser';

const mocks = vi.hoisted(() => ({
  scopePage: vi.fn(),
  fallbackIndex: vi.fn(),
  random: vi.fn(),
  rated: vi.fn(),
  networkBrowse: vi.fn(),
  networkSearch: vi.fn(),
  offlinePage: vi.fn(),
  offlineActive: false,
}));

vi.mock('@/lib/library/advancedSearchLocal', async original => ({
  ...(await original<typeof import('@/lib/library/advancedSearchLocal')>()),
  runLocalSongScopeBrowse: mocks.scopePage,
  runLocalSongBrowse: mocks.fallbackIndex,
}));
vi.mock('@/lib/api/subsonicLibrary', async original => ({
  ...(await original<typeof import('@/lib/api/subsonicLibrary')>()),
  getRandomSongs: mocks.random,
}));
vi.mock('@/lib/api/navidromeBrowse', async original => ({
  ...(await original<typeof import('@/lib/api/navidromeBrowse')>()),
  ndListSongs: mocks.rated,
  ndListSongsForServer: mocks.networkBrowse,
}));
vi.mock('@/lib/api/subsonicSearch', async original => ({
  ...(await original<typeof import('@/lib/api/subsonicSearch')>()),
  searchSongsPagedForServer: mocks.networkSearch,
}));
vi.mock('@/features/offline', async original => ({
  ...(await original<typeof import('@/features/offline')>()),
  fetchOfflineLocalBrowsableSongPage: mocks.offlinePage,
  useOfflineBrowseContext: () => ({ active: mocks.offlineActive }),
}));
vi.mock('@/cover/AlbumCoverArtImage', () => ({ AlbumCoverArtImage: () => null }));
vi.mock('@/features/mobileShell', async original => ({
  ...(await original<typeof import('@/features/mobileShell')>()),
  MobileVirtualSongList: ({ songs, onPlay }: { songs: SubsonicSong[]; onPlay: (i: number) => void }) => (
    <ol>{songs.map((song, i) => <li key={song.id}><button onClick={() => onPlay(i)}>{song.title}</button></li>)}</ol>
  ),
}));

const localId = 'local-01234567-89ab-cdef-0123-456789abcdef';
const localSong = makeSubsonicSong({ id: 'alpha', title: 'Alpha native track', serverId: localId });
const addedSong = makeSubsonicSong({ id: 'beta', title: 'Beta native track', serverId: localId });
const remoteSong = makeSubsonicSong({ id:'remote', title:'Remote track', serverId:'remote' });

function seedLocal() {
  useAuthStore.setState({
    servers: [{ id: localId, kind: 'local', name: 'Music', url: '', username: '', password: '', localRoots: ['opaque-root'] }],
    activeServerId: localId, libraryBrowseServerIds: [localId], libraryBrowseSelectionByServer: {},
    musicFoldersByServer: { [localId]: [{ id: 'root', name: 'Music' }] },
  });
}

function seedRemote() {
  useAuthStore.setState({
    servers: [{ id:'remote', name:'Remote', url:'https://music.example.org', username:'u', password:'p' }],
    activeServerId:'remote', libraryBrowseServerIds:['remote'],
  });
}

describe('touch Tracks local catalogue and remote discovery', () => {
  beforeEach(() => {
    resetAllStores();
    clearSongBrowsePageCache();
    mocks.offlineActive = false;
    mocks.scopePage.mockReset().mockResolvedValue({ songs: [localSong], hasMore: false });
    mocks.fallbackIndex.mockReset().mockResolvedValue(null);
    mocks.random.mockReset().mockResolvedValue([remoteSong]);
    mocks.rated.mockReset().mockResolvedValue([]);
    mocks.networkBrowse.mockReset().mockResolvedValue([]);
    mocks.networkSearch.mockReset().mockResolvedValue([]);
    mocks.offlinePage.mockReset().mockResolvedValue({ songs: [remoteSong], hasMore: false });
  });

  it('shows indexed native originals and plays their owned rows without any remote request', async () => {
    seedLocal();
    const playTrack = vi.fn();
    usePlayerStore.setState({ playTrack });
    renderWithProviders(<TracksTouchPage />);
    fireEvent.click(await screen.findByRole('button', { name:'Alpha native track' }));
    expect(playTrack).toHaveBeenCalledWith(
      expect.objectContaining({ id:'alpha', serverId:localId }),
      [expect.objectContaining({ id:'alpha', serverId:localId })],
    );
    expect(mocks.scopePage).toHaveBeenCalledWith(localId, 50, null, expect.objectContaining({ serverIds:[localId] }));
    expect(mocks.random).not.toHaveBeenCalled();
    expect(mocks.rated).not.toHaveBeenCalled();
    expect(mocks.offlinePage).not.toHaveBeenCalled();
    expect(mocks.networkBrowse).not.toHaveBeenCalled();
    expect(mocks.networkSearch).not.toHaveBeenCalled();
    mocks.scopePage.mockResolvedValue({ songs:[localSong, addedSong], hasMore:false });
    act(() => bumpLibrarySyncRevision(localId));
    expect(await screen.findByRole('button', { name:'Beta native track' })).toBeInTheDocument();
  });

  it('keeps the native cursor sentinel visible to the touch shell and drains 121 songs across three pages', async () => {
    seedLocal();
    const fixture = Array.from({ length: 121 }, (_, i) => makeSubsonicSong({ id: `native-${i + 1}`, title: `Native track ${i + 1}`, serverId: localId }));
    mocks.scopePage
      .mockResolvedValueOnce({ songs: fixture.slice(0, 50), hasMore: true, nextCursor: 'page-2' })
      .mockResolvedValueOnce({ songs: fixture.slice(50, 100), hasMore: true, nextCursor: 'page-3' })
      .mockResolvedValueOnce({ songs: fixture.slice(100), hasMore: false, nextCursor: null });
    const { container } = renderWithProviders(<TracksTouchPage />);
    expect(await screen.findByRole('button', { name: 'Native track 50' })).toBeInTheDocument();
    const sentinel = container.querySelector('[data-tracks-pagination-sentinel]')!;
    // The production mobile CSS hides .content-body > :empty. A structurally empty
    // sentinel would work with the mock observer while being display:none on Android.
    expect(sentinel).not.toBeNull();
    expect(sentinel.matches(':empty')).toBe(false);
    expect(sentinel).toHaveStyle({ minHeight: '1px' });
    expect(latestIntersectionObserver()?.observe).toHaveBeenCalledWith(sentinel);
    act(() => latestIntersectionObserver()?.emit(true));
    expect(await screen.findByRole('button', { name: 'Native track 100' })).toBeInTheDocument();
    expect(mocks.scopePage).toHaveBeenNthCalledWith(2, localId, 50, 'page-2', expect.anything());
    act(() => latestIntersectionObserver()?.emit(true));
    expect(await screen.findByRole('button', { name: 'Native track 121' })).toBeInTheDocument();
    expect(screen.getAllByRole('button', { name: /^Native track / })).toHaveLength(121);
    expect(mocks.scopePage).toHaveBeenNthCalledWith(3, localId, 50, 'page-3', expect.anything());
    expect(container.querySelector('[data-tracks-pagination-sentinel]')).toBeNull();
    expect(mocks.networkBrowse).not.toHaveBeenCalled();
    expect(mocks.networkSearch).not.toHaveBeenCalled();
  });

  it('does not fall back to HTTP or downloads when the native catalogue is not ready', async () => {
    seedLocal();
    mocks.scopePage.mockResolvedValue(null);
    renderWithProviders(<TracksTouchPage />);
    expect(await screen.findByText('0 tracks')).toBeInTheDocument();
    expect(mocks.fallbackIndex).toHaveBeenCalled();
    expect(mocks.networkBrowse).not.toHaveBeenCalled();
    expect(mocks.networkSearch).not.toHaveBeenCalled();
    expect(mocks.offlinePage).not.toHaveBeenCalled();
    expect(mocks.random).not.toHaveBeenCalled();
  });

  it('includes selected indexed remote rows alongside the native source without live discovery', async () => {
    seedLocal();
    useAuthStore.setState(state => ({
      servers: [...state.servers, { id:'remote', name:'Remote', url:'https://music.example.org', username:'u', password:'p' }],
      libraryBrowseServerIds:[localId,'remote'],
      musicFoldersByServer: { ...state.musicFoldersByServer, remote:[{id:'remote-root',name:'Remote music'}] },
    }));
    mocks.scopePage.mockResolvedValue({ songs:[localSong,remoteSong], hasMore:false });
    renderWithProviders(<TracksTouchPage />);
    expect(await screen.findByRole('button', { name:'Alpha native track' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name:'Remote track' })).toBeInTheDocument();
    expect(mocks.scopePage).toHaveBeenCalledWith(localId, 50, null, expect.objectContaining({ serverIds:[localId,'remote'], multiServer:true }));
    expect(mocks.random).not.toHaveBeenCalled();
    expect(mocks.rated).not.toHaveBeenCalled();
    expect(mocks.networkBrowse).not.toHaveBeenCalled();
  });

  it('retains remote discovery when only remote sources are selected', async () => {
    seedRemote();
    renderWithProviders(<TracksTouchPage />);
    await waitFor(() => expect(mocks.random).toHaveBeenCalled());
    expect(mocks.rated).toHaveBeenCalled();
    expect(mocks.scopePage).not.toHaveBeenCalled();
    expect(mocks.offlinePage).not.toHaveBeenCalled();
  });

  it('retains downloaded-track browse for a remote source in offline mode', async () => {
    seedRemote();
    mocks.offlineActive = true;
    renderWithProviders(<TracksTouchPage />);
    expect(await screen.findByRole('button', { name:'Remote track' })).toBeInTheDocument();
    expect(mocks.scopePage).not.toHaveBeenCalled();
    expect(mocks.random).not.toHaveBeenCalled();
  });
});
