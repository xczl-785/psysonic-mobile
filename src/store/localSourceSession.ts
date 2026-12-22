import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { IS_MOBILE_SHELL } from '@/lib/util/platform';
import { chooseMobileMusicRoot } from '@/lib/util/mobileLocalFolderPicker';
import { create } from 'zustand';
import { useAuthStore } from './authStore';
import { bumpLibrarySyncRevision } from './offlineLocalLibrarySyncRevision';

interface LocalFolder {
  id: string;
  name: string;
  path: string;
}

interface LocalRefreshResult {
  folders: LocalFolder[];
  trackCount: number;
  skippedCount: number;
}

type LocalScanState =
  | { phase: 'scanning' }
  | { phase: 'ready'; trackCount: number; skippedCount: number }
  | { phase: 'failed' };

export const useLocalSourceScans = create<Record<string, LocalScanState | undefined>>(() => ({}));

export async function chooseLocalMusicDirectories(): Promise<string[]> {
  if (IS_MOBILE_SHELL) return chooseMobileMusicRoot();
  const result = await open({ directory: true, multiple: true });
  return (Array.isArray(result) ? result : result ? [result] : []).filter(Boolean);
}

export async function refreshLocalSource(serverKey: string, roots?: readonly string[]): Promise<boolean> {
  const auth = useAuthStore.getState();
  const source = auth.servers.find(server => server.id === serverKey && server.kind === 'local');
  if (!source || useLocalSourceScans.getState()[serverKey]?.phase === 'scanning') return false;
  const requested = [...new Set(roots ?? source.localRoots ?? [])];
  useLocalSourceScans.setState({ [serverKey]: { phase: 'scanning' } });
  try {
    const result = await invoke<LocalRefreshResult>('local_library_refresh', { serverKey, roots: requested });
    const current = useAuthStore.getState();
    if (!current.servers.some(server => server.id === serverKey && server.kind === 'local')) return false;
    current.updateServer(serverKey, { localRoots: result.folders.map(folder => folder.path), localRootNames: Object.fromEntries(result.folders.map(folder=>[folder.path,folder.name])) });
    current.setMusicFoldersForServer(serverKey, result.folders.map(({ id, name }) => ({ id, name })));
    bumpLibrarySyncRevision(serverKey);
    useLocalSourceScans.setState({
      [serverKey]: { phase: 'ready', trackCount: result.trackCount, skippedCount: result.skippedCount },
    });
    return true;
  } catch {
    useLocalSourceScans.setState({ [serverKey]: { phase: 'failed' } });
    return false;
  }
}

/** Enter the real shell immediately. Refresh is independent of login and keeps its status across routes. */
export function enterLocalMusicLibrary(name: string, roots: string[]): string {
  const auth = useAuthStore.getState();
  const serverKey = auth.addServer({ kind: 'local', name, localRoots: roots, url: '', username: '', password: '' });
  auth.setActiveServer(serverKey);
  auth.setLibraryBrowseServerExclusive(serverKey);
  auth.setLoggedIn(true);
  void refreshLocalSource(serverKey);
  return serverKey;
}
