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

Mainstage、Library、Orbit、Playlists 是 mobile tab root；活动本地来源隐藏 Orbit，此时四入口含搜索，远端按既有规则显示 Orbit；搜索由 MobileSearchHost 托管；长按 ring 和滑动是独立触控机制。

**Evidence**:
- 实现或配置：`src/features/mobileShell/utils/mobileTabs.ts` — `activeMobileTab`
- 实现或配置：`src/features/mobileShell/components/MobileTabBar.tsx`
- 实现或配置：`src/features/mobileShell/components/MobileTouchContextMenu.tsx`
- 测试入口（未执行）：`src/features/mobileShell/components/MobileTabBar.test.tsx`

### TOUCH-03: 手机系统栏与方向

Android activity 管理方向及系统栏，iOS plist 和 orientation 控制方向；主 App 在认证前就按有效主题亮暗上报系统栏，以 iOS root controller 状态栏样式避免反写 OS 深浅色。两端全屏播放器与平板旋转是独立平台路径。

**Evidence**:
- 实现或配置：`src-tauri/android/MainActivity.kt`
- 实现或配置：`src/features/mobileShell/android/androidSystemBars.ts`
- 实现：`src-tauri/src/ios/system_bars.rs`
- 测试：`src/features/mobileShell/android/systemBars.mobile.test.ts`

### TOUCH-04: NetEase 全屏播放器

双主题下音轨封面为黑胶形态，播放/暂停控制旋转和唱臂位置；减少动态效果停止旋转动画。既有下滑退出、横滑切歌、歌词 sheet、时间轴、方向、安全区及播放控制不变；电台与其他主题保留原封面形态。

**Evidence**:
- 实现：`src/features/mobileShell/components/MobilePlayer.tsx`
- 实现：`src/styles/mobile/mobile-netease.css`
- 测试：`src/features/mobileShell/components/MobilePlayer.test.tsx`

## 核验边界

源码、配置与测试证据；[UI 验证报告](../docs/workspace/mobile-netease-ui.md) 记录实际结果，双端真机尚待复验。
