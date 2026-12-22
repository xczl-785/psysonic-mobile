# 后台播放、系统媒体、车载与小组件

## Quick Read

- **id**: `mobile-media-integrations`
- **name**: 后台播放、系统媒体、车载与小组件

责任：按平台原生媒体桥。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### SYS-01: 系统媒体会话与播放生命周期

Rust 初始化 iOS audio session、Android context；Android 原生 MediaService 提示与媒体会话由 Kotlin 管理，web listener 同步；iOS 中断、scene 及锁屏控制桥接独立。

**Evidence**:
- 实现或配置：`src-tauri/src/lib.rs` — `prepare_playback`
- 实现或配置：`src-tauri/src/ios/audio_session.rs`
- 实现或配置：`src-tauri/android/PsysonicMediaService.kt`
- 测试入口（未执行）：`src/features/mobileShell/ios/useIosAudioInterruptions.test.ts`

### SYS-02: 车载和语音共享目录但平台执行不同

car 共享列表与搜索/语音匹配；Android Auto 有独立 ExoPlayer 冷启动路径，远端 snapshot 的既有本地缓存丢失仍可退服务器 stream；原生本地曲目不产生此回退，Android Auto 冷启暂不承诺读取授权原件；iOS CarPlay 经 Rust scene 与前端 bridge。不能假定手机前台播放器成功即车载成功。

**Evidence**:
- 实现或配置：`src/features/mobileShell/car/carplayContent.ts`
- 实现或配置：`src/features/mobileShell/android/androidAutoSnapshot.ts` — `snapshotTrack`
- 实现或配置：`src-tauri/android/PsysonicCarPlayer.kt` — `uriFor`
- 测试入口（未执行）：`src/features/mobileShell/android/androidAutoHandover.test.ts`

### SYS-03: 小组件与系统操作

Android widgets/QS tiles 及 iOS WidgetKit/intent 由 native bridge 接收共享 snapshot；iOS extension 的 Swift 源及工程 patch 独立于 Rust。

**Evidence**:
- 实现或配置：`src/features/mobileShell/widgets/widgetSnapshot.ts`
- 实现或配置：`src-tauri/android/PsysonicWidgetProviders.kt`
- 实现或配置：`src-tauri/ios/widgets/Extension/PsysonicWidgets.swift`
- 测试入口（未执行）：`src/features/mobileShell/widgets/widgetSnapshot.test.ts`

### SYS-04: Android 专有能力

Android Alarm 源码存在，但 ANDROID_ALARM_AVAILABLE=false，当前不宣称可用；Google Cast 与 TV 为专用路径，后台下载有服务，不能把这些能力声明成 iOS 等价。

**Evidence**:
- 实现或配置：`src/features/mobileShell/alarm/alarmAvailability.ts` — `ANDROID_ALARM_AVAILABLE`
- 实现或配置：`src-tauri/android/PsysonicAlarmService.kt`
- 实现或配置：`src-tauri/android/PsysonicDownloadService.kt`
- 实现或配置：`src/features/mobileShell/android/googleCast.ts`

**Wave 1 Evidence**:
- 回归：`src/features/mobileShell/android/androidAutoSnapshot.test.ts`（原生本地源不生成网络 fallback）

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
