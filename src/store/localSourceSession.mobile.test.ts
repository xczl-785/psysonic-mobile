import { beforeEach, expect, it, vi } from 'vitest';
import { useAuthStore } from '@/store/authStore';
import { addLocalMusicDirectories, refreshLocalSource, useLocalSourceScans, startLocalSourceForegroundRefresh } from './localSourceSession';
const invoke = vi.hoisted(()=>vi.fn());
vi.mock('@tauri-apps/api/core',async original=>({...(await original<typeof import('@tauri-apps/api/core')>()),invoke}));
const choose = vi.hoisted(() => vi.fn());
vi.mock('@/lib/util/mobileLocalFolderPicker', () => ({ chooseMobileMusicRoot: choose }));
const bump = vi.hoisted(()=>vi.fn());
vi.mock('./offlineLocalLibrarySyncRevision',()=>({bumpLibrarySyncRevision:bump}));
beforeEach(()=>{
  invoke.mockReset();choose.mockReset();bump.mockClear();
  useLocalSourceScans.setState({},true);
  useAuthStore.setState({servers:[],activeServerId:null});
});
it('scans native roots at startup and on foreground only; unchanged refresh does not churn index', async()=>{
  const key=useAuthStore.getState().addServer({kind:'local',name:'Music',url:'',username:'',password:'',localRoots:['grant']});
  useAuthStore.getState().addServer({name:'Remote',url:'https://example.test',username:'user',password:'pw'});
  invoke.mockResolvedValue({folders:[{id:'root',name:'Music',path:'grant'}],trackCount:3,skippedCount:0,changed:false});
  vi.spyOn(document,'visibilityState','get').mockReturnValue('visible');
  const stop=startLocalSourceForegroundRefresh();
  await vi.waitFor(()=>expect(useLocalSourceScans.getState()[key]?.phase).toBe('ready'));
  expect(invoke).toHaveBeenCalledWith('local_library_refresh',{serverKey:key,roots:['grant'],automatic:true});
  expect(bump).not.toHaveBeenCalled();
  vi.spyOn(document,'visibilityState','get').mockReturnValue('hidden');
  document.dispatchEvent(new Event('visibilitychange'));
  expect(invoke).toHaveBeenCalledTimes(1);
  vi.spyOn(document,'visibilityState','get').mockReturnValue('visible');
  document.dispatchEvent(new Event('visibilitychange'));
  await vi.waitFor(()=>expect(invoke).toHaveBeenCalledTimes(2));
  stop();
  vi.restoreAllMocks();
});

it('retains an authorized folder despite a scan failure and retries it on the next refresh', async () => {
  const key = useAuthStore.getState().addServer({kind:'local',name:'Music',url:'',username:'',password:'',localRoots:['old']});
  choose.mockResolvedValue(['new','new']);
  let reject!: (error: Error) => void;
  invoke.mockImplementationOnce(() => new Promise((_, fail) => { reject = fail; }));
  const added = addLocalMusicDirectories(key);
  await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith('local_library_refresh', { serverKey:key, roots:['old','new'] }));
  expect(useAuthStore.getState().servers[0]?.localRoots).toEqual(['old','new']);
  reject(new Error('Provider unavailable'));
  expect(await added).toBe(false);
  expect(useLocalSourceScans.getState()[key]?.phase).toBe('failed');
  expect(useAuthStore.getState().servers[0]?.localRoots).toEqual(['old','new']);

  invoke.mockResolvedValueOnce({folders:[{id:'old',name:'Old',path:'old'},{id:'new',name:'New',path:'new'}],trackCount:2,skippedCount:0});
  expect(await refreshLocalSource(key)).toBe(true);
  expect(useAuthStore.getState().servers[0]?.localRootNames).toEqual({old:'Old',new:'New'});
  expect(useLocalSourceScans.getState()[key]).toMatchObject({phase:'ready',trackCount:2});
});

it('suppresses picker return foreground scans and publishes only the updated roots', async () => {
  const key = useAuthStore.getState().addServer({kind:'local',name:'Music',url:'',username:'',password:'',localRoots:['old']});
  invoke.mockResolvedValueOnce({folders:[{id:'old',name:'Old',path:'old'}],trackCount:1,skippedCount:0,changed:false});
  vi.spyOn(document,'visibilityState','get').mockReturnValue('visible');
  const stop = startLocalSourceForegroundRefresh();
  try {
    await vi.waitFor(() => expect(useLocalSourceScans.getState()[key]?.phase).toBe('ready'));
    let complete!: (roots: string[]) => void;
    choose.mockImplementationOnce(() => new Promise(resolve => { complete = resolve; }));
    const added = addLocalMusicDirectories(key);
    document.dispatchEvent(new Event('visibilitychange'));
    expect(invoke).toHaveBeenCalledTimes(1);
    invoke.mockResolvedValueOnce({folders:[{id:'old',name:'Old',path:'old'},{id:'new',name:'New',path:'new'}],trackCount:3,skippedCount:0});
    complete(['new']);
    expect(await added).toBe(true);
    expect(invoke).toHaveBeenCalledTimes(2);
    expect(invoke).toHaveBeenLastCalledWith('local_library_refresh',{serverKey:key,roots:['old','new']});
    expect(useAuthStore.getState().servers[0]?.localRoots).toEqual(['old','new']);
    expect(useLocalSourceScans.getState()[key]).toMatchObject({phase:'ready',trackCount:3});
  } finally {
    stop();
    vi.restoreAllMocks();
  }
});

it('catches up a deferred foreground scan if the picker is cancelled', async () => {
  const key = useAuthStore.getState().addServer({kind:'local',name:'Music',url:'',username:'',password:'',localRoots:['old']});
  invoke.mockResolvedValue({folders:[{id:'old',name:'Old',path:'old'}],trackCount:1,skippedCount:0,changed:false});
  vi.spyOn(document,'visibilityState','get').mockReturnValue('visible');
  const stop = startLocalSourceForegroundRefresh();
  try {
    await vi.waitFor(() => expect(useLocalSourceScans.getState()[key]?.phase).toBe('ready'));
    let complete!: (roots: string[]) => void;
    choose.mockImplementationOnce(() => new Promise(resolve => { complete = resolve; }));
    const added = addLocalMusicDirectories(key);
    document.dispatchEvent(new Event('visibilitychange'));
    expect(invoke).toHaveBeenCalledTimes(1);
    complete([]);
    expect(await added).toBe(false);
    await vi.waitFor(() => expect(useLocalSourceScans.getState()[key]?.phase).toBe('ready'));
    expect(invoke).toHaveBeenCalledTimes(2);
    expect(invoke).toHaveBeenLastCalledWith('local_library_refresh',{serverKey:key,roots:['old'],automatic:true});
    expect(useAuthStore.getState().servers[0]?.localRoots).toEqual(['old']);
  } finally {
    stop();
    vi.restoreAllMocks();
  }
});

it('retains a new selection while superseding an automatic scan already in flight', async () => {
  const key = useAuthStore.getState().addServer({kind:'local',name:'Music',url:'',username:'',password:'',localRoots:['old']});
  let complete!: (result: unknown) => void;
  invoke.mockImplementationOnce(() => new Promise(resolve => { complete = resolve; }));
  vi.spyOn(document,'visibilityState','get').mockReturnValue('visible');
  const stop = startLocalSourceForegroundRefresh();
  try {
    expect(useLocalSourceScans.getState()[key]?.phase).toBe('scanning');
    choose.mockResolvedValue(['new']);
    invoke.mockResolvedValueOnce({folders:[{id:'old',name:'Old',path:'old'},{id:'new',name:'New',path:'new'}],trackCount:3,skippedCount:0});
    expect(await addLocalMusicDirectories(key)).toBe(true);
    complete({folders:[{id:'old',name:'Old',path:'old'}],trackCount:1,skippedCount:0,changed:true});
    await Promise.resolve();
    await Promise.resolve();
    expect(invoke.mock.calls.map(([command]) => command)).toEqual(['local_library_refresh','local_library_refresh']);
    expect(useAuthStore.getState().servers[0]?.localRoots).toEqual(['old','new']);
    expect(useLocalSourceScans.getState()[key]).toMatchObject({phase:'ready',trackCount:3});
  } finally {
    stop();
    vi.restoreAllMocks();
  }
});
