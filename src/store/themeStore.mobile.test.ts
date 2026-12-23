import { describe, expect, it, vi } from 'vitest';
import { getScheduledTheme, migrateThemeState, useThemeStore } from './themeStore';
import { resolveEffectiveThemeId, resolveSplashPalette } from '@/lib/themes/startupThemeAppearance';
import { BUILTIN_THEME_IDS } from '@/config/startupSplashPalettes';

describe('mobile NetEase defaults and migration', () => {
  it('fresh installs follow system across the bundled pair', () => {
    const initial = useThemeStore.getInitialState();
    expect(initial.enableThemeScheduler).toBe(true);
    expect(initial.schedulerMode).toBe('system');
    expect(getScheduledTheme(initial, false)).toBe('netease-light');
    expect(getScheduledTheme(initial, true)).toBe('netease-dark');
    expect(BUILTIN_THEME_IDS).toEqual(expect.arrayContaining(['netease-light','netease-dark','latte','mocha']));
  });

  it('preserves old choices and existing schedule including v3 partial persisted state', () => {
    expect(migrateThemeState({ theme:'mocha' }, 3)).toMatchObject({ theme:'mocha', enableThemeScheduler:false, schedulerMode:'time', themeDay:'latte', themeNight:'mocha' });
    const state = { theme:'custom', enableThemeScheduler:true, schedulerMode:'time', themeDay:'latte', themeNight:'kanagawa-wave', timeDayStart:'06:30' };
    expect(migrateThemeState(state, 3)).toMatchObject(state);
  });

  it('cold splash resolves system immediately, but an explicit old theme wins', () => {
    const spy = vi.spyOn(window, 'matchMedia').mockImplementation(q => ({ matches: true, media:q }) as MediaQueryList);
    try {
      expect(resolveEffectiveThemeId()).toBe('netease-dark');
      expect(resolveSplashPalette('netease-dark').bg).toBe('#121214');
      expect(resolveSplashPalette('netease-light').bg).toBe('#f7f7f8');
      localStorage.setItem('psysonic_theme', JSON.stringify({state:{theme:'mocha', enableThemeScheduler:false}}));
      expect(resolveEffectiveThemeId()).toBe('mocha');
      localStorage.setItem('psysonic_theme', JSON.stringify({state:{enableThemeScheduler:true,schedulerMode:'system',themeDay:'netease-light',themeNight:'netease-dark'}}));
      expect(resolveEffectiveThemeId()).toBe('netease-dark');
    } finally { spy.mockRestore(); }
  });
});
