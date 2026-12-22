import { beforeEach, describe, expect, it, vi } from 'vitest';

const mocks = vi.hoisted(() => {
  const local = { id: 'local-537dcc45-e1f9-4f3f-b00a-1fe8a7386a2f', kind: 'local' };
  return {
    local,
    playback: vi.fn(() => local.id),
    invoke: vi.fn(),
    remote: vi.fn(),
    find: vi.fn((id: string) => id === local.id ? local : undefined),
  };
});
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));
vi.mock('@/generated/bindings', () => ({ commands: { coverCacheEnsure: mocks.remote } }));
vi.mock('@/store/authStore', () => ({
  useAuthStore: { getState: () => ({ getActiveServer: () => ({ id: 'remote' }), servers: [mocks.local] }) },
}));
vi.mock('@/features/playback/utils/playback/playbackServer', () => ({ getPlaybackServerId: mocks.playback }));
vi.mock('@/lib/server/serverLookup', () => ({ findServerByIdOrIndexKey: mocks.find }));
vi.mock('@/cover/storageKeys', () => ({}));
vi.mock('@/lib/api/subsonicClient', () => ({}));
vi.mock('@/lib/api/subsonicStreamUrl', () => ({
  buildCoverArtUrl: mocks.remote, buildCoverArtUrlForServer: mocks.remote,
}));

import { coverCacheEnsure } from './coverCache';
import { buildCoverArtFetchUrl } from '@/cover/fetchUrl';
import type { CoverArtRef } from '@/cover/types';

const ref: CoverArtRef = {
  cacheKind: 'album', cacheEntityId: 'local-album-1', fetchCoverArtId: 'local-album-1',
  serverScope: { kind: 'playback' },
};

describe('native artwork resolution', () => {
  beforeEach(() => { vi.clearAllMocks(); });
  it('uses indexed playback owner even when a remote is active; no HTTP fallback', async () => {
    const nativeResult = { hit: true, path: '/app-data/cover-cache/128.webp', tier: 128, pathVersion: 1 };
    mocks.invoke.mockResolvedValue(nativeResult);
    expect(await coverCacheEnsure(ref, 128)).toEqual(nativeResult);
    expect(mocks.invoke).toHaveBeenCalledWith('local_library_cover', {
      serverKey: mocks.local.id, entityId: 'local-album-1', cacheEntityId: 'local-album-1', tier: 128,
    });
    expect(buildCoverArtFetchUrl(ref, 128)).toBe('');
    expect(mocks.remote).not.toHaveBeenCalled();
  });

  it('does not send a stale local cover to another server', async () => {
    const stale = { ...ref, serverScope: { kind: 'active' as const } };
    expect(await coverCacheEnsure(stale, 128)).toEqual({ hit: false, path: '', pathVersion: 0, tier: 128 });
    expect(buildCoverArtFetchUrl(stale, 128)).toBe('');
    expect(mocks.invoke).not.toHaveBeenCalled();
    expect(mocks.remote).not.toHaveBeenCalled();
  });
});
