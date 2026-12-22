# 听歌统计与音乐网络账号

## Quick Read

- **id**: `listening-insights`
- **name**: 听歌统计与音乐网络账号

责任：播放统计与远端反馈。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### STAT-01: 统计区分现有播放会话与服务器写入

已有播放报告/收听会话及服务器 scrobble，统计页存在；不等于支持独立本地来源的收藏评分或本地歌单。

**Evidence**:
- 实现或配置：`src/features/playback/store/playListenSession.ts`
- 实现或配置：`src/features/playback/store/playbackReportSession.ts`
- 实现或配置：`src/lib/api/subsonicScrobble.ts`
- 测试入口（未执行）：`src/features/playback/store/playListenSession.test.ts`

### STAT-02: 收藏评分使用服务器接口

既有本地离线缓存与 pending star 同步不是原生目录资产；收藏评分动作须沿既有来源和授权。

**Evidence**:
- 实现或配置：`src/lib/api/subsonicStarRating.ts`
- 实现或配置：`src/lib/api/subsonicRatings.ts`
- 实现或配置：`src/features/playback/store/pendingStarSync.ts`
- 测试入口（未执行）：`src/lib/api/subsonicRatings.test.ts`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
