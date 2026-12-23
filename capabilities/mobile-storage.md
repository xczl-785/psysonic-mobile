# 本地存储、平台权限与备份

## Quick Read

- **id**: `mobile-storage`
- **name**: 本地存储、平台权限与备份

责任：文档选择、路径与迁移。初始事实基线为 `99acd000`，现行规则已按本分支实现修订（见[索引](README.md)）。

## Current Rules

### STOR-01: Android 文件选择与导出

content:// 通过 PsysonicFiles native stream 在应用目录复制；iOS 导出先在 Documents 创建再交系统 picker；这些是导入导出助手，不是持久目录引用。

**Evidence**:
- 实现或配置：`src-tauri/android/PsysonicFiles.kt` — `copyIn`
- 实现或配置：`src/lib/util/exportFile.ts` — `localCopyOfPicked`
- 实现或配置：`src-tauri/capabilities/mobile.json`

### STOR-02: 备份不包含设备本地记录

备份排除 large-storage 与 offline-only；手机限制大归档导入，避免全量读取导致内存压力。共享存储规则以 offline-and-portable-sync 为主。

**Evidence**:
- 实现或配置：`src/features/settings/utils/backupRegistry.ts` — `BACKUP_EXCLUSIONS`
- 实现或配置：`src/features/settings/utils/backup.ts`
- 测试入口（未执行）：`src/features/settings/utils/backup.test.ts`

### STOR-03: 权限边界

Android patch-gen 设置媒体前台服务等权限，本地曲库以独立 SAF 持久只读授权保存根目录 ID；Android release 保留供 Rust 以名称查找的 list/open 静态 JNI 接口，SAF 失败记录原生异常并返回错误而非空值；picker 取消与授权失败独立处理。iOS plist 打开 Documents 文件共享并声明 background audio，本地曲库另用 UIDocumentPicker folder/asCopy=false 保存书签；每次原件读取独立获取作用域，读完释放；校验相对项以解析过 /var 等系统别名的 canonical root 为边界。授权 locator 不进入播放 URL，仅通过原生读取句柄。非寻址项跳过，不复制原件。

**Evidence**:
- 实现或配置：`src-tauri/Info.ios.plist`
- 实现：`src-tauri/android/PsysonicLocalLibrary.kt`、`src-tauri/src/mobile_local.rs`
- 测试：`src-tauri/android/test/PsysonicLocalLibraryTest.kt`、`src-tauri/android/check-local-library-apk.sh`、`src/lib/util/mobileLocalFolderPicker.android.test.ts`
- 实现：`src-tauri/ios/widgets/App/LocalLibraryBridge.swift`
- 实现：`src-tauri/crates/psysonic-core/src/local_media.rs`

### STOR-04: 原始音频安全边界

本地扫描及移动追踪（LIB-03）只读原件；M3U 小文本单独使用导入导出助手（PL-03），不能复用为音频副本。目录移除只改变索引归属与派生缓存。

**Evidence**:
- 实现：`src-tauri/src/mobile_local.rs`
- 实现：`src-tauri/ios/widgets/App/LocalLibraryBridge.swift`
- 实现：`src-tauri/crates/psysonic-library/src/local_source/provider.rs`
## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
