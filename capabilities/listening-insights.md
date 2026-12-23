# 听歌统计与音乐网络账号

## Quick Read

- **id**: `listening-insights`
- **name**: 听歌统计与音乐网络账号

责任：播放统计与远端反馈。初始事实基线为 `99acd000`，现行规则已按本分支实现修订（见[索引](README.md)）。

## Current Rules

### STAT-01: 统计区分现有播放会话与服务器写入

合格收听会话落共享 play_session；原生本地曲目在同一事务更新计数/最近播放，按来源、曲目、起始时间去重；私密模式及最短收听条件沿用既有机制。Mainstage/Most Played 与统计读取 SQLite，本地曲目不提交服务器 now-playing 或 scrobble。

**Evidence**:
- 实现或配置：`src/features/playback/store/playListenSession.ts`
- 实现或配置：`src/features/playback/store/playbackReportSession.ts`
- 实现或配置：`src/lib/api/subsonicScrobble.ts`
- 测试入口（未执行）：`src/features/playback/store/playListenSession.test.ts`

### STAT-02: 收藏评分按来源

远端收藏评分沿服务器 API 和缓存同步机制；本地来源按 STAT-03 执行。显示遵循既有评分显示偏好。

**Evidence**:
- 实现或配置：`src/lib/api/subsonicStarRating.ts`
- 实现或配置：`src/lib/api/subsonicRatings.ts`
- 实现或配置：`src/features/playback/store/pendingStarSync.ts`
- 测试入口（未执行）：`src/lib/api/subsonicRatings.test.ts`

### STAT-03: 本地资产持久化

本地曲目、专辑、艺人按来源写独立收藏/评分，不触发远端同步。歌单资产归 PL-01。

**Evidence**:
- 实现：`src-tauri/crates/psysonic-library/src/local_source/preferences.rs`
- 实现：`src-tauri/crates/psysonic-library/src/repos/play_session/mod.rs`
- 测试：`src-tauri/crates/psysonic-library/src/repos/play_session/tests/local_counts.rs`
## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
