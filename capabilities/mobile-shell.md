# 触控壳层与移动导航

## Quick Read

- **id**: `mobile-shell`
- **name**: 触控壳层与移动导航

责任：手机、平板折叠窗口及触控交互。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### TOUCH-01: 宽度驱动三布局

小于 600 CSS px 窄屏用 TabBar + mini player，600–1023 medium 用折叠 sidebar + drawer，1024 起 wide sidebar + queue column。AppShell 在 IS_MOBILE_SHELL 分支装配各桥；宽度实时变化。

**Evidence**:
- 实现或配置：`src/features/mobileShell/utils/shellLayout.ts` — `shellLayoutForWidth`
- 实现或配置：`src/app/AppShell.tsx`
- 实现或配置：`src/features/mobileShell/hooks/useShellLayout.ts`
- 测试入口（未执行）：`src/features/mobileShell/hooks/useShellLayout.test.ts`

### TOUCH-02: 触控导航和手势

Mainstage、Library、Orbit、Playlists 是 mobile tab root；搜索由 MobileSearchHost 托管；长按 ring 和滑动是独立触控机制。

**Evidence**:
- 实现或配置：`src/features/mobileShell/utils/mobileTabs.ts` — `activeMobileTab`
- 实现或配置：`src/features/mobileShell/components/MobileTabBar.tsx`
- 实现或配置：`src/features/mobileShell/components/MobileTouchContextMenu.tsx`
- 测试入口（未执行）：`src/features/mobileShell/components/MobileTabBar.test.tsx`

### TOUCH-03: 手机系统栏与方向

Android activity 管理方向及系统栏，iOS plist 和 orientation 控制方向；两端全屏播放器与平板旋转是独立平台路径。

**Evidence**:
- 实现或配置：`src-tauri/android/MainActivity.kt`
- 实现或配置：`src/features/mobileShell/android/androidSystemBars.ts`
- 实现或配置：`src-tauri/Info.ios.plist`
- 测试入口（未执行）：`src/features/mobileShell/android/androidSystemBars.test.ts`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
