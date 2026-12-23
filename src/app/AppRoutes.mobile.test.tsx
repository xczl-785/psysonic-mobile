import { Suspense } from 'react';
import { beforeEach, describe, expect, it } from 'vitest';
import { screen, waitFor } from '@testing-library/react';
import { renderWithProviders } from '@/test/helpers/renderWithProviders';
import { resetAllStores } from '@/test/helpers/storeReset';
import { registerDefaultCoverInvokeHandlers } from '@/test/mocks/tauri';
import AppRoutes from './AppRoutes';
import { useLocation } from 'react-router';
import { useSidebarStore } from '@/features/sidebar';

function Location() { return <output data-testid="location">{useLocation().pathname}</output>; }

function renderAt(route: string) {
  return renderWithProviders(
    <><Suspense fallback={null}><AppRoutes /></Suspense><Location /></>,
    { route },
  );
}

describe('AppRoutes in the touch shell build', () => {
  beforeEach(() => {
    resetAllStores();
    useSidebarStore.getState().reset();
    registerDefaultCoverInvokeHandlers();
  });

  it('the default phone root redirects to Library while Mainstage remains an explicit route', async () => {
    const first = renderAt('/');
    await waitFor(() => expect(screen.getByTestId('location')).toHaveTextContent('/library'));
    first.unmount();
    renderAt('/mainstage');
    expect(screen.getByTestId('location')).toHaveTextContent('/mainstage');
  });

  it('keeps an existing custom Mainstage preference rather than overriding it', async () => {
    useSidebarStore.getState().toggleItem('genres');
    renderAt('/');
    expect(screen.getByTestId('location').textContent).toBe('/');
  });

  it('/library is the Library tab root', async () => {
    renderAt('/library');
    expect(await screen.findByRole('heading', { name: 'Library' })).toBeInTheDocument();
    expect(screen.getAllByRole('navigation', { name: 'Library' }).length).toBeGreaterThan(0);
  });

  it('/orbit is the Orbit tab root', async () => {
    renderAt('/orbit');
    expect(await screen.findByText('Create a session')).toBeInTheDocument();
    expect(screen.getByText('Join a session')).toBeInTheDocument();
  });

  it('/now-playing is the full-screen touch player', () => {
    const { container } = renderAt('/now-playing');
    expect(container.querySelector('.mobile-player')).not.toBeNull();
    expect(container.querySelector('.mp-view')).toBeNull();
  });
});
