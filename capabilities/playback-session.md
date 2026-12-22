# 播放会话、队列与媒体控制

## Quick Read

- **id**: `playback-session`
- **name**: 播放会话、队列与媒体控制

责任：播放器会话、队列、恢复。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### PLAY-01: 共享 Rust 播放

psysonic-local:// 解码成磁盘文件路径，用于离线及热缓存；原生本地源使用 psysonic-library-local://local-UUID/local-track-ID，由独立原件读取工厂解码为授权可 seek 的句柄，不将原件路径输入缓存/网络分支；常规播放、预载、队列逻辑与手机壳共享，并非原生 Android/iOS 播放器完全替换。

**Evidence**:
- 实现或配置：`src-tauri/crates/psysonic-audio/src/play_input.rs` — `open_local_file_input`
- 实现或配置：`src-tauri/crates/psysonic-audio/src/preload_commands.rs`
- 实现或配置：`src/features/playback/store/playTrackAction.ts`
- 测试入口（未执行）：`src/features/playback/store/coldResumePlayback.test.ts`

### PLAY-02: 触控队列操作

触控队列通过握柄重排、滑动/长按菜单和撤销；窄屏队列是 sheet，其他布局由 ShellQueue 管理。

**Evidence**:
- 实现或配置：`src/features/mobileShell/components/MobileQueueSheet.tsx`
- 实现或配置：`src/features/mobileShell/components/ShellQueue.tsx`
- 实现或配置：`src/features/queue/hooks/useTouchQueueReorder.ts`
- 测试入口（未执行）：`src/features/mobileShell/components/MobileQueueSheet.test.tsx`

### PLAY-03: 恢复与报告

远端保留启动服务器队列拉取、欠交播放补送、无限队列续填；原生本地源不向服务器推拉队列；触控播放器不另建一份队列状态。

**Evidence**:
- 实现或配置：`src/app/hooks/useIdlePlayQueuePull.ts`
- 实现或配置：`src/features/mobileShell/utils/owedPlaysOnReturn.ts`
- 实现或配置：`src/features/mobileShell/utils/infiniteQueueWatch.ts`
- 实现或配置：`src/features/playback/store/playerStore.ts`

**Wave 1 Evidence**：
- `src-tauri/crates/psysonic-audio/src/native_local_input.rs`、`src-tauri/crates/psysonic-audio/src/commands.rs`、`src/lib/media/nativeLocalSource.ts`。

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
