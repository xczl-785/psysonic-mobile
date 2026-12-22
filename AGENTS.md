# Psysonic Mobile fork：工程入口

本仓为 Psysonic 的 iOS / Android 客户端个人 fork，面向自用，保留既有 Subsonic/Navidrome 模式。个人开发从 `origin/personal` 开始，在独立任务分支验证后依授权合入 personal；`main` 是上游同步分支，**禁止推送功能、修复、文档至 main**。上游 [MOBILE.md](MOBILE.md) 的代码隔离与同步规则仍适用，但它的上游发布分支权限/流程不替代本 fork 的交付规则。不得无意向任何上游 remote 推送。

## 要查什么

| 内容 | 入口 |
| --- | --- |
| 当前行为与证据 | [能力索引](capabilities/README.md) |
| 文档职责与维护 | [文档入口](docs/README.md) |
| 当前事项、决策、门禁 | [任务板](docs/task-board.md) |
| 共享层、触控层、原生层边界 | [架构](docs/architecture/README.md) |
| 未实施调研 | [工作区文档](docs/workspace/README.md) |
| 暂缓与重开条件 | [延期](docs/deferred/README.md) |
| 历史与证据 | [历史](docs/history/README.md) |

当前行为权威：**实现与测试 → capabilities → docs**。用 capability-docs 维护实际变化，不写未来规划到能力。执行前依共用 [AGENTS.md](https://github.com/xczl-785/antigravity-config/blob/5a6a248cf100b0fca194bc4086bc7de99901e952/AGENTS.md) 及场景对应标准。保持共享 business store / IPC 与不同平台 UI/桥接隔离；一处 gate、独立 touch 组件，16 种语言，详见 MOBILE.md。

## 构建/验证

- Node >=24.15；`npm ci`，`npm test`（含手机配置及辅助脚本），`npm run test:mobile`，`npx tsc --noEmit -p .`、`npm run lint`、`npm run dep:check`、`npm run build`。按工作范围选择；文档只做证据/链接/差异核验。
- Rust host：`cd src-tauri && cargo test --workspace --all-targets`；移动 target 编译不能以 host 测试代替。
- Android：SDK/NDK/CMake Ninja/JDK17；`npx tauri android init` 后 `node src-tauri/android/patch-gen.mjs`，`CARGO_PROFILE_DEV_OPT_LEVEL=3 CARGO_PROFILE_DEV_DEBUG=line-tables-only npx tauri android build --ci --apk --target aarch64`。iOS：Mac/Xcode、Rust iOS target，`npx tauri ios init` 后 `node src-tauri/ios/patch-gen.mjs`，按 MOBILE.md 与 CI 配置完成调试构建；不使用发行签名/上传作为验证。两端共享 touch 修改须覆盖两端 `check`（workflow dispatch 明确 --ref 个人任务分支）。
- 证据区别：源码核对、测试、目标编译、模拟器、真机各自独立。原文件/缓存与用户数据不混用；不提交生成工程或临时产物。先检查远端及工作区，保留用户改动。
