import { beforeEach, describe, expect, it, vi } from 'vitest';
import { onInvoke } from '@/test/mocks/tauri';
import { useLibraryIndexStore } from '@/store/libraryIndexStore';
import { notifyFavoritesChanged } from '@/lib/library/favoritesRevision';
import { setRating, star, unstar } from './subsonicStarRating';
import { api, apiForServer } from '@/lib/api/subsonicClient';
import { useAuthStore } from '@/store/authStore';

vi.mock('@/lib/api/subsonicClient', () => ({
  api: vi.fn(async () => ({})),
  apiForServer: vi.fn(async () => ({})),
  libraryFilterParams: () => ({}),
  libraryFilterParamsForServer: () => ({}),
}));
vi.mock('@/lib/library/favoritesRevision', () => ({ notifyFavoritesChanged: vi.fn() }));
vi.mock('@/features/offline', () => ({ onFavoritesOfflineStarChange: vi.fn() }));

const settle = () => new Promise(resolve => setTimeout(resolve, 0));

describe('star / unstar → favorites refresh', () => {
  beforeEach(() => {
    vi.mocked(notifyFavoritesChanged).mockClear();
    useLibraryIndexStore.setState({ masterEnabled: true });
  });

  it.each([
    ['star', star],
    ['unstar', unstar],
  ] as const)('%s tells favorites only once the local index has the change', async (_name, toggle) => {
    let landPatch!: () => void;
    onInvoke('library_patch_track', () => new Promise<void>(resolve => {
      landPatch = resolve;
    }));

    await toggle('t1', 'song', { serverId: 's1' });
    await settle();
    expect(notifyFavoritesChanged).not.toHaveBeenCalled();

    landPatch();
    await settle();
    expect(notifyFavoritesChanged).toHaveBeenCalledTimes(1);
  });

  it('tells favorites straight away when the index is off', async () => {
    useLibraryIndexStore.setState({ masterEnabled: false });

    await star('t1', 'song', { serverId: 's1' });
    await settle();
    expect(notifyFavoritesChanged).toHaveBeenCalledTimes(1);
  });
});

it('routes local owner preferences to native persistence even while a remote server is active', async () => {
  const local = 'local-aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa';
  useAuthStore.setState({
    servers: [{ id: local, kind: 'local', name: 'Local', url: '', username: '', password: '' }],
    activeServerId: 'remote',
  });
  vi.mocked(api).mockClear();
  vi.mocked(apiForServer).mockClear();
  const readStar = vi.fn();
  const readRating = vi.fn();
  onInvoke('local_library_set_entity_starred', readStar);
  onInvoke('local_library_set_entity_rating', readRating);
  await star('a1', 'artist', { serverId: local });
  await unstar('a2', 'album', { serverId: local });
  await star('t1', 'song', { serverId: local });
  await setRating('a2', 4, { serverId: local, kind: 'album' });
  expect(readStar).toHaveBeenNthCalledWith(1, { serverId: local, kind: 'artist', id: 'a1', starred: true });
  expect(readStar).toHaveBeenNthCalledWith(2, { serverId: local, kind: 'album', id: 'a2', starred: false });
  expect(readStar).toHaveBeenNthCalledWith(3, { serverId: local, kind: 'track', id: 't1', starred: true });
  expect(readRating).toHaveBeenCalledWith({ serverId: local, kind: 'album', id: 'a2', rating: 4 });
  expect(api).not.toHaveBeenCalled();
  expect(apiForServer).not.toHaveBeenCalled();
});
