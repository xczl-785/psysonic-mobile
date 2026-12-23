import { afterEach, expect, it, vi } from 'vitest';
vi.mock('@/lib/util/platform', () => ({ IS_ANDROID:true, IS_IOS:false, IS_TV_NATIVE:false }));
import { installMobileSystemBars } from './androidSystemBars';
afterEach(() => {
  document.documentElement.removeAttribute('data-theme');
  delete window.PsysonicAndroidShell;
});
it('calls Android native contrast bridge at startup and on palette changes', async () => {
  const setDarkBackground=vi.fn();
  window.PsysonicAndroidShell={setDarkBackground};
  document.documentElement.setAttribute('data-theme','netease-dark');
  const stop=installMobileSystemBars();
  try {
    expect(setDarkBackground).toHaveBeenCalledWith(true);
    document.documentElement.setAttribute('data-theme','netease-light');
    await vi.waitFor(()=>expect(setDarkBackground).toHaveBeenCalledWith(false));
  } finally { stop(); }
});
