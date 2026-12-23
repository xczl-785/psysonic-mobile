import { beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { renderWithProviders } from '@/test/helpers/renderWithProviders';
import { resetAuthStore } from '@/test/helpers/storeReset';
import { useAuthStore } from '@/store/authStore';
import { useLocalSourceScans } from '@/store/localSourceSession';
import { LocalMusicDirectories } from './LocalMusicDirectories';

const invoke = vi.hoisted(() => vi.fn());
const choose = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', async original => ({
  ...(await original<typeof import('@tauri-apps/api/core')>()),
  invoke,
}));
vi.mock('@/lib/util/mobileLocalFolderPicker', () => ({ chooseMobileMusicRoot: choose }));
vi.mock('@/store/offlineLocalLibrarySyncRevision', () => ({ bumpLibrarySyncRevision: vi.fn() }));

function DirectorySettings({ id }: { id: string }) {
  const source = useAuthStore(state => state.servers.find(server => server.id === id));
  return source ? <LocalMusicDirectories source={source} /> : null;
}

beforeEach(() => {
  resetAuthStore();
  useLocalSourceScans.setState({}, true);
  choose.mockReset();
  invoke.mockReset();
});

it('shows a newly authorized directory despite a failed scan and allows retry', async () => {
  const id = useAuthStore.getState().addServer({
    kind: 'local', name: 'Music', url: '', username: '', password: '',
    localRoots: ['old'], localRootNames: { old: 'Old music' },
  });
  choose.mockResolvedValue(['new-grant']);
  invoke.mockRejectedValueOnce(new Error('Provider unavailable'));
  renderWithProviders(<DirectorySettings id={id} />, { route:'/settings' });
  const add = screen.getByRole('button', { name: 'Add music folders' });
  fireEvent.click(add);
  await waitFor(() => expect(screen.getByRole('alert')).toBeInTheDocument());
  expect(screen.getByText('new-grant')).toBeInTheDocument();
  expect(screen.getByText('Old music')).toBeInTheDocument();
  expect(add).toBeEnabled();

  invoke.mockResolvedValueOnce({
    folders: [{id:'old',name:'Old music',path:'old'},{id:'new',name:'New music',path:'new-grant'}],
    trackCount:2, skippedCount:0,
  });
  fireEvent.click(screen.getByRole('button', { name: 'Refresh library' }));
  await waitFor(() => expect(screen.queryByRole('alert')).not.toBeInTheDocument());
  expect(screen.getByText('New music')).toBeInTheDocument();
  expect(invoke).toHaveBeenLastCalledWith('local_library_refresh', { serverKey: id, roots: ['old','new-grant'] });
});

it('shows native picker errors but not a cancelled selection', async () => {
  const id = useAuthStore.getState().addServer({
    kind: 'local', name: 'Music', url: '', username: '', password: '', localRoots: ['old'],
  });
  choose.mockResolvedValueOnce([]).mockRejectedValueOnce(new Error('Permission denied'));
  renderWithProviders(<DirectorySettings id={id} />, { route:'/settings' });
  const add = screen.getByRole('button', { name: 'Add music folders' });
  fireEvent.click(add);
  await waitFor(() => expect(add).toBeEnabled());
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  fireEvent.click(add);
  await waitFor(() => expect(screen.getByRole('alert')).toBeInTheDocument());
  expect(invoke).not.toHaveBeenCalledWith('local_library_refresh', expect.anything());
});
