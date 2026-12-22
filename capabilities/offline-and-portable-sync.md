# 离线、下载与便携同步

## Quick Read

- **id**: `offline-and-portable-sync`
- **name**: 离线、下载与便携同步

责任：服务器下载、缓存、设备文件。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### OFF-01: 离线是已缓存服务器内容

手机可持续使用离线开关；离线浏览还受连接状态影响，主页/曲库路由保留。缓存分层和离线下载与本地曲库授权原件相互独立；移除本地目录仅改索引和派生结果，不写用户原件。

**Evidence**:
- 实现或配置：`src/store/devOfflineBrowseStore.ts`
- 实现或配置：`src/features/offline/utils/offlineBrowseMode.ts` — `isOfflineBrowseActive`
- 实现或配置：`src/features/offline/utils/offlineBrowseRouting.ts`
- 测试入口（未执行）：`src/features/offline/utils/offlineBrowseRouting.mobile.test.ts`

### OFF-02: 下载记录的持久化

手机大存储索引经 safeStorage/largeAwareStorage 进入 IndexedDB，启动预加载，按 entries 对象缓存索引；iOS 容器地址变更时只重定位默认媒体目录记录。

**Evidence**:
- 实现或配置：`src/lib/util/largeStorage.ts`
- 实现或配置：`src/main.tsx`
- 实现或配置：`src/store/localPlaybackResolve.ts` — `localPlaybackOriginalVerifiedForUrl`
- 测试入口（未执行）：`src/features/mobileShell/ios/rebaseLocalPlaybackPaths.test.ts`

### OFF-03: 计量网络与缓存清理

离线固定下载通过计量网络门；手机存储设置有热缓存清理入口，不是原始音乐文件管理。

**Evidence**:
- 实现或配置：`src/features/offline/utils/meteredDownloadGate.ts`
- 实现或配置：`src/features/offline/utils/offlinePinQueue.ts`
- 实现或配置：`src/features/settings/components/StorageTab.tsx`
- 测试入口（未执行）：`src/features/offline/utils/offlinePinQueue.metered.mobile.test.ts`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
