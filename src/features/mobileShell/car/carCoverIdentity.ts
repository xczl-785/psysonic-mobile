import { canonicalQueueServerKey } from '@/lib/server/serverIndexKey';

/** A cover ID alone is not globally unique across configured libraries. */
export function carAlbumCoverKey(serverId: string, albumId: string): string {
  return JSON.stringify([canonicalQueueServerKey(serverId),albumId]);
}
