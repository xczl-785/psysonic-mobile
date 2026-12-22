type CoverIdentity = { cacheKind: 'album' | 'artist'; cacheEntityId: string; fetchCoverArtId: string };
export type SourceOwner = { id: string; kind?: string };
export type CoverRoute =
  | { kind: 'native'; serverKey: string; entityId: string }
  | { kind: 'remote' }
  | { kind: 'unavailable' };

const nativeEntity = /^(local-track-|local-album-)[A-Za-z0-9_-]+$/;

export function isNativeCoverEntity(id: string): boolean {
  return nativeEntity.test(id);
}

export function classifyLocalCover(ref: CoverIdentity, owner: SourceOwner | null | undefined): CoverRoute {
  if (owner?.kind === 'local') {
    if (ref.cacheKind === 'album' && isNativeCoverEntity(ref.cacheEntityId)
        && isNativeCoverEntity(ref.fetchCoverArtId)) {
      return { kind: 'native', serverKey: owner.id, entityId: ref.fetchCoverArtId };
    }
    return { kind: 'unavailable' };
  }
  // A stale native row (e.g. after deletion/switch) must not ask the current
  // remote server for an unrelated cover. Don't reserve generic remote ids.
  if (isNativeCoverEntity(ref.cacheEntityId) || isNativeCoverEntity(ref.fetchCoverArtId)
      || /^local-artist-[A-Za-z0-9_-]+$/.test(ref.cacheEntityId)) {
    return { kind: 'unavailable' };
  }
  return { kind: 'remote' };
}


type ScopeRef = CoverIdentity & { serverScope: { kind: 'active' | 'playback' } | { kind: 'server'; serverId: string } };

/** Explicit owner cannot silently inherit active credentials. */
export function coverRouteForScope(
  ref: ScopeRef,
  active: SourceOwner | null | undefined,
  findOwner: (id: string) => SourceOwner | undefined,
  playbackId: () => string,
): CoverRoute {
  const scope = ref.serverScope;
  if (scope.kind === 'server') return classifyLocalCover(ref, findOwner(scope.serverId));
  if (scope.kind === 'playback') {
    const id = playbackId();
    if (id) return classifyLocalCover(ref, findOwner(id));
  }
  return classifyLocalCover(ref, active);
}
