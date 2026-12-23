import { afterEach, expect, it, vi } from 'vitest';
import { emit } from '@tauri-apps/api/event';
import { installMobileSystemBars } from './androidSystemBars';

afterEach(() => document.documentElement.removeAttribute('data-theme'));
it('reports actual light and dark mobile palettes to the iOS bridge', async () => {
  document.documentElement.setAttribute('data-theme','netease-light');
  const stop=installMobileSystemBars();
  try {
    expect(emit).toHaveBeenCalledWith('ios:dark-background',false);
    document.documentElement.setAttribute('data-theme','netease-dark');
    await vi.waitFor(()=>expect(emit).toHaveBeenCalledWith('ios:dark-background',true));
  } finally { stop(); }
});
