import { describe, expect, it } from 'vitest';
import { classifyLocalCover } from '@/lib/media/nativeArtworkIdentity';

const local = 'local-537dcc45-e1f9-4f3f-b00a-1fe8a7386a2f';
const cover = { cacheKind: 'album' as const, cacheEntityId: 'local-album-123', fetchCoverArtId: 'local-track-abc' };

describe('native local artwork ownership', () => {
  it('routes track and album artwork to the selected local owner', () => {
    expect(classifyLocalCover(cover, { id: local, kind: 'local' })).toEqual({
      kind: 'native', serverKey: local, entityId: 'local-track-abc',
    });
    expect(classifyLocalCover({ ...cover, fetchCoverArtId: 'local-album-123' }, { id: local, kind: 'local' }))
      .toEqual({ kind: 'native', serverKey: local, entityId: 'local-album-123' });
  });

  it('never treats an unmatched native identity or a local artist placeholder as a remote cover', () => {
    expect(classifyLocalCover(cover, { id: 'remote' })).toEqual({ kind: 'unavailable' });
    expect(classifyLocalCover({ ...cover, cacheKind: 'artist', fetchCoverArtId: 'local-artist-1' }, { id: local, kind: 'local' }))
      .toEqual({ kind: 'unavailable' });
  });

  it('preserves ordinary remote album requests', () => {
    expect(classifyLocalCover({ ...cover, cacheEntityId: 'al-1', fetchCoverArtId: 'mf-2' }, { id: 'remote' }))
      .toEqual({ kind: 'remote' });
  });
});
