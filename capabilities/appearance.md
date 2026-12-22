# 主题与界面个性化

## Quick Read

- **id**: `appearance`
- **name**: 主题与界面个性化

责任：主题状态和触控布局。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### UI-01: 主题通过同一存储和注册表

基线默认主题 mocha；已有按系统/时钟切换日夜主题，独立用户主题/注入。尚无 desktop personal 的 netease 两个 theme id。

**Evidence**:
- 实现或配置：`src/store/themeStore.ts` — `useThemeStore`
- 实现或配置：`src/lib/themes/themeRegistry.ts`
- 实现或配置：`src/lib/themes/themeInjection.ts`
- 测试入口（未执行）：`src/store/themeStore.test.ts`

### UI-02: 手机保留系统文字与控件

系统字体及移动缩放门；Touch 设置使用 sheet 等触控控件，以同一设置读取和修改，不另建手机设置副本。

**Evidence**:
- 实现或配置：`src/store/fontStore.ts`
- 实现或配置：`src/app/AppShell.tsx`
- 实现或配置：`src/features/settings/components/AppearanceTab.tsx`
- 测试入口（未执行）：`src/features/settings/components/AppearanceTab.mobile.test.tsx`

### UI-03: 布局由窗口宽度决定

具体触控壳行为归 mobile-shell；主题 token 应在三种布局中一致。

**Evidence**:
- 实现或配置：`src/features/mobileShell/utils/shellLayout.ts` — `shellLayoutForWidth`
- 实现或配置：`src/styles/mobile/mobile-layouts.css`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
