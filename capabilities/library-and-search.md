# 曲库、聚合与搜索

## Quick Read

- **id**: `library-and-search`
- **name**: 曲库、聚合与搜索

责任：SQLite 索引、浏览和搜索。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### LIB-01: 共享曲库索引

SQLite 曲库 crate 管理同步、聚合、全文搜索与来源范围；迁移 035/036 增加本地源根目录、原件 locator、目录和伴随资源索引；沿用同一 SQLite，provider 枚举失败保留上次快照。

**Evidence**:
- 实现或配置：`src-tauri/crates/psysonic-library/src/lib.rs`
- 实现或配置：`src-tauri/crates/psysonic-library/src/store/migrations.rs` — `LIBRARY_DB_SCHEMA_VERSION`
- 实现或配置：`src-tauri/crates/psysonic-library/migrations/034_album_release_year.sql`

### LIB-02: 共享搜索与触控入口

触控 SearchHost 提供跨布局搜索入口，曲库本地查询使用索引；本地查询不等于导入用户磁盘。本地类型按真实索引目录树提供触控目录浏览，远端仍走既有文件夹契约。

**Evidence**:
- 实现或配置：`src/features/mobileShell/components/MobileSearchHost.tsx` — `MobileSearchHost`
- 实现或配置：`src/lib/library/liveSearchLocal.ts` — `LIVE_SEARCH_DEBOUNCE_LOCAL_MS`
- 实现或配置：`src/lib/library/advancedSearchLocal.ts`
- 测试入口（未执行）：`src/features/mobileShell/components/MobileSearchHost.mobile.test.tsx`

**Wave 1 Evidence**:
- 实现：`src-tauri/crates/psysonic-library/src/local_source/provider.rs`、`src/features/folderBrowser/utils/localFolderBrowser.ts`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
