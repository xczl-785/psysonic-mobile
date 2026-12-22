# 曲库图像与音频可视化

## Quick Read

- **id**: `artwork-and-visualizer`
- **name**: 曲库图像与音频可视化

责任：封面缓存与可视化。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### ART-01: 曲库封面按来源与缓存策略

封面读取途经 useCoverArt、resolveDisk、resolveEntry 和来源 key；本地源封面从授权原件的内嵌图片或同目录 cover/folder/front 派生；系统媒体消费应用派生封面而不是原件 URI。

**Evidence**:
- 实现或配置：`src/cover/useCoverArt.ts` — `useCoverArt`
- 实现或配置：`src/cover/resolveDisk.ts`
- 实现或配置：`src/cover/storageKeys.ts`
- 测试入口（未执行）：`src/cover/useCoverArt.test.tsx`

### ART-02: 系统媒体封面使用文件

移动端 MPRIS 兼容包装进入系统媒体桥；iOS 系统封面必须用文件路径，Android 锁屏/车载也读取磁盘封面。

**Evidence**:
- 实现或配置：`src/cover/integrations/mpris.ts`
- 实现或配置：`src/lib/api/mpris.ts`
- 实现或配置：`src-tauri/src/lib_commands/app_api/integration.rs`
- 测试入口（未执行）：`src/features/mobileShell/car/carplayCovers.test.ts`

### ART-03: 音频可视化共享数据

波形与音频分析来自共享音频 crate；触控进度显示在 MobilePlayer 的 Scrubber，不代表每款桌面视觉样式均移动端可用。

**Evidence**:
- 实现或配置：`src/features/mobileShell/components/MobilePlayer.tsx` — `Scrubber`
- 实现或配置：`src-tauri/crates/psysonic-audio/src/spectrum.rs`

**Wave 1 Evidence**：
- `src-tauri/crates/psysonic-library/src/local_source/provider.rs`、`src-tauri/src/cover_cache/native_local.rs`、`src/lib/media/nativeArtworkIdentity.ts`。

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
