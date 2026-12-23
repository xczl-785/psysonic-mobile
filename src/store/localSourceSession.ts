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
  changed?: boolean;
}

const generations = new Map<string, number>();
const automaticScans = new Set<string>();
// Native document pickers can foreground the app before delivering their result.
// Keep the target source out of foreground scans until that result is handled.
const pickingRoots = new Set<string>();
const deferredForegroundScans = new Set<string>();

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

export async function refreshLocalSource(
  serverKey: string,
  roots?: readonly string[],
  automatic = false,
  retainAuthorizedRoots = false,
): Promise<boolean> {
  const auth = useAuthStore.getState();
  const source = auth.servers.find(server => server.id === serverKey && server.kind === 'local');
  if (!source || (useLocalSourceScans.getState()[serverKey]?.phase === 'scanning' && (automatic || !automaticScans.has(serverKey)))) return false;
  const generation = (generations.get(serverKey) ?? 0) + 1;
  generations.set(serverKey,generation);
  if(automatic) automaticScans.add(serverKey); else automaticScans.delete(serverKey);
  const requested = [...new Set(roots ?? source.localRoots ?? [])];
  useLocalSourceScans.setState({ [serverKey]: { phase: 'scanning' } });
  // A successful native picker already granted the root. Preserve the grant even
  // if enumeration fails. Removal remains transactional with the catalog scan.
  // Set manual ownership first so an auth subscription cannot cancel this scan.
  if (retainAuthorizedRoots) auth.updateServer(serverKey, { localRoots: requested });
  try {
    const result = await invoke<LocalRefreshResult>('local_library_refresh', { serverKey, roots: requested, ...(automatic ? { automatic: true } : {}) });
    const current = useAuthStore.getState();
    if (generations.get(serverKey) !== generation || !current.servers.some(server => server.id === serverKey && server.kind === 'local')) return false;
    if (automatic && JSON.stringify(current.servers.find(server=>server.id===serverKey)?.localRoots ?? []) !== JSON.stringify(requested)) {
      useLocalSourceScans.setState({[serverKey]: undefined});
      return false;
    }
    const rootNames=Object.fromEntries(result.folders.map(folder=>[folder.path,folder.name]));
    if (!automatic) current.updateServer(serverKey, {localRoots:result.folders.map(folder=>folder.path),localRootNames:rootNames});
    else if(JSON.stringify(current.servers.find(server=>server.id===serverKey)?.localRootNames ?? {})!==JSON.stringify(rootNames)) current.updateServer(serverKey,{localRootNames:rootNames});
    if (!automatic || result.changed !== false) {
      current.setMusicFoldersForServer(serverKey, result.folders.map(({ id, name }) => ({ id, name })));
      bumpLibrarySyncRevision(serverKey);
    }
    useLocalSourceScans.setState({
      [serverKey]: { phase: 'ready', trackCount: result.trackCount, skippedCount: result.skippedCount },
    });
    return true;
  } catch {
    if (generations.get(serverKey) !== generation) return false;
    useLocalSourceScans.setState({ [serverKey]: { phase: 'failed' } });
    return false;
  } finally { if (generations.get(serverKey) === generation) automaticScans.delete(serverKey); }
}

/** Keep the picker and its subsequent root update in one source-session operation. */
export async function addLocalMusicDirectories(serverKey: string): Promise<boolean> {
  if (pickingRoots.has(serverKey)) return false;
  pickingRoots.add(serverKey);
  let handledSelection = false;
  try {
    const selected = await chooseLocalMusicDirectories();
    if (!selected.length) return false;
    const source = useAuthStore.getState().servers.find(server => server.id === serverKey && server.kind === 'local');
    if (!source) return false;
    handledSelection = true;
    return await refreshLocalSource(serverKey, [...source.localRoots ?? [], ...selected], false, true);
  } finally {
    pickingRoots.delete(serverKey);
    const deferred = deferredForegroundScans.delete(serverKey);
    // A completed selection already caused an explicit refresh. If the picker was
    // cancelled (or failed), do not lose an otherwise due foreground refresh.
    if (!handledSelection && deferred) void refreshLocalSource(serverKey, undefined, true);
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


/** Native roots are probed on startup and on foreground entry; no persistent OS watcher. */
export function startLocalSourceForegroundRefresh(): () => void {
  if (!IS_MOBILE_SHELL) return () => {};
  const scan = () => {
    if (document.visibilityState === 'hidden') return;
    for (const server of useAuthStore.getState().servers) {
      if (server.kind !== 'local') continue;
      if (pickingRoots.has(server.id)) {
        deferredForegroundScans.add(server.id);
        continue;
      }
      void refreshLocalSource(server.id, undefined, true);
    }
  };
  scan();
  document.addEventListener('visibilitychange', scan);
  const unsubscribe=useAuthStore.subscribe((state,previous)=>{
    for (const server of previous.servers) {
      const next=state.servers.find(current=>current.id===server.id && current.kind==='local');
      const autoRootsChanged=automaticScans.has(server.id)
        && JSON.stringify(server.localRoots ?? [])!==JSON.stringify(next?.localRoots ?? []);
      if(server.kind==='local' && (!next || autoRootsChanged)) {
        generations.set(server.id,(generations.get(server.id) ?? 0)+1);
        automaticScans.delete(server.id);
        useLocalSourceScans.setState({[server.id]:undefined});
        void invoke('local_library_cancel_refresh',{serverKey:server.id}).catch(()=>{});
      }
    }
  });
  return () => {document.removeEventListener('visibilitychange',scan);unsubscribe();};
}
