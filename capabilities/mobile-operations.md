# 移动运行与构建验证

## Quick Read

- **id**: `mobile-operations`
- **name**: 移动运行与构建验证

责任：构建、测试、发布和生成工程。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### OPS-01: 平台配置与生成工程

Android minSdk 28、iOS minimum 15.0，两个平台 identifier dev.psysonic.player。生成工程须经过各自 patch-gen；不要编辑生成产物替代源文件。

**Evidence**:
- 实现或配置：`src-tauri/tauri.android.conf.json` — `minSdkVersion`
- 实现或配置：`src-tauri/tauri.ios.conf.json` — `minimumSystemVersion`
- 实现或配置：`src-tauri/android/patch-gen.mjs`
- 实现或配置：`src-tauri/ios/patch-gen.mjs`

### OPS-02: 验证区分共享前端和目标平台

npm test 包含手机 vitest 配置；Android/iOS workflow check 对相应 target 分别跑 dev/release cargo check；桌面 cargo test 无法覆盖 cfg(mobile)。

**Evidence**:
- 实现或配置：`package.json`
- 实现或配置：`vitest.mobile.config.ts`
- 实现或配置：`.github/workflows/android.yml`
- 实现或配置：`.github/workflows/ios.yml`

### OPS-03: 构建与发行

Android 可手工运行 APK check/build、Android lint；iOS 有 TestFlight 与诊断模式、iPad/iPhone simulator 截图 workflow。正式发布与临时验证分开。个人移动 Tag workflow 仅在 `mobile-v*` push 时按既有 Android APK 链路构建 debug-signed 测试 APK（独立 CI app ID，arm64/armv7）并上传对应 Pre-release；未配置签名的 iOS 不阻断。实际远端 Tag 构建及安装待交审合入后复验，不把配置存在当作已成功发布。

**Evidence**:
- 实现或配置：`MOBILE.md`
- 实现或配置：`.github/workflows/android-lint.yml`
- 实现或配置：`.github/workflows/ios-ipad-sim.yml`
- 实现或配置：`.github/workflows/personal-mobile-tag-build.yml`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
