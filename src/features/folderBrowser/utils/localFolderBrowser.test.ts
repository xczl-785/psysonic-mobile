import { describe, expect, test, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { entryToTrack, folderBrowserEntryKey } from './folderBrowserHelpers';
import { listLocalDirectory, localDirectoryEntry, revealLocalTrack } from './localFolderBrowser';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

describe('native folder browser', () => {
  test('navigates using profile/root/relative ids and keeps the local source on playback rows', async () => {
    vi.mocked(invoke).mockResolvedValueOnce({
      directories: [{ name: 'Live', path: 'Bootlegs/Live' }],
      tracks: [{ id: 'local-track', title: 'Demo', isDir: false }],
    });
    const rows = await listLocalDirectory('local-profile', { rootId: 'root-a', relativeDir: 'Bootlegs' });
    expect(invoke).toHaveBeenLastCalledWith('local_library_directory', {
      serverKey: 'local-profile', rootId: 'root-a', relativeDir: 'Bootlegs',
    });
    expect(rows[0]).toMatchObject({ title: 'Live', isDir: true });
    expect(entryToTrack(rows[1])).toMatchObject({ id: 'local-track', serverId: 'local-profile', title: 'Demo' });
  });

  test('reveals the physical folder for a playing track rather than its metadata album', async () => {
    vi.mocked(invoke)
      .mockResolvedValueOnce({ rootId: 'b', relativeDir: 'Disc 2/Live' })
      .mockResolvedValueOnce({ directories: [{ name: 'Disc 2', path: 'Disc 2' }], tracks: [] })
      .mockResolvedValueOnce({ directories: [{ name: 'Live', path: 'Disc 2/Live' }], tracks: [] })
      .mockResolvedValueOnce({ directories: [], tracks: [{ id: 'track', title: 'Demo', isDir: false }] });
    const roots = ['a', 'b'].map(rootId => localDirectoryEntry(
      'local-profile', rootId, rootId, { rootId, relativeDir: '' },
    ));
    const track = entryToTrack({ id: 'track', serverId: 'local-profile', title: 'Demo', album: 'Studio', isDir: false });
    const result = await revealLocalTrack(track, roots);
    expect(result?.map(column => column.name)).toEqual(['', 'b', 'Disc 2', 'Live']);
    expect(result?.[result.length - 1]?.selectedKey).toBe(folderBrowserEntryKey(track));
  });
});
