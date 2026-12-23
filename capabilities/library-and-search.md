# 曲库、聚合与搜索

## Quick Read

- **id**: `library-and-search`
- **name**: 曲库、聚合与搜索

责任：SQLite 索引、浏览和搜索。初始事实基线为 `99acd000`，现行规则已按本分支实现修订（见[索引](README.md)）。

## Current Rules

### LIB-01: 共享曲库索引

SQLite 曲库 crate 管理同步、聚合、全文搜索与来源范围；迁移 035/036 增加本地源根目录、原件 locator、目录和伴随资源索引；沿用同一 SQLite，provider 枚举失败保留上次快照。

**Evidence**:
- 实现或配置：`src-tauri/crates/psysonic-library/src/lib.rs`
- 实现或配置：`src-tauri/crates/psysonic-library/src/store/migrations.rs` — `LIBRARY_DB_SCHEMA_VERSION`
- 实现或配置：`src-tauri/crates/psysonic-library/migrations/035_local_library.sql`、`src-tauri/crates/psysonic-library/migrations/036_local_directory.sql`

### LIB-02: 共享搜索与触控入口

触控 SearchHost 提供跨布局搜索入口，曲库本地查询使用索引；本地查询不等于导入用户磁盘。本地类型按真实索引目录树提供触控目录浏览，远端仍走既有文件夹契约。触控 Tracks 含本地来源的选择范围分页读 SQLite 索引，不依赖下载缓存、不回退远端 HTTP；曲目仍以 50 条 cursor 分页，尾部触底观察元素保留有效布局盒，加载尽头才移除，避免触控空元素隐藏规则截断后续页面；远端单独范围保留原发现页及离线下载浏览。

**Evidence**:
- 实现或配置：`src/features/mobileShell/components/MobileSearchHost.tsx` — `MobileSearchHost`
- 实现或配置：`src/lib/library/liveSearchLocal.ts` — `LIVE_SEARCH_DEBOUNCE_LOCAL_MS`
- 测试入口（未执行）：`src/features/mobileShell/components/MobileSearchHost.mobile.test.tsx`
- 实现：`src/features/folderBrowser/utils/localFolderBrowser.ts`
- 实现：`src/features/search/pages/TracksTouchPage.tsx`、`src/features/search/hooks/useSongBrowseList.ts`
- 测试：`src/features/search/pages/TracksTouchPage.mobile.test.tsx`

### LIB-03: 手机差异扫描与身份

启动及 WebView 回到前台时非阻塞扫描配置的本地来源；保留手动刷新。原生取消令牌与前端代际防止旧任务覆盖最新请求；目录选择期间推迟该来源前台自动扫描，成功授权的追加目录先保存再扫描，失败仍可重试；移除目录仍与索引扫描事务绑定。没有常驻后台 watcher。已知 size/mtime 的未变音频可跳过读取；缺可信修订和手动刷新走完整内容 SHA-256，对同源且新旧完整快照都唯一匹配的移动保留 track id；重复内容不推断身份。目录失权、旧原件不可读或扫描被取代时保留既有快照与缓存；只刷受影响的专辑投影。旧 Wave1 记录尚无完整指纹，在首次成功读取之前不能凭路径猜测移动身份。

**Evidence**:
- 实现：`src/store/localSourceSession.ts` — `startLocalSourceForegroundRefresh`、`addLocalMusicDirectories`
- 测试：`src/store/localSourceSession.mobile.test.ts`、`src/features/settings/components/LocalMusicDirectories.mobile.test.tsx`
- 实现：`src-tauri/crates/psysonic-library/src/local_source/provider.rs`、`src-tauri/crates/psysonic-library/src/local_source/ingest.rs`
- 测试：`src-tauri/crates/psysonic-library/src/local_source/tests.rs` — `provider_delta_preserves_unique_move_assets_and_rejects_cancelled_or_failed_snapshot`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
