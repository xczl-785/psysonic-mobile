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

it('uses actual navigation inset in CSS pixels and refreshes it across viewport changes', () => {
  const requestNavigationInset = vi.fn();
  const originalDpr = window.devicePixelRatio;
  Object.defineProperty(window, 'devicePixelRatio', { configurable: true, value: 2 });
  window.PsysonicAndroidShell = { setDarkBackground: vi.fn(), requestNavigationInset };
  const stop = installMobileSystemBars();
  try {
    expect(requestNavigationInset).toHaveBeenCalledTimes(1);
    window.__psyAndroidNavigationInset?.(48);
    expect(document.documentElement.style.getPropertyValue('--mobile-native-nav-bottom')).toBe('24px');
    window.__psyAndroidNavigationInset?.(-1);
    expect(document.documentElement.style.getPropertyValue('--mobile-native-nav-bottom')).toBe('24px');
    window.dispatchEvent(new Event('resize'));
    expect(requestNavigationInset).toHaveBeenCalledTimes(2);
    window.__psyAndroidNavigationInset?.(96);
    expect(document.documentElement.style.getPropertyValue('--mobile-native-nav-bottom')).toBe('48px');
  } finally {
    stop();
    Object.defineProperty(window, 'devicePixelRatio', { configurable: true, value: originalDpr });
  }
  expect(window.__psyAndroidNavigationInset).toBeUndefined();
  expect(document.documentElement.style.getPropertyValue('--mobile-native-nav-bottom')).toBe('');
});
