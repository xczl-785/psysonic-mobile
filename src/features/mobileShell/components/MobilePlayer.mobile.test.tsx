import { beforeEach, describe, expect, it, vi } from 'vitest';
import { act, fireEvent, screen, within } from '@testing-library/react';
import { renderWithProviders } from '@/test/helpers/renderWithProviders';
import { resetAllStores } from '@/test/helpers/storeReset';
import { makeTrack, seedQueue } from '@/test/helpers/factories';
import { registerDefaultCoverInvokeHandlers } from '@/test/mocks/tauri';
import { swipe } from '@/test/helpers/touch';
import { usePlayerStore } from '@/features/playback/store/playerStore';
import { useThemeStore } from '@/store/themeStore';
import { useAuthStore } from '@/store/authStore';
import MobilePlayer from './MobilePlayer';

const lines = vi.hoisted(() => [{ time: 0, text: 'The first line' }, { time: 50, text: 'The second line' }]);
vi.mock('@/features/lyrics/hooks/useLyrics', () => ({
  useLyrics: () => ({
    syncedLines: lines,
    wordLines: null,
    plainLyrics: null,
    pronunciationLines: null,
    pronunciationPlainLyrics: null,
    translations: [],
    source: 'server',
    loading: false,
    notFound: false,
    refresh: () => {},
  }),
}));

describe('NetEase phone player layout', () => {
  beforeEach(() => {
    resetAllStores();
    registerDefaultCoverInvokeHandlers();
    useThemeStore.setState({ theme: 'netease-light', enableThemeScheduler: false });
    useAuthStore.setState({ lyricsSources: [{ id: 'server', enabled: true }] });
    seedQueue([makeTrack({ id: 'song-a', title: 'Vinyl track', artist: 'Artist', duration: 200 }),
      makeTrack({ id: 'song-b', title: 'Next vinyl track', duration: 200 })]);
  });

  it('places the real title and more menu above the record, with five bottom transport controls', () => {
    const { container } = renderWithProviders(<MobilePlayer />, { route: '/now-playing' });
    const header = container.querySelector('.mobile-player__top') as HTMLElement;
    expect(within(header).getByText('Vinyl track')).toBeInTheDocument();
    const more = within(header).getByRole('button', { name: 'More options' });
    fireEvent.pointerDown(more);
    fireEvent.click(more);
    expect(usePlayerStore.getState().contextMenu).toMatchObject({ isOpen: true, placeAbove: false });
    act(() => usePlayerStore.getState().closeContextMenu());
    expect(within(header).getByRole('button', { name: 'Back' })).toBeInTheDocument();
    const body = container.querySelector('.mobile-player__body') as HTMLElement;
    const actionRow = body.querySelector('.mobile-player__footer');
    expect(body.firstElementChild).toBe(actionRow);
    expect(within(body.querySelector('.mobile-player__transport') as HTMLElement).getAllByRole('button').map(b => b.getAttribute('aria-label')))
      .toEqual(['Shuffle / Repeat', 'Previous Track', 'Play', 'Next Track', 'Queue']);
    act(() => usePlayerStore.setState({ waveformBins: [0.2, 0.4, 0.6] }));
    expect(body.querySelector('.mobile-player__bar-fill')).toBeInTheDocument();
    expect(body.querySelector('.mobile-player__waveform')).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Queue' }));
    expect(screen.getByRole('dialog')).toBeInTheDocument();
  });

  it('flips between vinyl and inline lyrics, while line taps continue to seek', () => {
    const seek = vi.fn();
    usePlayerStore.setState({ seek });
    renderWithProviders(<MobilePlayer />, { route: '/now-playing' });
    fireEvent.click(screen.getByRole('button', { name: 'Lyrics in fullscreen' }));
    const lyrics = screen.getByRole('region', { name: 'Lyrics' });
    expect(lyrics).toContainElement(screen.getByText('The second line'));
    fireEvent.click(screen.getByText('The second line'));
    expect(seek).toHaveBeenCalledWith(0.25);
    expect(lyrics).toBeInTheDocument();
    fireEvent.click(lyrics);
    expect(screen.queryByRole('region', { name: 'Lyrics' })).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Lyrics' }));
    expect(screen.getByRole('region', { name: 'Lyrics' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Lyrics' }));
    expect(screen.getByRole('button', { name: 'Lyrics in fullscreen' })).toBeInTheDocument();
  });

  it('keeps shuffle and repeat independently available under the playback mode key', () => {
    renderWithProviders(<MobilePlayer />, { route: '/now-playing' });
    fireEvent.click(screen.getByRole('button', { name: 'Shuffle / Repeat' }));
    const sheet = screen.getByRole('dialog');
    fireEvent.click(within(sheet).getByRole('button', { name: 'Shuffle' }));
    expect(usePlayerStore.getState().shuffleMode).toBe(true);
    fireEvent.click(within(sheet).getByRole('button', { name: 'Repeat' }));
    expect(usePlayerStore.getState().repeatMode).toBe('all');
    expect(usePlayerStore.getState().shuffleMode).toBe(true);
  });

  it('does not turn a sideways track skip into a lyrics flip', () => {
    const { container } = renderWithProviders(<MobilePlayer />, { route: '/now-playing' });
    const cover = container.querySelector('.mobile-player__cover') as HTMLElement;
    act(() => { swipe(cover, { x: 300, y: 300 }, { x: 150, y: 310 }); });
    expect(usePlayerStore.getState().currentTrack?.id).toBe('song-b');
    fireEvent.click(cover);
    expect(screen.queryByRole('region', { name: 'Lyrics' })).not.toBeInTheDocument();
  });
});
