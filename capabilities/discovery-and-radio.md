# 推荐、混音与网络电台

## Quick Read

- **id**: `discovery-and-radio`
- **name**: 推荐、混音与网络电台

责任：Mainstage、混音、电台。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### DISC-01: 触控主页是既有推荐入口

Mainstage 有独立触控视图，沿 Home/feed 与 existing store；Library 分页路线包括 Random/Lucky mix/Radio。

**Evidence**:
- 实现或配置：`src/features/home/pages/TouchMainstage.tsx` — `TouchMainstage`
- 实现或配置：`src/features/home/pages/homeFeedLoader.ts`
- 实现或配置：`src/features/mobileShell/utils/mobileTabs.ts` — `activeMobileTab`
- 测试入口（未执行）：`src/features/home/pages/TouchMainstage.mobile.test.tsx`

### DISC-02: 网络电台属于单独音源

电台保留相应路由和触控页面，移动 bridge 与媒体控制联动；不是离线原生曲库。

**Evidence**:
- 实现或配置：`src/features/radio/pages/InternetRadio.tsx`
- 实现或配置：`src/features/mobileShell/components/MobileRadioBridge.tsx`
- 测试入口（未执行）：`src/features/mobileShell/android/androidMediaRadio.test.ts`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
