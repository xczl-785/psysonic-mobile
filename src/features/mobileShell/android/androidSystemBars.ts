/**
 * ⚠️ Android territory. The app draws behind the status and navigation bars; their icons
 * must suit the theme (light icons on a dark theme, dark icons on a light one). Samsung
 * picks that up itself, other makers (Honor / MagicOS) keep the system default and leave
 * dark icons on a dark app. The theme's background tells the activity which to use
 * (`PsysonicAndroidShell.setDarkBackground`, `src-tauri/android/MainActivity.kt`).
 */
import { IS_ANDROID, IS_IOS, IS_TV_NATIVE } from '@/lib/util/platform';
import { emit } from '@tauri-apps/api/event';

interface AndroidShellHost {
  setDarkBackground(dark: boolean): void;
  requestNavigationInset?(): void;
  /** See `androidNetwork.ts`. */
  isMetered?(): boolean;
  /** Whether the device has any camera (`hub/scanHubQr.ts`). Older app builds lack it. */
  hasCamera?(): boolean;
  /** See `mobileShell/utils/landscape.ts`. */
  allowLandscape?(allowed: boolean): void;
  /** See `androidBack.ts`. */
  setOverlayOpen?(open: boolean): void;
  /** The back key as if no overlay were open (`androidBack.ts`). Older app builds lack it. */
  back?(): void;
}

declare global {
  interface Window {
    PsysonicAndroidShell?: AndroidShellHost;
    __psyAndroidNavigationInset?: (physicalPixels: number) => void;
  }
}

/** Relative luminance of a CSS `rgb()` / `rgba()` colour; null when it cannot be read. */
export function luminanceOf(color: string): number | null {
  const parts = color.match(/[\d.]+/g)?.map(Number);
  if (!parts || parts.length < 3) return null;
  const [r, g, b] = parts.slice(0, 3).map(v => {
    const c = v / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** Whether the active theme's app background is dark. */
export function themeBackgroundIsDark(): boolean {
  const themeId = document.documentElement.getAttribute('data-theme');
  if (themeId === 'netease-light') return false;
  if (themeId === 'netease-dark') return true;
  const probe = document.createElement('div');
  probe.style.cssText = 'position:absolute;visibility:hidden;background-color:var(--bg-app)';
  document.body.appendChild(probe);
  const color = getComputedStyle(probe).backgroundColor;
  probe.remove();
  const luminance = luminanceOf(color);
  return luminance === null ? true : luminance < 0.4;
}

/** Reports the effective palette before login and on later changes, without changing OS appearance. Returns cleanup. */
export function installMobileSystemBars(): () => void {
  if (IS_TV_NATIVE || (!IS_ANDROID && !IS_IOS)) return () => {};
  let last: boolean | null = null;
  const report = () => {
    const dark = themeBackgroundIsDark();
    if (dark === last) return;
    last = dark;
    if (IS_ANDROID) window.PsysonicAndroidShell?.setDarkBackground(dark);
    else void emit('ios:dark-background', dark).catch(() => {});
  };
  report();
  // WebView env(safe-area-inset-bottom) can be zero despite edge-to-edge navigation.
  // Native values are physical pixels; CSS layout uses the current device pixel ratio.
  if (IS_ANDROID) {
    window.__psyAndroidNavigationInset = physicalPixels => {
      if (Number.isFinite(physicalPixels) && physicalPixels >= 0) {
        const cssPixels = physicalPixels / (window.devicePixelRatio || 1);
        document.documentElement.style.setProperty('--mobile-native-nav-bottom', `${cssPixels}px`);
      }
    };
    window.PsysonicAndroidShell?.requestNavigationInset?.();
  }
  const requestInset = () => {
    if (IS_ANDROID) window.PsysonicAndroidShell?.requestNavigationInset?.();
  };
  if (IS_ANDROID) window.addEventListener('resize', requestInset);
  let frame = 0;
  const schedule = () => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(report);
  };
  const observer = new MutationObserver(schedule);
  observer.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-theme-rev', 'style', 'class'] });
  return () => {
    observer.disconnect();
    cancelAnimationFrame(frame);
    if (IS_ANDROID) {
      window.removeEventListener('resize', requestInset);
      delete window.__psyAndroidNavigationInset;
      document.documentElement.style.removeProperty('--mobile-native-nav-bottom');
    }
  };
}
