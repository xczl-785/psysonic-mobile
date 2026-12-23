import { useAuthStore } from '@/store/authStore';
import type { ServerProfile } from '@/store/authStoreTypes';
import { serverIndexKeyForProfile } from '@/lib/server/serverIndexKey';

/**
 * Pure variant for callers that already hold the server list — a React render
 * that must recompute when the list changes cannot depend on a `getState()` read.
 */
export function findServerInListByIdOrIndexKey(
  servers: readonly ServerProfile[],
  serverIdOrKey: string,
): ServerProfile | undefined {
  const direct = servers.find(s => s.id === serverIdOrKey);
  if (direct) return direct;
  return servers.find(s => serverIndexKeyForProfile(s) === serverIdOrKey);
}

export function findServerByIdOrIndexKey(serverIdOrKey?: string): ServerProfile | undefined {
  const auth = useAuthStore.getState();
  return serverIdOrKey === undefined
    ? auth.getActiveServer()
    : findServerInListByIdOrIndexKey(auth.servers, serverIdOrKey);
}

export function resolveServerIdForIndexKey(serverIdOrKey: string): string {
  const { servers, activeServerId } = useAuthStore.getState();
  const direct = servers.find(s => s.id === serverIdOrKey);
  if (direct) return direct.id;
  const active = servers.find(
    s => s.id === activeServerId && serverIndexKeyForProfile(s) === serverIdOrKey,
  );
  if (active) return active.id;
  const fallback = servers.find(s => serverIndexKeyForProfile(s) === serverIdOrKey);
  return fallback?.id ?? serverIdOrKey;
}
