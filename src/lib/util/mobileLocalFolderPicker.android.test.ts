import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { chooseMobileMusicRoot } from './mobileLocalFolderPicker';

vi.mock('@/lib/util/platform', () => ({ IS_ANDROID: true }));

beforeEach(() => {
  window.PsysonicLocalFolderPicker = { chooseLocalRoot: vi.fn() };
});

afterEach(() => {
  delete window.PsysonicLocalFolderPicker;
  delete window.__psyLocalRootSelected;
});

it('distinguishes authorized directory selection from cancellation', async () => {
  const selected = chooseMobileMusicRoot();
  window.__psyLocalRootSelected?.('grant');
  await expect(selected).resolves.toEqual(['grant']);
  expect(window.__psyLocalRootSelected).toBeUndefined();
  const cancelled = chooseMobileMusicRoot();
  window.__psyLocalRootSelected?.('');
  await expect(cancelled).resolves.toEqual([]);
});

it('rejects native permission/launch failures and releases the callback for retry', async () => {
  const failed = chooseMobileMusicRoot();
  window.__psyLocalRootSelected?.('', 'Permission denied');
  await expect(failed).rejects.toThrow('Permission denied');
  expect(window.__psyLocalRootSelected).toBeUndefined();

  window.PsysonicLocalFolderPicker = { chooseLocalRoot: () => { throw new Error('Picker unavailable'); } };
  await expect(chooseMobileMusicRoot()).rejects.toThrow('Picker unavailable');
  expect(window.__psyLocalRootSelected).toBeUndefined();
});

it('does not overwrite an outstanding native picker result handler', async () => {
  const pending = chooseMobileMusicRoot();
  const handler = window.__psyLocalRootSelected;
  await expect(chooseMobileMusicRoot()).rejects.toThrow('already open');
  expect(window.__psyLocalRootSelected).toBe(handler);
  handler?.('grant');
  await expect(pending).resolves.toEqual(['grant']);
});
