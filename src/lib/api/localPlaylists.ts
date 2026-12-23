import { open } from '@tauri-apps/plugin-dialog';
import { readTextFile, stat, writeTextFile, remove } from '@tauri-apps/plugin-fs';
import { localCopyOfPicked, pickExportPath, offerExportFile } from '@/lib/util/exportFile';
import { invoke } from '@tauri-apps/api/core';
import type { SubsonicPlaylist, SubsonicSong } from './subsonicTypes';
import { isLocalSourceKey } from '@/lib/server/serverBaseUrl';
import { findServerByIdOrIndexKey } from '@/lib/server/serverLookup';

export type LocalPlaylistMutation =
  | { type: 'create'; name: string; songIds: string[] }
  | { type: 'append' | 'replace'; id: string; songIds: string[] }
  | { type: 'remove'; id: string; indices: number[] }
  | { type: 'rename'; id: string; name: string; comment: string }
  | { type: 'delete'; id: string };

export function localPlaylistServer(serverId?: string | null): string | undefined {
  const profile = findServerByIdOrIndexKey(serverId || undefined);
  return profile?.kind === 'local' ? profile.id : (serverId && isLocalSourceKey(serverId) ? serverId : undefined);
}

export async function listLocalPlaylists(serverKey: string): Promise<SubsonicPlaylist[]> {
  const rows = await invoke<SubsonicPlaylist[]>('local_playlists_list', { serverKey });
  return rows.map(row => ({ ...row, serverId: serverKey, public: false, smart: false }));
}

export async function getLocalPlaylist(serverKey: string, id: string): Promise<{ playlist: SubsonicPlaylist; songs: SubsonicSong[] }> {
  const result = await invoke<{ playlist: SubsonicPlaylist; songs: SubsonicSong[] }>('local_playlist_get', { serverKey, id });
  return {
    playlist: { ...result.playlist, serverId: serverKey, public: false, smart: false },
    songs: result.songs.map(song => ({ ...song, artist: song.artist ?? '', serverId: serverKey })),
  };
}

export async function mutateLocalPlaylist(serverKey: string, mutation: LocalPlaylistMutation): Promise<SubsonicPlaylist | null> {
  const row = await invoke<SubsonicPlaylist | null>('local_playlist_mutate', { serverKey, mutation });
  return row && { ...row, serverId: serverKey, public: false, smart: false };
}

export async function importLocalPlaylist(serverKey: string): Promise<{ playlist: SubsonicPlaylist; skipped: number } | null> {
  const picked = await open({ multiple: false, filters: [{ name: 'M3U', extensions: ['m3u', 'm3u8'] }] });
  if (typeof picked !== 'string') return null;
  const path = await localCopyOfPicked(picked);
  try {
    if ((await stat(path)).size > 16 * 1024 * 1024) throw new Error('Playlist file is too large');
    const contents = await readTextFile(path);
    const basename = path.split(/[\\/]/).pop() ?? 'Playlist.m3u8';
    // Android's copy helper prefixes the document name solely for cache ownership.
    const name = path === picked ? basename : basename.replace(/^picked-\d+-/, '');
    const result = await invoke<{ playlist: SubsonicPlaylist; skipped: number }>('local_playlist_import', { serverKey, name, contents });
    return { skipped: result.skipped, playlist: { ...result.playlist, serverId: serverKey } };
  } finally {
    if (path !== picked) await remove(path).catch(() => {});
  }
}

export async function exportLocalPlaylist(serverKey: string, id: string): Promise<boolean> {
  const contents = await invoke<string>('local_playlist_export', { serverKey, id });
  const path = await pickExportPath({defaultPath: `Playlist-${Date.now()}.m3u8`, filters: [{name:'M3U',extensions:['m3u8']}]});
  if (!path) return false;
  await writeTextFile(path, contents, {createNew: true});
  return offerExportFile(path);
}
