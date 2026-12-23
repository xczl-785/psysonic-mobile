# 音频处理、分析与曲间过渡

## Quick Read

- **id**: `audio-processing`
- **name**: 音频处理、分析与曲间过渡

责任：解码、波形、响度和过渡。初始事实基线为 `99acd000`，现行规则已按本分支实现修订（见[索引](README.md)）。

## Current Rules

### AUD-01: 共享分析与原件判定

音频 crate 接入 Symphonia 和 lofty；已有缓存文件分析打开 PathBuf；本地原件通过授权可寻址原件句柄进入共享音频管线，已有 local_original_verified 区分可信本地原件与缓存/转码。该机制不自动赋予任意 content URI 文件访问权。

**Evidence**:
- 实现或配置：`src-tauri/crates/psysonic-audio/Cargo.toml`
- 实现或配置：`src-tauri/crates/psysonic-audio/src/commands.rs` — `local_original_verified`
- 实现或配置：`src-tauri/crates/psysonic-audio/src/analysis_dispatch/file_dispatch.rs` — `prepare_track_analysis_file`
- 实现或配置：`src/store/localPlaybackResolve.ts` — `localPlaybackOriginalVerifiedForUrl`

### AUD-02: 手机硬件音量与功能门

手机应用内音量设为满幅，硬件控制实际响度；播放速率、Hi-Res 及轨道变化通知受移动端门限制；车机连接时 EQ 有效态另算。

**Evidence**:
- 实现或配置：`src/features/mobileShell/utils/fullAppVolume.ts`
- 实现或配置：`src/features/playback/store/playbackRateStore.ts`
- 实现或配置：`src/lib/audio/hiResCrossfadeResample.ts`
- 测试入口（未执行）：`src/store/eqStoreCar.test.ts`

### AUD-03: 现有过渡入口

触控播放器提供波形进度条和过渡/音频选项，复用播放状态和共享引擎，不另行调度音频。

**Evidence**:
- 实现或配置：`src/features/mobileShell/components/MobilePlayer.tsx` — `Scrubber`
- 实现或配置：`src/features/mobileShell/components/MobileAudioOptionsSheet.tsx`
- 实现或配置：`src/features/mobileShell/components/TransitionModeChips.tsx`
- 测试入口（未执行）：`src/features/mobileShell/components/MobileAudioOptionsSheet.test.tsx`

### AUD-04: 原件分析缓存

本地原件刷新与分析缓存的所有权按 LIB-03：枚举/原件读取失败不清除已有分析；同一完整指纹的移动不因时间戳变化丢失分析缓存，内容变更或旧无指纹修订升级时重新确认。

**Evidence**:
- 实现：`src-tauri/src/local_library.rs`
- 实现：`src-tauri/crates/psysonic-audio/src/native_local_input.rs`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
