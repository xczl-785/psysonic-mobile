# Psysonic Mobile 能力索引

初始事实基线：origin/personal `99acd0004c174582d81877089b9b99ccf66c6d1a`。Wave 1/2 受影响页已按当前分支源码更新；按行为责任查阅；仅记录已实现的机制，不将桌面 personal 的新增能力或移植建议视为本仓现状。源码、配置及测试优先，测试路径存在不代表执行通过。

| 能力 | 责任 |
| --- | --- |
| [音乐服务器连接](server-connections.md) | 配置、连接和来源身份 |
| [曲库、聚合与搜索](library-and-search.md) | SQLite 索引、浏览和搜索 |
| [离线、下载与便携同步](offline-and-portable-sync.md) | 服务器下载、缓存、设备文件 |
| [歌单管理](playlists.md) | 歌单与触控排序 |
| [播放会话、队列与媒体控制](playback-session.md) | 播放器会话、队列、恢复 |
| [音频处理、分析与曲间过渡](audio-processing.md) | 解码、波形、响度和过渡 |
| [推荐、混音与网络电台](discovery-and-radio.md) | Mainstage、混音、电台 |
| [共享听歌与分享](sharing.md) | Orbit 与服务器分享 |
| [歌词与跟唱](lyrics.md) | 歌词来源、缓存和移动显示 |
| [曲库图像与音频可视化](artwork-and-visualizer.md) | 封面缓存与可视化 |
| [主题与界面个性化](appearance.md) | 主题状态和触控布局 |
| [听歌统计与音乐网络账号](listening-insights.md) | 播放统计与远端反馈 |
| [触控壳层与移动导航](mobile-shell.md) | 手机、平板折叠窗口及触控交互 |
| [本地存储、平台权限与备份](mobile-storage.md) | 文档选择、路径与迁移 |
| [后台播放、系统媒体、车载与小组件](mobile-media-integrations.md) | 按平台原生媒体桥 |
| [移动运行与构建验证](mobile-operations.md) | 构建、测试、发布和生成工程 |

上游 [MOBILE.md](../MOBILE.md) 拥有同步规则、移动差异及构建地图；[README.md](../README.md) 与 [ORBIT.md](../ORBIT.md) 保留其原有职责。实际新增开发需更新唯一行为所有者及相邻消费者；索引只负责导航。[移植调研](../docs/workspace/desktop-personal-port-feasibility.md) 不属于当前能力。
