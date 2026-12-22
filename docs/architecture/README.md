# 共享与移动隔离架构

权威移动差异注册表：[MOBILE.md](../../MOBILE.md)。此页只提供结构图和变更定位，不抄录差异表。

| 层 | 当前路径与职责 | 改动边界 |
| --- | --- | --- |
| 共享数据/业务 | `src/store/`（auth、播放恢复、主题）、`src/lib/library/`（聚合/索引）、`src/lib/api/`（IPC/远程协议）；`src-tauri/crates/psysonic-library`、analysis、audio、core、syncfs | 使用共享来源、队列、设置、错误边界，不复制为 mobile 专属业务 store |
| 共享 Rust 入口 | `src-tauri/src/lib.rs`、`src-tauri/src/lib_commands`、`src-tauri/src/startup` | cfg(desktop) 与 cfg(mobile) 的命令注册、初始化、stub 全部核对；iOS audio session/Android context 必须在打开 output 前 |
| 移动 touch | `src/lib/util/platform.ts` 的 IS_MOBILE_SHELL；`src/app/AppShell.tsx` 分支；`src/features/mobileShell/`、`src/styles/mobile/` | 独立 touch 组件复用同一 store；三宽度布局仍须验证。桌面视图的改动不能替代 touch twin |
| Android | `src-tauri/src/android/`（Rust）；`src-tauri/android/*.kt`（activity、媒体服务、车载、文件、widgets、alarm/cast）；`src/features/mobileShell/android/` | target_os=android / IS_ANDROID 隔离；JS bridge 与 JNI/生命周期需验证。patch-gen 复制到生成 Gradle 工程 |
| iOS | `src-tauri/src/ios/`（audio_session、scene、CarPlay、Siri、orientation 等）；`src-tauri/ios/widgets/` Swift；`src/features/mobileShell/ios/` | target_os=ios / IS_IOS 隔离；保留 build→设置原生 hook→run 顺序；patch-gen 安装 Widget extension |
| 平台配置与构建 | `src-tauri/tauri.{ios,android}.conf.json`、`Info.ios.plist`、`capabilities/mobile.json`、两端 patch-gen、CI | 不直接维护生成工程；目标权限、签名、系统生命周期不能只用桌面模拟 |

数据/控制：UI routes → shared store/actions → library/analysis/audio IPC → Rust crates；系统媒体操作 native↔bridge↔store。Android Auto 冷启动 ExoPlayer 与 Rust 前台播放器之间还有 snapshot/handover；不能假定两路路径等同。相关代码锚点：`PsysonicCarPlayer.kt`、`androidAutoSnapshot.ts`。详见[播放](../../capabilities/playback-session.md)、[系统媒体](../../capabilities/mobile-media-integrations.md)、[存储](../../capabilities/mobile-storage.md)。

同步策略：上游 mobile main 继续承接 desktop upstream；personal 仅接受经验证的个人补丁。已有 `MOBILE.md` 注册表解释移动差异，合并时逐一复核共享文件交集、touch twin、i18n 与生成 IPC。个人 desktop 不是 mobile main 的替代上游；先选择性移植，再处理同步冲突。
