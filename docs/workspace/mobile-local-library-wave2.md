# 手机本地曲库 Wave 2：个人资产与增量同步

基线 mobile personal `fffbd97c`（Wave 1 审阅修正 /var→/private/var 已合主机验收分支）、desktop personal `554962e4`。此波只交审 M3+M4，不合 personal，不动 main，不启动 UI 改版。

## 实际结构审核

| 既有耦合或阻断 | 落点 |
| --- | --- |
| 原生曲库拥有索引但收藏评分曾随远端权限被隐藏；本地歌单不能走 Subsonic | SQLite 037，local source + entity id 事务所有权，typed playlist projection，共享现有 touch 重排和编辑，启用本地歌单 Tab/统计入口并保持远端专属 Orbit/分享收起 |
| 手机 M3U 不具跨设备绝对路径；Android picker 返回 content URI，iOS 系统出口是 Documents 后分享 | 复用现有 `localCopyOfPicked`/`offerExportFile`，仅 M3U 文本临时入缓存（读完清临时副本），索引唯一匹配，根名/相对路径导出，不复制原始音频 |
| 旧刷新全量重写专辑并在失权时错误清除全部分析 revision | 共享 provider 增量读取/原子发布，失败不清缓存；仅改动 track 和受影响 album scope 投影；自动扫描无可见变化时不刷新，手动刷新重新确认派生资源 |
| Android/iOS provider 不支持可靠常驻 watcher / 大量原件 IO | App 启动与可见性恢复触发，native token 取消/前端代际检查。可用 mtime/size 跳过不变音频；缺修订时以完整 SHA-256 处理，旧 Wave1 未产生完整 digest 的文件第一次扫描需读取。常驻 watcher 不承诺 |
| 同内容复制、跨来源同 ID、车载快照以 album id 去重 | 只在完整可读新旧快照唯一完整指纹匹配且旧 locator 已消失时迁移 track id；同内容复制/歧义不迁移。混合队列、车载封面与小组件引用使用源所有权。Android Auto 独立冷启含原生本地曲目的队列继续拒绝，不制造网络 fallback |
| 播放报告与返前台欠交队列耦合 | 本地有效会话更新次数和时间，和远端反馈分流；回前台只补送已有远端待交项目 |

## 平台边界与设备复验

- Android 本机目录、SAF 持久授权、iOS Files 目录书签：在全新无服务器配置下播放并收藏/评级、建歌单/重排、M3U 导入匹配和跳过计数、导出与重启；添加/修改/删除/同源重命名后返回前台，检查原件 SHA-256 与原曲目资产，权限撤销后重试。平台文件提供者可能在 open 时联网，自身限制见 Wave 1。
- 正常 provider 报告可靠 size/mtime 时自动快速比较；未知 mtime 需实际读字节确认，较大曲库耗时与电量未真机测。反常 provider 报告不变的正 mtime 和不变大小时自动不保证识别同尺寸修改，手动刷新重新哈希。若旧未生成 SHA-256 的 Wave1 曲目在首次成功扫描前已移动，不能猜测同一身份。跨扫描复制后删、不唯一指纹均不强行迁移。即时前台外变更监听不是此波目标。
- 同屏 local 与远端、混合队列逐曲核对播放/封面/歌词/资产归属、锁屏与前台/冷启车载、小组件。Android Auto 的独立冷启原生授权读取仍不承诺；需真机核验 Apple/Android 系统服务及文件提供者。
- 当前验证以 Mac host 自动化、iOS target Rust/Swift 检查、Android JNI 签名主机检查为主，非手机真正运行。不得宣称手机真机验收或外部实服已测。

## 验证记录（Mac，2026-12-23）

| 核验 | 结果与条件 |
| --- | --- |
| Rust workspace/all-targets | 2,699 通过、19 既有忽略、0 失败；新增 SQLite 文件重启后歌单/收藏评分/收听次数与目录授权 provider 差异/移动/取消反例定向 8 项通过 |
| 前端 npm test | 主机 1,122 文件 / 8,686 项通过；touch 94 文件 / 270 项通过。发行脚本 57/60；3 项 Flatpak SSH 仅 Mac Bash 3.2 空数组 nounset `processed[@]: unbound variable`，Wave 1 未改基线已同样复现，相关脚本无改动。CSS/barrel 单独补跑通过 |
| 最后触控入口及车载/小组件定向 | 52 项通过；最终 M3U 文件助手与自动启动/回前台模拟入口 2/2 通过；系统文件选择器、原生 provider 与远端接口使用夹具，不是手机真机 |
| TypeScript、lint、依赖检查及生产构建 | 通过；lint 一项既有 Fast Refresh 警告，无错误，依赖无新增违规，能力文档检查 0 错误与两条既有证据引用长度提示 |
| 目标检查 | iOS arm64 Rust `cargo check --target aarch64-apple-ios --lib`、实际 Swift 源及桥接头 iOS 15 typecheck 通过；Android JNI 0.22.4 主机签名探针通过（Tao context stub） |
| 未验证 | Android SDK/NDK/Kotlin/APK、iOS App 链接/签名、双端模拟器与真机真实目录权限、背景播放、车载、系统小组件与外部实服，及超大目录/提供者耗时电量；不把主机测试等同于这些体验 |

真实音频夹具为合成 WAV；完整内容摘要与实际 rename 后的 bytes 一致，复制歧义不迁移；文件实际由 fixture provider 打开，原件无写入。M3U 导入使用受控选择器、原件不存在的行按跳过计数，导出只返回相对路径文本。
