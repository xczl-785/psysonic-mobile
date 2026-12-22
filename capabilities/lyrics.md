# 歌词与跟唱

## Quick Read

- **id**: `lyrics`
- **name**: 歌词与跟唱

责任：歌词来源、缓存和移动显示。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### LYR-01: 歌词有来源和缓存

useLyrics 以条目所属服务器及 track id 建键，读取内嵌歌词优先，再依配置选择歌词源；LRC/增强 LRC 解析独立。本地曲目先查授权原件内嵌歌词，再查同目录同名 LRC；无本地歌词且在线可达时按设置回退。

**Evidence**:
- 实现或配置：`src/features/lyrics/hooks/useLyrics.ts` — `useLyrics`
- 实现或配置：`src/features/lyrics/utils/lrc.ts`
- 实现或配置：`src/features/lyrics/utils/lyricsPersistentCache.ts`
- 测试入口（未执行）：`src/features/lyrics/hooks/useLyrics.embedded.test.ts`

### LYR-02: 移动歌词跟随触控播放器

LyricsPane 与移动触控 full player 同步，手机使用 classic 滚动及默认字号，不沿桌面键鼠缩放。

**Evidence**:
- 实现或配置：`src/features/mobileShell/components/MobilePlayer.tsx` — `Scrubber`
- 实现或配置：`src/features/lyrics/components/LyricsPane.tsx`
- 实现或配置：`src/features/lyrics/hooks/useLyricsAppearance.ts`
- 测试入口（未执行）：`src/features/lyrics/hooks/useLyricsAppearance.mobile.test.tsx`

**Wave 1 Evidence**:
- 实现：`src-tauri/src/local_library.rs`、`src-tauri/crates/psysonic-library/src/local_source/provider.rs`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
