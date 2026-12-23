import {useAuthStore} from '@/store/authStore';
import { beforeEach, describe, expect, it } from 'vitest';
import { fireEvent, screen } from '@testing-library/react';
import { renderWithProviders } from '@/test/helpers/renderWithProviders';
import { resetAllStores } from '@/test/helpers/storeReset';
import { makeInitialOrbitState, ORBIT_DEFAULT_SETTINGS } from '@/features/orbit/api/orbit';
import { useOrbitStore } from '@/features/orbit';
import { useSidebarStore } from '@/features/sidebar';
import MobileTabBar from './MobileTabBar';

function session(role: 'host' | 'guest', guestSuggestions: number) {
  const base = makeInitialOrbitState({ sid: 'sess', host: 'host', name: 'Room' });
  const queue = Array.from({ length: guestSuggestions }, (_, i) => ({ trackId: `g${i}`, addedBy: 'guest1', addedAt: i }));
  useOrbitStore.setState({ role, phase: 'active', state: { ...base, queue, settings: { ...ORBIT_DEFAULT_SETTINGS, autoApprove: false } } });
}

const orbitTab = () => screen.getByRole('button', { name: /Orbit/ });

describe('MobileTabBar Orbit tab', () => {
  beforeEach(() => {
    resetAllStores();
  });

  it('shows nothing extra outside a session', () => {
    renderWithProviders(<MobileTabBar />, { route: '/' });
    expect(orbitTab().querySelector('.mobile-tabbar__live-dot, .mobile-tabbar__badge')).toBeNull();
  });

  it('marks a running session with the live dot', () => {
    session('guest', 3);
    renderWithProviders(<MobileTabBar />, { route: '/' });
    expect(orbitTab().querySelector('.mobile-tabbar__live-dot')).not.toBeNull();
    expect(orbitTab().querySelector('.mobile-tabbar__badge')).toBeNull();
    expect(orbitTab()).toHaveTextContent('Live');
  });

  it('shows the host how many suggestions wait for approval, and tells VoiceOver', () => {
    session('host', 3);
    renderWithProviders(<MobileTabBar />, { route: '/' });
    expect(orbitTab().querySelector('.mobile-tabbar__badge')?.textContent).toBe('3');
    expect(orbitTab().querySelector('.mobile-tabbar__live-dot')).toBeNull();
    expect(orbitTab()).toHaveTextContent('3 Pending approvals');
  });
});

describe('MobileTabBar fixed navigation', () => {
  beforeEach(() => {
    resetAllStores();
  });

  it('a tap navigates to explicit Mainstage, never just unfolds', () => {
    renderWithProviders(<MobileTabBar />, { route: '/library' });
    fireEvent.click(screen.getByRole('button', { name: /Mainstage/ }));
    expect(screen.getByRole('button', { name: /Mainstage/ })).toHaveAttribute('aria-current', 'page');
  });
});

it('keeps local playlists available without a remote Orbit tab',()=>{
  resetAllStores();
  const id=useAuthStore.getState().addServer({kind:'local',name:'Local',url:'',username:'',password:''});
  useAuthStore.getState().setActiveServer(id);
  renderWithProviders(<MobileTabBar/>,{route:'/library'});
  expect(screen.getByRole('button',{name:/Playlists/})).toBeInTheDocument();
  expect(screen.queryByRole('button',{name:/Orbit/})).toBeNull();
});

it('the local NetEase shell has three tabs and search is not a bottom action', () => {
  resetAllStores();
  const id=useAuthStore.getState().addServer({kind:'local',name:'Local',url:'',username:'',password:''});
  useAuthStore.getState().setActiveServer(id);
  document.documentElement.setAttribute('data-theme','netease-light');
  try {
    renderWithProviders(<MobileTabBar/>,{route:'/library'});
    expect(screen.getAllByRole('button')).toHaveLength(3);
    expect(screen.getByRole('button',{name:/Library/})).toHaveAttribute('aria-current','page');
    expect(screen.queryByRole('button',{name:/Search/})).toBeNull();
    expect(screen.getAllByRole('button')[0]).toHaveTextContent('Library');
  } finally { document.documentElement.removeAttribute('data-theme'); }
});

it('remote mode keeps four tabs and no bottom search', () => {
  resetAllStores();
  renderWithProviders(<MobileTabBar />, { route: '/library' });
  expect(screen.getAllByRole('button')).toHaveLength(4);
  expect(orbitTab()).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /Search/ })).toBeNull();
});

it('honours a previously hidden Mainstage', () => {
  useSidebarStore.getState().toggleItem('mainstage');
  try {
    renderWithProviders(<MobileTabBar />, { route: '/library' });
    expect(screen.queryByRole('button', { name: 'Mainstage' })).toBeNull();
  } finally {
    useSidebarStore.getState().reset();
  }
});
