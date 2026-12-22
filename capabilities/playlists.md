# 歌单管理

## Quick Read

- **id**: `playlists`
- **name**: 歌单管理

责任：歌单与触控排序。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### PL-01: 服务器歌单

歌单浏览、创建与修改使用 Subsonic 歌单接口；没有原生目录专属 SQLite 歌单模型。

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

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
