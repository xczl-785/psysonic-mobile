# 共享听歌与分享

## Quick Read

- **id**: `sharing`
- **name**: 共享听歌与分享

责任：Orbit 与服务器分享。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### SHARE-01: Orbit 复用房间服务

触控有 Orbit hub、加入/创建房间和账户 sheet，原协议与权限以 ORBIT 为准，不推定所有离线状态均可使用。

**Evidence**:
- 实现或配置：`ORBIT.md`
- 实现或配置：`src/features/mobileShell/pages/MobileOrbitHub.tsx`
- 实现或配置：`src/features/mobileShell/components/MobileOrbitJoinSheet.tsx`
- 测试入口（未执行）：`src/features/mobileShell/components/MobileOrbitRoom.test.tsx`

### SHARE-02: 分享能力按来源判断

歌曲分享与接收沿既有服务器可用性/路由判定，不是文件授权或传输协议。

**Evidence**:
- 实现或配置：`src/features/share/shareAvailability.ts`
- 实现或配置：`src/features/share/shareServerResolution.ts`
- 实现或配置：`src/features/share/outboundShare.ts`
- 测试入口（未执行）：`src/features/share/shareAvailability.test.ts`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
