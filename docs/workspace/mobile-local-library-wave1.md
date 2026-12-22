# 本地曲库 Wave 1：设计落点、核验与交审边界

基线：mobile `b84295fd` / desktop `554962e4`。本次只交审 M1+M2，后续本地个人资产、自动增量扫描、跨目录身份追踪和 UI 重塑不在授权范围。

## 结构审核及落点

| 风险 / 默认路径阻断点 | 实现落点 |
| --- | --- |
| 登录及曲库索引以服务器身份与 URL 为中心；直接给 content URI 会触发端点探测及远端写入 | `ServerProfile.kind`、minted local-UUID、共享 `local_library_refresh` IPC、来源守卫、RequireAuth 原路径；手机首次本地模式进入 /library |
| 现有缓存文件路径与原件不可混用；磁盘路径假设无法消费 Android SAF、iOS 书签授权 | SQLite 035/036：独立 root/track/resource locator；JS 播放只见 `psysonic-library-local://` 来源/曲目键；原生 `LocalProvider` / `AuthorizedReader` 拥有只读 FD 和释放回调；正常播放、预载、gapless、seekable preview、设备恢复、分析接入既有 Rust 引擎 |
| Provider 失权或枚举不完整不能当删除 | 先枚举/解析再事务发布，目录枚举失败保留上次索引；此前已入库曲目现在无法打开则本轮整体保留旧索引；新不可读曲目跳过且计数。手动成功刷新反映新增/修改/删除，清理索引不写原件。Wave 1 不安装 watcher |
| Android SAF 逐项 DocumentFile 查询会放大 IPC；iOS React 生命周期短于读取 | Kotlin 每个目录 DocumentsContract 投影查询；FD 只读并校验 seek；Swift folder picker `asCopy:false`、书签恢复、每次 scoped access 与读句柄联动释放。原文件不经 JS 桥，不做持久复制；预载/分析的有限 RAM 缓冲继承共享引擎 |
| 前台播放与 Android Auto 冷启 ExoPlayer 是不同路径 | Android Auto snapshot 本地源无 network stream fallback，整个含不支持本地曲目的冷启播放组不落入独立播放器，避免队列索引位移；原有远端下载 fallback 保留。系统媒体封面仅派生缓存图 |
| 本地原件标签可能不完整，封面、LRC 路径不是网络地址 | lofty 解析后写共享曲库索引，缺标签文件名兜底；内嵌封面及 cover/folder/front、同名 LRC；本地歌词优先，在线源按用户设置，断网不请求。源修订变化清理旧波形/响度缓存，成功扫描清理派生封面 bucket |

## 主机与平台验证

自动化使用合成音频、fixture provider、mock 系统选择器，不能替代手机真实目录授权、WebView/音频输出、系统服务或车机实测。测试明细及最后提交核验见下。

- 已实际执行：Mac Rust 主机全 workspace/all-targets；前端全量与 mobile 配置、TypeScript、lint、依赖检查、生产构建；iOS arm64 Rust target check、Swift 目录桥 typecheck；Android JNI 0.22 调用签名通过独立主机契约探针（不是 Android 目标编译）。
- 定向：不可寻址 pipe 释放租约，授权 provider 拒绝与部分不可读目录保留旧索引、移除索引后 WAV 字节不变；源键与远端隔离；首启本地 Login 与目录选择 stub；本地封面路由、歌词、目录树；Android Auto snapshot 拒绝虚构网络流。
- 未实测：Android SDK/NDK 目标编译及 Kotlin APK；iOS app 链接、签名、安装；两系统模拟器/真机、锁屏/蓝牙、Auto/CarPlay 冷启、小组件、外部实服。不得把主机通过当成已完成默认手机真机链路。

## 硬限制与复验顺序

1. Android 选系统本地音乐目录，拒绝 `MANAGE_EXTERNAL_STORAGE`，首次持久授权后断网重启直接读取原件、拖动进度；撤销授权/改 provider 时索引保留，用户手动重新授权恢复，原件 SHA-256 不变。验证 SAF 已知 partial 标记、无法 seek 的 provider、重复目录选择及大曲库性能。第三方文件 provider 可能在 open 时自行联网或物化云文件，Android 没有跨 provider 的统一本地可用性判据；已知 partial 拒绝，应用不主动复制整库。iOS iCloud 对已知未下载项拒绝打开，但其他 provider 的物化行为同样需真机反例验证。
2. iOS 选 Files 的本机目录（非 Copy），确认 app 重启后 security-scoped bookmark 恢复，扫描、播放、预载、分析结束各自释放作用域。权限、书签失效、睡眠/中断、第三方 Files provider 的读句柄行为须实机。
3. 本地浏览与搜索、专辑及触控目录，播放/拖动/波形/本地歌词、重启队列恢复、删除/失权及手动刷新、清缓存；无服务器/账号且禁网。然后远端模式回归。Wave 1 对此前已索引条目不可读采取整轮保守回退；若某个剩余根目录失权，移除另一目录的扫描也可能等待该根重新授权或一起移除。
4. 手机已运行时系统媒体播放/暂停/切歌与锁屏封面；车机 runtime 和冷启分别复验。此阶段不要求 Android Auto 独立冷启读取授权本地文件，不允许服务器 stream fallback；CarPlay、Widget 不宣称真机已验。平台后台常驻监听留给后续 Wave 2 的启动/回前台方案。

## 交审批次实测汇总（Mac，2026-12-23）

| 验证 | 结果及适用条件 |
| --- | --- |
| Rust `cargo +1.99.1 test --workspace --all-targets --no-fail-fast` | 2696 通过、19 忽略；最后源缓存收尾后补跑受影响 app 侧 1 项通过及 iOS arm64 编译 |
| `npm test` | 主机 Vitest 1122 文件/8667 项通过；同命令内 touch 92 文件/268 项通过。发行脚本 57/60；3 个 Flatpak SSH 测试仅 Mac 自带 Bash 3.2 空数组 nounset `processed[@]: unbound variable` 失败，基线 b84295fd 的四个未改文件在隔离副本重放完全相同 6/9、3 失败。不是全命令全绿；未修改发行脚本。随后单跑 CSS 导入图、barrel 检查成功 |
| `npm run test:mobile`、TS/lint/dep/build | 移动源隔离、登录、目录入口、车载断开 fallback 均覆盖。触控全量复跑及静态门禁见最终交付日志；前端全量通过在末次触控 header 收尾之前 |
| iOS | `cargo +1.99.1 check --target aarch64-apple-ios --lib` 最后源缓存收尾后通过；`xcrun --sdk iphoneos swiftc -typecheck -target arm64-apple-ios15.0` 使用实际桥接头，通过。不等同 App 链接/真机运行 |
| Android | 主机用同版 jni 0.22.4 检查实际 JNI 签名（Tao context stub），通过。未安装 SDK/NDK，未编译 Kotlin、Android target 或 APK。不等同真实系统授权或播放 |

重复相同根目录 UUID 会被合并；跨不同 provider 授权、嵌套不同根目录的物理同文件身份不做跨 provider 推断（Wave 2 多源时需复验）。原始授权只存原生侧；根目录 ID 持久化在来源配置不是跨设备可搬运的访问授权。
