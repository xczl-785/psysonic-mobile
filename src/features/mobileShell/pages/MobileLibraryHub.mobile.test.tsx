import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, screen } from '@testing-library/react';
import { useLocation } from 'react-router';
import { renderWithProviders } from '@/test/helpers/renderWithProviders';
import { resetAllStores } from '@/test/helpers/storeReset';
import { useAuthStore } from '@/store/authStore';
import { usePlaylistStore } from '@/features/playlist';
import MobileLibraryHub from './MobileLibraryHub';

vi.mock('@/cover/AlbumCoverArtImage', () => ({ AlbumCoverArtImage: () => null }));
const local = 'local-01234567-89ab-cdef-0123-456789abcdef';

function CurrentLocation() {
  const location = useLocation();
  return <output aria-label="route">{location.pathname}{location.search} {JSON.stringify(location.state)}</output>;
}

describe('mobile Library heading and owned collections', () => {
  beforeEach(() => {
    resetAllStores();
    useAuthStore.setState({
      activeServerId: local,
      servers: [{ id: local, name: 'Local music', kind: 'local', url: '', username: '', password: '', localRoots: [] }],
      libraryBrowseServerIds: [local],
    });
    usePlaylistStore.setState({
      fetchPlaylists: vi.fn(async () => undefined),
      playlists: [
        { id: 'one', serverId: local, name: 'Evening Mix', songCount: 3, duration: 100, created: '', changed: '' },
        { id: 'remote', serverId: 'unselected', name: 'Other Server Mix', songCount: 10, duration: 500, created: '', changed: '' },
      ],
    });
  });

  it('shows a favorites card and only playlists in the selected source', () => {
    renderWithProviders(<><MobileLibraryHub /><CurrentLocation /></>);
    expect(screen.getByRole('button', { name: 'Liked music' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /Evening Mix/ })).toBeInTheDocument();
    expect(screen.queryByText('Other Server Mix')).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: /Evening Mix/ }));
    expect(screen.getByLabelText('route')).toHaveTextContent('/playlists/one');
    expect(screen.getByLabelText('route')).toHaveTextContent(local);
  });

  it('opens the existing settings source sheet from the manage-music shortcut', () => {
    renderWithProviders(<><MobileLibraryHub /><CurrentLocation /></>);
    fireEvent.click(screen.getByRole('button', { name: 'Add music folders' }));
    expect(screen.getByLabelText('route')).toHaveTextContent('/settings');
    expect(screen.getByLabelText('route')).toHaveTextContent(local);
    expect(screen.getByLabelText('route')).toHaveTextContent('"tab":"servers"');
  });
});
