import type { ServerProfile } from '@/store/authStoreTypes';

/** Normalized Subsonic root URL for a server profile (same shape as `getBaseUrl`). */
export function serverProfileBaseUrl(server: Pick<ServerProfile, 'url' | 'kind'>): string {
  if (server.kind === 'local' || !server.url) return '';
  const base = server.url.startsWith('http') ? server.url : `http://${server.url}`;
  return base.replace(/\/$/, '');
}

/** Stable index key derived from a server URL (host + optional path, no scheme). */
export function serverIndexKeyFromUrl(urlRaw: string): string {
  const base = serverProfileBaseUrl({ url: urlRaw });
  return base.replace(/^https?:\/\//, '');
}

const LOCAL_SOURCE_KEY = /^local-[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}$/i;

export function isLocalSourceKey(value: string): boolean {
  return LOCAL_SOURCE_KEY.test(value);
}

/** Reserve the exact storage namespace when admitting new remote profiles. */
export function usesReservedLocalSourceAddress(address: string): boolean {
  return isLocalSourceKey(serverIndexKeyFromUrl(address.trim()));
}

export function serverIndexKeyForProfile(server: Pick<ServerProfile, 'url' | 'kind'> & Partial<Pick<ServerProfile, 'id'>>): string {
  return server.kind === 'local' ? server.id ?? '' : serverIndexKeyFromUrl(server.url);
}
