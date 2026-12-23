# 任务板

目标：桌面 personal 已交付的本地曲库 Wave 1/2 与网易云式 UI 在 mobile personal 达成触控等价体验，继续支持既有远程模式。基线为 mobile `99acd000`、desktop `554962e4`。

| 阶段 | 状态 | 结果 / 继续条件 |
| --- | --- | --- |
| 文档与能力基线、技术调研 | 已验收并合入 personal b84295fd | [能力索引](../capabilities/README.md)、[架构](architecture/README.md)、[调研](workspace/desktop-personal-port-feasibility.md)；无业务代码改动 |
| 本地曲库 Wave 1（M1/M2） | 主机验收通过并合入 personal（真机/目标编译待补环境复验） | 详见 [Wave 1 验证](workspace/mobile-local-library-wave1.md)；审阅修正 iOS canonical root 路径 |
| 本地资产 Wave 2（M3/M4） | 主机验收通过并合入 personal 5b7476b9（设备复验待补） | [Wave 2 验证](workspace/mobile-local-library-wave2.md)；LC 已确认，Wave 2 交审分支已清理 |
| 网易云风 UI | LC 审阅通过并合入 personal（真机复验待补） | [UI 交审](workspace/mobile-netease-ui.md)；试跑 `mobile-v0.1.0-rc1` Android APK 打包与 Pre-release；不推 main |

| Android 本地曲库修复 | RC1 问题修复经 LC 放行并合入 personal（RC2 Android 真机本地曲库可用，曲目分页问题于后续布局批次修复） | [修复验证](workspace/android-local-library-fix.md)；试跑 `mobile-v0.1.0-rc2`，不推 main |

| 移动端网易云布局 Wave 1 + 2 | LC 放行合入 personal；Android RC3 待真机复验 | [移动布局交审报告](workspace/mobile-netease-layout.md)；含 50 首分页修复，评审截图已归档并从最终树移除；不推 main |

此板记录状态，不授予下一阶段代码实施权限。平台硬限制及建议待 LC 拍板。
