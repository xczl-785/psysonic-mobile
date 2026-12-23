# Android 本地曲库 RC1 修复交审

## 基线、根因与落点

基线 `origin/personal @ 24aaa2b5`，实际发布 APK `mobile-v0.1.0-rc1`，SHA-256 `f6ec1897a26d188a9181d00e629f1aab668a22f98b0250fede94307c6fc09969`。Android release 开启 R8；Rust 通过 JVM 名称解析 Kotlin 的 `PsysonicLocalLibrary.list(Context,String)`、`open(Context,String,String)`，它们没有 Java 侧静态调用，旧 release DEX 只保留 Kotlin accept（混淆为 a）。实际 APK 用 apkanalyzer 检查与独立 Android Runtime 反射探针复核，均确认两个 JNI 目标不存在；原版 Rust 错误抹平导致 UI 只显示扫描失败。探针在模拟器 adb logcat 中记录如下（探针做同签名方法查找，不是声称未改应用自身打出此日志）：

```text
E PsysonicBridgeProbe: Release APK JNI method lookup failed: list
E PsysonicBridgeProbe: java.lang.NoSuchMethodException: dev.psysonic.player.PsysonicLocalLibrary.list [class android.content.Context, class java.lang.String]
E PsysonicBridgeProbe: Release APK JNI method lookup failed: open
E PsysonicBridgeProbe: java.lang.NoSuchMethodException: dev.psysonic.player.PsysonicLocalLibrary.open [class android.content.Context, class java.lang.String, class java.lang.String]
```

- Kotlin bridge 使用 `@Keep` 保持 R8 后的名称和方法，list/open 不再将异常转换为空字符串/-1；SAF grant、启动 picker 的失败记录 Log.e 并与取消选择区分。
- Rust 在 JNI 边界记录操作/真实错误；借用 Tao 存活的 global ref 创建本线程 local ref，不接管原引用所有权。JSON 错误独立记录，保留错误原因。保持 SAF 只读，不复制/删除原件。
- 设置追加成功授权的根目录先持久保存，再发扫描；失败仍保留已授权列表。picker 未完成期间延迟当前来源前台扫描，取消/失败补跑，不让自动扫描抢占目录回写；移除目录保留原先事务边界。
- 实机发现另有触控 Tracks 默认空白：本地原件不等于离线下载；含本地源的选择范围改用已有 SQLite 分页浏览、同步代际与触控列表，禁止网络回退；仅远端来源沿用既有发现页和离线下载视图。
- 新增 Kotlin JVM 签名测试及 release DEX 门禁 `src-tauri/android/check-local-library-apk.sh`；个人 Tag build 在发布前执行，旧 RC1 确实拒绝，修复两次 release 都通过。没有改上游发布流程。

## Android Emulator 实测（真实系统目录选择器/实际原件）

Mac Apple Silicon 外接盘安装 Android SDK、NDK 28.2.13676358、compileSdk 36、JDK17、Gradle 8.14.3、Android API35 Google APIs arm64-v8a AVD（Pixel 7，1080×2400）；Rust 1.99.1。本地 `npx tauri android build --ci --apk --target aarch64` 真实生成 R8 release APK（与 CI 测试包名 `dev.psysonic.player.ci` 一致，独立本机 debug 签名）。模拟器为隔离测试，使用合成 30 秒 FLAC、MP3、同目录 cover.png（纯红）与 Alpha.lrc、子目录。没有服务器账号，也未修改 LC 的音乐或应用数据；headless AVD 无宿主声音输出，依据播放进度、真实波形/封面及 Android media session 验证播放链路，不声称听感复验。

| 场景 | 结果 |
| --- | --- |
| 原版 APK 空白首启，SAF 选 MusicA → 允许 | 进入主界面，Mainstage 明示 Scan failed，Tracks 无曲目 |
| 原版设置追加 MusicB → 允许 | 根目录列表仍仅一条 UUID，错误仍在 |
| 修复中间 release 空白首启选 MusicA | Mainstage 显示 SAF Alpha，设置 MusicA / 1 tracks · 0 skipped |
| Alpha 原文件播放 | 播放 0:25，红色同目录封面、真实波形、FLAC 123kbps；media session PLAYING(3), pos=26739,error=null；歌词显示 Hello local lyrics / Second line |
| 设置再授权 MusicB | 两目录立即保存，2 tracks · 0 skipped |
| force-stop 后冷启动 | 两根与 2 首恢复，原队列仍存在 |
| 回后台推入 Gamma.flac 再回前台 | 不点刷新自动成为 3 tracks · 0 skipped |
| 临时移走测试 MusicB，手动刷新 | 原生 logcat E PsysonicLocalLibrary: SAF list failed / Java IllegalStateException: Directory is unavailable；界面两根保留并提示失败；恢复目录后刷新回 3 tracks · 0 skipped |
| 最终 release 加入 Tracks 路由修复后用同一签名更新 | 三曲均出现在默认 Tracks 列表，点 SAF Beta 正常播放；MP3 64kbps、0:06，media session PLAYING(3), pos=8628,error=null；已保存的 SAF grant 自动恢复 |

最终模拟器 APK SHA-256 `ea73ec357a91257629df1d3d7f36873d0d4a8d673d969ee3d59693729ce4312f`；截至交审未推 RC2。最终 APK 的改动相较通过完整引导/追加/重启/回前台验证的中间 APK，仅添加本地 Tracks 触控索引与测试/文档。Android ARM32、本轮 iOS 目标、真实手机硬件/外部云文档提供者以及车载未验证。

## 回归

- 全量 Rust host 2699 passed / 19 ignored；新增错误透传断言单跑通过。
- 最终前端 host 8695 passed，移动 287 passed；发行脚本 Mac Bash 3.2 既有三项 Flatpak SSH 测试失败（与之前已复现基线相同），不宣称整个 npm test 零失败。CSS、barrel、依赖、TS、生产前端构建通过；lint 0 errors/1 既有 warning。
- Kotlin UniversalRelease JVM 29 passed（新 JNI 精确静态签名测试 1），Android arm64 原生 release APK 构建、签名检查、DEX 门禁、安装均通过。能力文档检查 0 errors；证据路径数为建议性警告。
- 关键截图、原版 probe logcat、修复后 SAF 失败反例、测试结果与日志归档在 Mac：`/Volumes/新加盘/dot/工程收尾记录/2026-12-23-Psysonic-Android-Local-Fix/`。用户原工作区保持 personal，不推 main，等待审阅后再合主及 RC2 打包。

## 可重用模拟器

SDK: `/Volumes/新加盘/dot/android-sdk`，AVD: `/Volumes/新加盘/dot/android-avd`（Psysonic_API35），Gradle 缓存：`/Volumes/新加盘/dot/android-gradle-cache`。可复用上面 SDK/NDK、JDK 开发环境，不需要重复下载；测试结束停止 AVD，不移动已安装工具。
