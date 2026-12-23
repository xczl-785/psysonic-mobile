# 歌单管理

## Quick Read

- **id**: `playlists`
- **name**: 歌单管理

责任：歌单与触控排序。初始事实基线为 `99acd000`，现行规则已按本分支实现修订（见[索引](README.md)）。

## Current Rules

### PL-01: 服务器歌单

远端歌单继续走 Subsonic；原生目录来源的创建、浏览、增删、重排、重命名和删除走 SQLite 037 的 source-owned local_playlist/local_playlist_entry。每次变更核对来源与曲目归属；播放条目使用类型化目录曲目投影，包含收藏、评分和次数。

**Evidence**:
- 实现或配置：`src/lib/api/subsonicPlaylists.ts` — `createPlaylist`
- 实现或配置：`src/features/playlist/pages/Playlists.tsx`
- 测试入口（未执行）：`src/lib/api/subsonicPlaylists.test.ts`

### PL-02: 触控排序与选择

PlaylistDetail 保留触控重排专门模式及搜索表现，不能用桌面拖放替代触控。

**Evidence**:
- 实现或配置：`src/features/playlist/pages/PlaylistDetail.tsx` — `touchReorder`
- 实现或配置：`src/features/playlist/hooks/usePlaylistDnDReorder.ts`
- 测试入口（未执行）：`src/features/settings/components/PlaylistLayoutCustomizer.mobile.test.tsx`

### PL-03: M3U 文件导入导出

用户显式选择 M3U/M3U8，通过平台文件助手读入文本，仅匹配本来源已索引的唯一可识别相对路径或受授权路径；未匹配及有歧义项跳过并计数。导出根目录名加相对路径，移动端用既有 Documents/系统分享保存助手，不写或复制原始音频，不输出伪造绝对路径。

**Evidence**:
- 实现：`src-tauri/crates/psysonic-library/src/local_source/playlists.rs` — `import_m3u`、`export_m3u`
- 实现：`src/lib/api/localPlaylists.ts`、`src/lib/util/exportFile.ts`
- 测试：`src/lib/api/localPlaylists.mobile.test.ts`
## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
