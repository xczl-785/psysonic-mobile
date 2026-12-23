# 触控壳层与移动导航

## Quick Read

- **id**: `mobile-shell`
- **name**: 触控壳层与移动导航

责任：手机、平板折叠窗口及触控交互。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### TOUCH-01: 宽度驱动三布局

小于 600 CSS px 窄屏采用真实网格底部停靠行（全宽 MiniPlayer 紧贴全宽 TabBar，安全区只计次），滚动不再折叠或浮动底栏；600–1023 medium 用折叠 sidebar + drawer，1024 起 wide sidebar + queue column。AppShell 在 IS_MOBILE_SHELL 分支装配各桥；宽度实时变化。

**Evidence**:
- 实现或配置：`src/features/mobileShell/utils/shellLayout.ts` — `shellLayoutForWidth`
- 实现或配置：`src/app/AppShell.tsx`
- 实现或配置：`src/features/mobileShell/hooks/useShellLayout.ts`
- 测试入口（未执行）：`src/features/mobileShell/hooks/useShellLayout.test.ts`

### TOUCH-02: 触控导航和手势

Library、Mainstage、Orbit、Playlists 是 mobile tab root；活动本地来源隐藏 Orbit，此时三个底部入口，远端四个。窄屏搜索移至常驻顶部圆角栏，继续由 MobileSearchHost 托管。默认未定制侧栏配置的窄屏根路径直接进入 Library，Mainstage 保留独立路由；已定制导航顺序与宽屏布局保留。长按 ring 和滑动独立。MiniPlayer 的队列按钮直接打开既有 MobileQueueSheet。

**Evidence**:
- 实现或配置：`src/features/mobileShell/utils/mobileTabs.ts` — `activeMobileTab`
- 实现或配置：`src/features/mobileShell/components/MobileTabBar.tsx`
- 实现或配置：`src/features/mobileShell/components/MobileTouchContextMenu.tsx`
- 测试入口（未执行）：`src/features/mobileShell/components/MobileTabBar.test.tsx`

### TOUCH-03: 手机系统栏与方向

Android activity 管理方向及系统栏，iOS plist 和 orientation 控制方向；Android WebView 的 CSS inset 不足时，由 activity 只读汇报实际 navigationBars bottom（排除 IME），JS 转 CSS 像素，与 CSS env 取大；底栏、队列与黑胶安全区共用。主 App 在认证前就按有效主题亮暗上报系统栏，以 iOS root controller 状态栏样式避免反写 OS 深浅色。两端全屏播放器与平板旋转是独立平台路径。

**Evidence**:
- 实现或配置：`src-tauri/android/MainActivity.kt`
- 实现或配置：`src/features/mobileShell/android/androidSystemBars.ts`
- 实现：`src-tauri/src/ios/system_bars.rs`
- 测试：`src/features/mobileShell/android/systemBars.mobile.test.ts`

### TOUCH-04: NetEase 全屏播放器

双主题下采用独立黑胶全屏布局，顶部居中曲目与艺人；播放/暂停控制旋转和唱臂位置，减少动态效果停止旋转与切换动画。点唱片/歌词按钮切换同一播放屏内的歌词，点行仍按原歌词时间轴 seek；细红进度条、五键播放控制与上拉队列共用原播放/队列逻辑。既有下滑退出、横滑切歌、方向及安全区保留；电台及其他主题继续原布局。

**Evidence**:
- 实现：`src/features/mobileShell/components/MobilePlayer.tsx`
- 实现：`src/styles/mobile/mobile-netease-player.css`
- 测试：`src/features/mobileShell/components/MobilePlayer.test.tsx`

### TOUCH-05: 曲库首页和集合详情

窄屏 Library 首页先展示核心快捷入口、喜欢音乐主卡和选中来源的真实歌单，保留旧自定义导航项在下方。目录管理进入现有 local source 设置，最近播放进入已有统计页（其中包含最近播放栏目）。专辑、歌单、收藏曲目、本地曲目和目录页共用 MobileCollectionHeader 与播放按钮样式，不改变来源、分页与播放语义；没有数据不制造占位统计。

**Evidence**:
- 实现：`src/features/mobileShell/pages/MobileLibraryHub.tsx`
- 实现：`src/features/mobileShell/components/MobileCollectionHeader.tsx`
- 实现：`src/styles/mobile/mobile-netease-collections.css`
- 测试：`src/features/mobileShell/pages/MobileLibraryHub.mobile.test.tsx`

## 核验边界

源码、配置与测试证据；[UI 验证报告](../docs/workspace/mobile-netease-layout.md) 记录实际结果，双端真机尚待复验。
