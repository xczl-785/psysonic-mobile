import { invoke } from '@tauri-apps/api/core';
import type { SubsonicDirectoryEntry } from '@/lib/api/subsonicTypes';
import type { Track } from '@/lib/media/trackTypes';
import { folderBrowserEntryKey, type Column } from './folderBrowserHelpers';

type LocalLocation = { rootId: string; relativeDir: string };
type LocalEntry = SubsonicDirectoryEntry & { localDirectory: LocalLocation };

export function localDirectoryEntry(
  serverId: string,
  id: string,
  title: string,
  localDirectory: LocalLocation,
): LocalEntry {
  return { id, serverId, title, isDir: true, localDirectory };
}

export function localDirectoryLocation(entry: SubsonicDirectoryEntry): LocalLocation | null {
  return (entry as Partial<LocalEntry>).localDirectory ?? null;
}

export async function listLocalDirectory(serverKey: string, location: LocalLocation): Promise<SubsonicDirectoryEntry[]> {
  const { directories, tracks } = await invoke<{
    directories: { path: string; name: string }[];
    tracks: SubsonicDirectoryEntry[];
  }>('local_library_directory', { serverKey, ...location });
  return [
    ...directories.map(({ path, name }) => localDirectoryEntry(
      serverKey, `dir:${location.rootId}:${path}`, name, { rootId: location.rootId, relativeDir: path },
    )),
    ...tracks.map(track => ({ ...track, isDir: false, serverId: serverKey })),
  ];
}

export async function revealLocalTrack(track: Track, roots: SubsonicDirectoryEntry[]): Promise<Column[] | null> {
  const serverKey = track.serverId;
  if (!serverKey || !roots.some(root => root.serverId === serverKey && localDirectoryLocation(root))) return null;
  const location = await invoke<LocalLocation | null>('local_library_track_directory', { serverKey, trackId: track.id });
  if (!location) return null;
  const root = roots.find(entry => entry.serverId === serverKey && localDirectoryLocation(entry)?.rootId === location.rootId);
  if (!root) return null;
  const cols: Column[] = [
    { id: 'root', name: '', items: roots, selectedKey: folderBrowserEntryKey(root), loading: false, error: false, kind: 'roots' },
  ];
  let parent = root;
  let relativeDir = '';
  for (const component of [...(location.relativeDir ? location.relativeDir.split('/') : []), null]) {
    const children = await listLocalDirectory(serverKey, { rootId: location.rootId, relativeDir });
    const target: string = relativeDir && component ? `${relativeDir}/${component}` : (component ?? '');
    const match = children.find(entry => component === null
      ? !entry.isDir && entry.id === track.id
      : localDirectoryLocation(entry)?.relativeDir === target);
    if (!match) return null;
    cols.push({
      id: parent.id, name: parent.title, items: children, selectedKey: folderBrowserEntryKey(match),
      loading: false, error: false, kind: 'local-folder', serverId: serverKey,
    });
    parent = match;
    relativeDir = target;
  }
  return cols;
}
