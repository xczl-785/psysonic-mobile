# 主题与界面个性化

## Quick Read

- **id**: `appearance`
- **name**: 主题与界面个性化

责任：主题状态和触控布局。初始事实基线为 `99acd000`（见[索引](README.md)），当前移动双主题行为见下列实现。

## Current Rules

### UI-01: 主题通过同一存储和注册表

移动新配置默认启用系统跟随，NetEase Light/NetEase Dark 随 OS 深浅色解析；已持久化 v3 或更旧配置按旧默认补缺失字段，保留已选主题、调度和社区主题入口。移动主题选择即时生效并退出调度，重新启用系统时可选择对应日夜主题。桌面旧默认仍为 mocha。启动 preflight、React 首帧和系统运行时共同使用相同主题 ID 与色板；iOS 不依赖返回恒 Light 的 tao window theme。

**Evidence**:
- 实现或配置：`src/store/themeStore.ts` — `useThemeStore`
- 实现：`public/startup-splash-preflight.js`
- 实现：`src/lib/hooks/useSystemPrefersDark.ts`
- 测试：`src/store/themeStore.mobile.test.ts`

### UI-02: 手机保留系统文字与控件

系统字体及移动缩放门；Touch 设置使用 sheet 等触控控件，以同一设置读取和修改，不另建手机设置副本。Appearance 提供 NetEase 双主题及系统切换入口、实际色板预览，Themes 保留固定/已安装/社区导入的完整入口。

**Evidence**:
- 实现：`src/features/settings/components/MobileNetEaseThemePicker.tsx`、`src/features/settings/components/InstalledThemes.tsx`
- 测试：`src/features/settings/components/AppearanceTab.mobile.test.tsx`、`src/features/mobileShell/components/MobileThemePreview.test.tsx`

### UI-03: 布局由窗口宽度决定

具体触控壳行为归 mobile-shell；NetEase 双主题共享同一语义色板，移动端独立区分页面、卡片/列表容器、搜索顶栏、迷你播放器、TabBar 和底部弹窗 Surface。窄屏通栏停靠和集合页/黑胶重构不改变 600px 起原有平板/宽屏双栏或三栏骨架。

**Evidence**:
- 实现或配置：`src/features/mobileShell/utils/shellLayout.ts` — `shellLayoutForWidth`
- 实现或配置：`src/styles/mobile/mobile-layouts.css`
- 实现：`src/styles/themes/netease.css`、`src/styles/mobile/mobile-netease.css`

## 核验边界

源码、配置与测试证据；[本次验证报告](../docs/workspace/mobile-netease-layout.md) 区分宿主、目标静态校验与双端真机未验。
