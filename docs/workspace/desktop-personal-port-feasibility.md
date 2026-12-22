# 桌面 personal 能力移植至 Psysonic Mobile：阶段一技术调研

## 结论及边界

**当前默认路径未达成。** mobile personal 仍需 Subsonic 服务器配置才能进入主界面，断网模式是服务器已下载缓存，不是任意文件夹。实际源码门禁：`src/features/auth/pages/Login.tsx` 使用 ping → addServer → setLoggedIn；`src/app/RequireAuth.tsx` 要求 isLoggedIn、activeServerId、非空 servers；`src/store/authStoreTypes.ts` 的 ServerProfile 仍必填 url/username/password，无 kind；`src/features/offline/utils/offlineBrowseMode.ts` 将不可达/离线映射到 local-bytes-only。不能仅增加按钮或在配置填假 URL。

两端均可实现用户选取授权位置、无服务器本地浏览及播放，**前提是授权仍有效且内容实际在设备可读、可 seek**。Android SAF 与 iOS 文件夹书签能避免默认永久复制造成双份音乐；不能承诺任意云端文件在断网可读、iOS 后台/强杀持续监听、Android 任意目录权限、Android Auto/CarPlay 无条件兼容。本阶段只读源码和配置、对比固定 Git 树、运行 3 项构建辅助测试及文档检查；无业务改动、未运行 app、未做真机/模拟器/目标编译。

### 基线与复用量：按文件 blob 精确比较（不是工程工期或可无损移植比例）

- mobile origin/personal：`99acd0004c174582d81877089b9b99ccf66c6d1a`；mobile origin/main 同提交，保持不动。
- desktop origin/personal：`554962e449364f46071982585d8a7a7fc277f5e0`。
- desktop 源文件 `src/`：3775 个，mobile 有同相对路径 3732 个，完整 blob 相同 3103 个；library crate 325/313/266；audio crate 128/127/96；Rust app src 88/82/67（总数/同路径/完全相同）。mobileShell 在 desktop 对比树不存在。
- 使用 `git ls-tree -r <sha>` 对照 path/blob；desktop 每一段目标差异限于 src/、src-tauri/，统计“既有文件”只取两端阶段均存在的路径：

| desktop 区段 | 改动文件 | 新增且 mobile 不存在 | 既有改动 | mobile 与 desktop 改前 blob 相同 |
| --- | ---: | ---: | ---: | ---: |
| 6f6fcee9..25b4d448（Wave 1） | 113 | 23 | 90 | 55 |
| 25b4d448..6e2da04f（Wave 2） | 78 | 7 | 71 | 27 |
| 6e2da04f..554962e4（UI） | 97 | 14 | 83 | 52 |

重复文件按阶段计。UI 52 个改前相同也可能牵涉 mobile 专用上层流程；其余需三向审阅；新增文件不能以“不冲突”替代编译。建议以 desktop 阶段提交及改动意图为单位移植，不全仓覆盖、不重放 Windows 脚本。mobile 上游同步以 MOBILE.md 为准。

## 1. 共享代码复用与同步

| 子系统 | desktop 依据 (554962e4) | mobile 实情 (99acd000) | 迁移方式与耦合 |
| --- | --- | --- | --- |
| 来源身份及 IPC | `authStoreTypes.ts`、`local_library.rs`、`lib/server` | 既有 mintedServerProfileIds 与 URL key（`authStoreRehydrate.ts`、`analysisTrackRef.ts`），无 kind | 直接复用 kind/local-UUID 稳定 namespace 与守卫思想；按两端 command registry/Tauri 生成绑定适配。保留旧 subsonic 缺省及不混入远端列表/路由探测/headers/scrobble/queue sync。 |
| SQLite | library migrations 035 local_library、036 local_directory、037 local_playlists；`local_source/{ingest,directory,preferences,playlists}.rs` | migration 末尾 034_album_release_year。共享 rusqlite bundled 及 scope/query/FTS | 优先移植表与事务、查询/DTO、个人资产、play sessions 和指纹关联算法；先从路径字段剥离 provider locator；迁移编号当前无碰撞，但执行前重查（上游同步后可能变化）。不能 fork 第二套 DB。 |
| 扫描与封面 | `local_source/scan.rs`（read_dir/metadata/digest/lofty），`artwork.rs`（相邻文件），`local_watcher.rs`（PathBuf/notify） | 已有共享 audio lofty/symphonia；未有本地扫描/watcher | 复用元数据解析、批量投影、文件名 fallback、去重/刷新事务；替换 dirs/metadata/read/open 层；不可直接将 content URI 转 PathBuf 或沿桌面 watcher。 |
| 播放/分析/歌词 | audio `native_local_input.rs`、`local_cover.rs`、`playTrackAction.ts`、`useLyrics.ts`、`resolvePlaybackUrl.ts` | `play_input.rs` File::open、preload PathBuf、分析 file_dispatch，已有 psysonic-local:// 和原件 provenance；mobile car/背景有附加路径 | 共享 resolver/原件身份、混合队列、分析和歌词优先级；新能力是贯穿 normal/preload/preview/analysis 的授权读取 source，不是 URI 字符串替换。 |
| 个人资产 | `local_source/preferences.rs/playlists.rs`、`local_playlists.rs`，共享 TS 评分收藏/歌单/统计适配 | 现有 favorites、rating、server plays，触控歌单拖放；server writes 与缓存同步参与 | 复用 SQL 原子变更、次数/时间和 API 分流；以 local source key + track id 归属；触控 right-click/long-press/ring 等入口检查，不向外发送本地 ID。M3U 路径语义适配系统 picker/实际 locator。 |
| 多源与启动 | `subsonicNetworkGuard.ts`、`libraryBrowseScope.ts`、startup reconcile | 有网络探测、sync queue、idle play queue pull，前台恢复补送 owed plays；离线模式不同 | 不以一键离线伪装 local。核对活动源、每首歌归属、端点、封面、歌词、缓存清理、启动队列拉取、前台补送、Album/Artist/Playlist actions；涉及 mobile 专有 car/cast/widget 新消费方。 |

安全/生命周期遗漏：目录从设置移除仅移除注册和派生索引、封面；绝不进入 mediaDir 或 offline/hot cache delete 路径。移动受授权根不可读（云未下载、provider 离线、权限丢失）不等于文件已删除：扫描有 complete/partial/error 状态，只有完整可读快照才能确认缺失。标签读取/哈希需后台限并发，取消 token、代际提交，目录变更时旧扫描不可覆盖；app 生命周期恢复触发，不能堵塞播放器。原件路径应由 native 管理，React 只持有不透明 root/track id，权限持久化不能作为可跨设备导入的备份配置。

## 2. 文件访问与增量感知

| | Android（最低 28） | iOS（最低 15） |
| --- | --- | --- |
| 默认入口 | ACTION_OPEN_DOCUMENT_TREE 选目录并持久化 **只读** URI grant（takePersistableUriPermission），遍历 DocumentsContract children/ContentResolver；多个根分别持久化。不用 MANAGE_EXTERNAL_STORAGE。 | UIDocumentPickerViewController(.folder, asCopy:false) 选目录（iOS 13 起）；保存 bookmark data，恢复 scoped URL；每次读/枚举 start/stopAccessing 成对，必要时 NSFileCoordinator 协调访问。 |
| 不复制 | 普通 DocumentsProvider 提供可 seek descriptor 时直接读原件；content:// 是 opaque locator，不可拼 OS 路径。MediaStore.Audio 可提供整机媒体发现，Android 13+ READ_MEDIA_AUDIO / 旧版权限分支；其集合不等价于用户选定目录，不作为默认初始方案。 | On My iPhone / 用户选定 Files provider 的本地可读文件无须复制到 app；容器内路径需存相对地址，外部 URL 需书签重新解析，不能只保存绝对路径。iCloud/第三方 Files 可返回尚未下载文件。 |
| 持久化 | grant 可能被撤销，移动/删除后原 URI 不保证有效；Android 11+ 不允许选内置/可靠 SD 根、Download 根、Android/data、obb。根状态独立标记失权，重新授权不自动清除个人资产。 | bookmark 可能 stale、授权被撤销或提供者变动；解析失败/失权须重新选目录，不清除资产。App 不能任意扫描其他沙盒、Apple Music/DRM 曲库；外部 provider 不保证离线、可 seek、唯一稳定资源 ID。 |
| 自动感知 | 选定 provider 可能提供 ContentObserver 通知，MediaStore 可观察变化；不是所有 SAF tree 全量 watch，生命周期不保证通知，前台/启动差异扫描＋手动刷新为可靠兜底。有本地路径才适用 FileObserver。 | app 前台可试用文件协调/NSFilePresenter 事件，外部 File Provider 事件语义不统一；启动/回前台差异扫描＋手动刷新作确定性路径。后台 audio 是播放而非常驻扫描权限；BGTaskScheduler 是系统择时而非持续进程。 |
| 移动追踪 | URI/documentId 或元数据候选后，用完整内容指纹确认独一匹配，权限不可读/重复文件时不归并。 | resource identifier/bookmark 只能辅助；同一来源完整指纹唯一匹配时保留身份。文件提供者迁移或多轮复制→删除不能保证。 |

平台硬限制（官方资料）：[Android SAF 文档/持久授权及目录限制](https://developer.android.com/training/data-storage/shared/documents-files)、[Android MediaStore 媒体访问](https://developer.android.com/training/data-storage/shared/media)、[Apple 提供目录访问](https://developer.apple.com/documentation/uikit/providing-access-to-directories)、[Apple UIDocumentPicker](https://developer.apple.com/documentation/uikit/uidocumentpickerviewcontroller)、[Apple 后台执行策略](https://developer.apple.com/documentation/backgroundtasks/choosing-background-strategies-for-your-app)。此次查询为 API 资料核对，不是 provider 真机实测。

现状证据：Android `src-tauri/android/PsysonicFiles.kt` 仅对 selected content URI 做 native copyIn/out，`src/lib/util/exportFile.ts` 对 content:// 用 app cache copy；不能沿用它把整库复制进来。iOS Files 分享已在 Info.ios.plist，尚无外部目录书签管理；`rebaseLocalPlaybackPaths.ts` 只重定位默认缓存，不能恢复外部权限。Tauri mobile.json 有普通 file/dialog permission，但不等于 OS 授权。M3U import 可沿 picker 小文件复制/解析，导出 Documents→offerExportFile；跨来源绝对路径、Android URI 与 iOS bookmark 均不具天然可移植性。建议匹配本地已授权根相对项/可识别 URI，无法匹配安全跳过；不生成虚假可跨机路径。

**需要 LC 确认（实施前）**：默认仍坚持原文件不复制。对于真正非 seekable provider、尚未本地化云文件，选 A（推荐）：提示该单曲暂不可读/需在 Files 下载，移至可读目录后刷新，不承诺播放；选 B：用户允许时仅建立按需、应用自管、可删除的临时 seekable 副本（不是静默整库导入，原文件不动）。iOS/Android 后台观察不是硬性验收；建议共同验收“启动、回前台自动差异扫描，运行前台有事件尽快更新，手动兜底”，不要求系统禁止的强杀/无限时后台即时监听。是否扩展 MediaStore 全库浏览待确有需求，不需要为选目录先申全盘权限。

## 3. 音频、背景与系统集成

纠正结构假设：并非普通 Android 播放全由 Kotlin 或 iOS 全由 Swift 播。 `src-tauri/src/lib.rs` 先配置 Android context 与 iOS audio_session/中断/scene，普通播放走共享 Rust audio engine。Android Kotlin `PsysonicMediaService.kt`/`PsysonicMedia.kt` 负责前台媒体服务和控制，`PsysonicCarPlayer.kt` 则提供 app 未开时 Android Auto 的独立 ExoPlayer；iOS `audio_session.rs` / CarPlay 与 souvlaki media integration 桥接共享引擎；Swift 主体是 Widget extension。

- Android 建议 Rust/JNI 或受控 native 插件按 track id 取得 ContentResolver openFileDescriptor("r")，保留/移交 fd 及 seek/read 生命周期；非 seekable FD 必须判断，不用 /proc/self/fd 假装长期路径，不能整个音频穿 JS。分析与 scanner、seek/preview/preload 共用同一授权获取边界但独立读句柄。
- iOS 建议 URL 书签解析→维持 access scope 覆盖整个 read/seek/play/preload/analysis→释放；必要时 file coordination。权限读到 track end 才释放，不随 React 切页停止。音频采用现有 decode/cpal 输出，先在本地可 seek 普通文件验证；不重写播放器。
- 已有 `psysonic-local://` 假定 PathBuf：`play_input.rs::open_local_file_input` File::open、`preload_commands.rs` 解析、`analysis_dispatch/file_dispatch.rs` 另开文件、`commands.rs` 检查 local_original_verified。desktop 新 native_local_input 仍为注册路径解析。需统一 authorized media source/input factory，源键/文件 revision 做分析 provenance，内容变更或失权应失效。现有 Waveform、LUFS、AutoDJ 可共享分析/queue 与输出，是否可行取决于 descriptor/URL seek 及 native 编译，不能承诺全部格式。原文件失败无远端回退，选择 skip/重授权；混合队列远端仍原路径。
- 背景与锁屏：保持 Android MediaService 和 iOS audio session 生命周期/蓝牙中断、route 恢复；前台 UI freeze 时不依赖持续 JS 访问权限。Android Auto `androidAutoSnapshot.ts::snapshotTrack` 对 psysonic-local 生成 server stream fallback，Kotlin `uriFor` 尝试 File.exists 后回服务器；本地 source 必须持久 snapshot 可读 locator、无 stream，冷启原生 ContentResolver/ExoPlayer 独立验，handover 同一队列 ID，禁止双重播放记录。Android Cast 若 receiver 无法访问本地 URI，保持动作隐藏/静默不可用，不启动临时公网服务。CarPlay `useCarPlayBridge.ts`、`carplayContent.ts` 与 Rust scene 共享队列/目录，检查无网络/系统冷启动读权限及有效 entitlement（需真机）。锁屏封面通过 app 派生图片缓存，不发送 content URI 作为远程封面。widgets/voice snapshot 不能泄露授权 locator/token，也不虚构网络流。

## 4. 网易云式 UI 触控等价方案

- desktop `src/lib/themes`、`themeStore.ts`、`src/styles/themes/netease.css`、startup palette 的红白/炭黑变量可复用；mobile 的 mocha/latte、系统日夜跟随与已有主题 migration 需谨慎兼容（默认仅新配置采用 netease，已有用户偏好不强刷，待 LC 确认）。手机系统栏颜色/状态栏/安全区测试分别走 androidSystemBars 与 iOS；16 语言不丢。
- 不强行复制 sidebar：窄屏 Home/Library/Playlists + Search/Settings 的真实入口做简洁 tab 与库列表，按本地/远端能力决定 Orbit 等。现有 `mobileTabs.ts` 根路由含 Orbit，`MobileTabBar`、`MobileTopBar` 与 `MobileLibraryHub` 才是应调整的位置；中屏/宽屏仍复用 sidebar，但在 mobile 分支保持自定义设置与断网路由。推荐用相同视图数据、避免全量统计假值（未加载页就省略）。精简不删除功能；设计方案先确认。
- 队列：`MobileQueueSheet` / `ShellQueue` 已有 sheet/drawer，保留滑动、握柄重排/ring/undo 和 back；wide 当前有列，按批准设计适配浮层，不修改 desktop AppShell 的队列列。手机不要复制桌面软件音量条和三段播放器，用 mini-player/Touch full player 保留硬件音量/EQ/拖进度。
- 黑胶页：desktop FullscreenPlayerVinyl 核心旋转/唱臂/封面与 FsLyricsApple 同步组件可复用或提共享小组件；mobile `MobilePlayer.tsx` / LyricsPane 当前 classic 默认字号，应在 mobileShell 增加单独布局：竖屏上下/可滑切、横屏与宽屏左右，使用相同 playback store、手势导航及 seek。点击歌词跳转，播放/暂停联动，低性能/减少动态效果降低动画；无歌词保留真实控制。Android cast 或车机 EQ、歌词来源同原契约，不模拟额外播放；不能靠桌面 fullscreen route 注入触控。
- 核心曲目、收藏、专辑/歌单详情：沿现有 touch twins（如 PlaylistDetail touchReorder）改视觉；数据沿 Wave 1/2，先确认来源隐藏与真值，窄屏不横滚，safe-area/方向/字体与长按选中均验。MOBILE.md 强调 one gate then separate file，保留 desktop 分支不变。

## 5. 构建与验证：本机实查，不是编译成功宣称

Mac Node 26.0.0/npm 11.12.1、JDK17 17.0.18、Xcode 26.4 (17E192)、iOS 26.4 device & simulator SDK 存在；`rustup target list --installed` 仅 aarch64/x86_64 apple-darwin 以及 x86_64-pc-windows-gnu，不含 android/ios。隔离 worktree 无 node_modules/target。未见 ANDROID_HOME、ANDROID_SDK_ROOT、ANDROID_NDK_HOME、adb 或标准 ~/Library/Android/sdk，不能断言无其他目录配置；当前未证明可编 Android。首次沙箱 simctl list 出现 CoreSimulator 连接失败；经授权重复只读查询成功但 devices 列表为空，未启动/装机。无真机、Android head unit、CarPlay entitlement/签名实测。

本轮执行：`node --test src-tauri/ios/extension-version.test.mjs` 3/3 通过（extension build-number helper，非 iOS 构建）。不跑全量 cargo/npm 以避免对无代码改动的文档任务制造无意义构建；不把已查测试当通过。

后续平台门禁：
1. Shared host cargo、Web TypeScript/build、普通与 mobile Vitest、source-specific isolation tests；用 fixture 模拟 permission revoked/partial/provider non-seekable/network off，覆盖真实入口路由而非仅 SQL。
2. Android 装 SDK/NDK 和 Rust target（CI android.yml check 已有 dev/release target）；native Kotlin patch + debug APK 真机测试 Android 9 与 Android 11+/13+ 存储权限以及旧/新系统、蓝牙、锁屏、进程重启/目录授权丢失、Android Auto DHU/冷启动、混合队列；模拟器可验证 UI 但 provider/实机媒体链不能替代。
3. iOS 装 Rust aarch64-apple-ios 和 simulator target、可用 simulator runtime/device；`ios.yml` check 只验证 Rust target；`ios-ipad-sim.yml` 与 patch-gen 验证 Swift/布局，真机测试 Files 本地/iCloud offline、bookmark 复用和容器更新、AVAudioSession 中断、锁屏、CarPlay（需相应设备/授权）、iPad 横竖和 split view。未授权 TestFlight/发行操作。
4. 两平台条件完全相同的本地 fixture（无服务器、断网）校验首启授权→浏览→原件播放/seek→波形歌词/AutoDJ→重启→新增移除→清缓存并比原件 SHA256；服务端另测多源与混合队列；针对 UI 三个宽度/系统日夜对照截图/交互。验证前固定各 commit，明确 provider 类型与是否复制、授权及网络条件。

## 建议顺序（未授权，不开工）

- **Wave 1 / M1**：第一步双端最小 native 文件授权、seek/关闭/重启 capability proof（不是独立临时产品页），以一等来源身份/SQLite shared backend，从真实登录入口复用现有曲库并播放，先验证失权、权限重新获取、清理不伤文件。**M2** 接通正常/预载/分析文件 reader、歌词与目录树，确认系统媒体与车载能否冷启，不能的先记录具体缺口并隔离入口，不用假的 fallback。
- **Wave 2 / M3**：共享 SQL 资产/统计/歌单，与 touch 操作入口、M3U picker 对接。**M4**：启动/回前台差异扫描和 provider best-effort 通知、完整指纹唯一匹配、两源并存、原生媒体系统入口和冷启动；需要在可控真机上通过再称完整体验。
- **UI 两波**：先共享主题 token 和 touch 壳/导航/队列，后黑胶歌词与核心页面统一；手机、平板及折叠屏布局分别验收。数据层保持唯一，避免 UI 先造假数据。可在本地能力独立验收完后线性推进，未获方案批准前不实施。

以上无业务实现；下一步 LC 确定非 seekable/provider 离线与后台同步验收降级、触控默认导航/新旧主题策略和设备验证资源即可进入 Wave 1。主线同步独立保留。
