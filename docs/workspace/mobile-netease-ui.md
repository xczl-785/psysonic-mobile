# 手机网易云双主题 UI：独立交审

基线 mobile personal `5b7476b9`（Wave 2 已验收、合入；main `99acd000` 保持不动），desktop personal `554962e4`。分支 `feat/mobile-netease-ui` 仅供审阅，未合入 personal。不重做本地曲库和播放业务。

## 落点与边界

- 移植桌面实际双主题 ID、语义令牌和启动色板，仅新增移动 UI CSS；继续以原宽度规则 <600 / 600–1023 / ≥1024 切换布局，保留安全区域、真实 Tab、队列与 EQ sheet、歌词 sheet 和原有手势。
- 新安装默认系统跟随；v4 migration 旧配置缺字段时以旧默认补足，不替用户改已选主题或调度。已安装/社区主题选择仍可用；手机系统跟随不依赖 tao 0.37.2 iOS `window.theme()`（实际恒 Light），而使用系统媒体查询，系统栏同步不反向改 OS 主题。启动 HTML 预检也按移动构建标志与持久状态确定色板，避免首次闪错颜色。
- iOS native status appearance 只对锁定 tao root VC 增加其继承的公开 `preferredStatusBarStyle` 方法，未改 UIKit 全局/窗口 interface style、控制器布局或音频；目标类型检查不等同真实设备。
- 全屏播放器双主题按真实播放状态暂停/启动独立唱片旋转，唱臂随播放状态、减少动态效果停转；既有 lyrics sheet/seek 与原件播放不改。
- 独立 `.github/workflows/personal-mobile-tag-build.yml` 仅 `mobile-v*` push tag 触发，复用 upstream `android.yml` APK 链路，构建只读、发布 job contents:write，输出 debug-signed arm64/armv7 独立 app ID APK 至 GitHub Pre-release。不需要 Apple 签名；不承诺 iOS 包。Debug key 由 runner 提供，跨 runner 签名兼容及 Play Protect 需实测，不承诺原位覆盖安装。仅在 UI 审阅合 personal 后按授权推测试 Tag，当前未推 Tag、未触发远端打包。
- 使用已合入 Wave 2 的来源和触控入口；纯本地 4 Tab，远端按原逻辑显 Orbit。

## 验证记录

| 核验 | Mac 宿主结果 / 条件 |
| --- | --- |
| Rust workspace/all-targets | 2,699 passed，19 既有忽略，0 failed；Rust 1.99.1，真实 host |
| 前端 npm test（全量） | 最终复跑主机 1,123 文件 / 8,692 项通过；触控 97 文件 / 276 项通过。发行脚本 57/60，仍为 Wave 1/2 已验证的 3 条 Mac Bash 3.2 Flatpak SSH 空数组 nounset 基线失败；源未改 |
| 定向与最终改动 | 核心 68 + 8 项、补充系统栏/预检/主题商店 25 + 7 项、EQ / visualizer 的 theme revision 等定向 62 项、系统栏同 ID CSS 修订 13 项通过；有测试重复，不相加作总数。原生服务由 mock/主机探针验证 |
| 类型、lint、依赖与生产构建 | TypeScript、lint 0 错/1 既有警告、依赖无新增违规、CSS import 与 barrel 检查、触控移动生产构建（PSY_MOBILE_SHELL=1）通过；built CSS 中双主题、vinyl、reduced-motion、启动 mobile marker 均存在 |
| 能力文档、工作流 | capability-docs 0 error / 2 既有提示；工作流 YAML 解析、Tag pattern、只读构建/写 release 权限验证，download-artifact v7 tag 存在；未执行 Actions/Tag |
| 目标检查 | iOS arm64 Rust cargo check、Swift iOS 15 实际源及桥接头 typecheck（SDK 26.4）均过；Android JNI 0.22.4 主机探针过，Tao context stub，Wave 2 JNI 源不变 |
| 未验证 | 本机无 Android SDK/NDK/adb，iOS SDK 存在但无 simulator runtime/device；Android Kotlin/目标/APK、iOS 链接/签名、双端实际视觉/触控、系统栏和低动态偏好实际行为、车载/Widget/外部实服均待真机复验；未做 Tag 远端试跑。 |

## 设备验收建议

从空白配置启动（系统浅色与深色各一次），切系统主题不重启；显式选择旧主题及新主题后再次切换系统并确认已选偏好。依次观察手机窄屏、平板中等、宽屏与全屏横向的导航/队列/EQ/本地曲库；播放实际本地曲目并确认黑胶转停、歌词时间轴跳转、减少动态效果与系统栏明暗。预览为色板示意，不宣称设备截图已通过。
