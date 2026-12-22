# 音乐服务器连接

## Quick Read

- **id**: `server-connections`
- **name**: 音乐服务器连接

责任：配置、连接和来源身份。当前事实基线为 `99acd000`（见[索引](README.md)）。

## Current Rules

### SERVER-01: 服务器或本地来源进入主界面

Login 通过服务器连接收集地址、账号与口令；RequireAuth 检查已登录、活动配置及非空服务器列表。ServerProfile 支持 kind=local；本地首次登录使用系统目录选择，无需服务地址、账号与口令；来源键 local-UUID 稳定，与远端地址隔离。

**Evidence**:
- 实现或配置：`src/features/auth/pages/Login.tsx` — `Login`
- 实现或配置：`src/app/RequireAuth.tsx` — `RequireAuth`
- 实现或配置：`src/store/authStoreTypes.ts` — `ServerProfile`
- 测试入口（未执行）：`src/features/auth/pages/Login.mobile.test.tsx`

### SERVER-02: 地址与曲库范围分离

活动配置不等于条目实际归属。索引键使用主地址，备地址不改变索引；合并浏览和配置 ID 的恢复各走已有解析层。

**Evidence**:
- 实现或配置：`src/store/authStoreTypes.ts` — `ServerProfile`
- 实现或配置：`src/lib/library/libraryBrowseScope.ts` — `deriveLibraryBrowseScope`
- 实现或配置：`src/features/playback/store/analysisTrackRef.ts`
- 测试入口（未执行）：`src/store/authStoreRehydrate.test.ts`

### SERVER-03: 端点与离线守卫

网络可达性和 Subsonic 请求由网络守卫决定；本地来源不发 Subsonic 请求；远端专属入口按来源收口。触控端返回前台唤起欠交播放补送。

**Evidence**:
- 实现或配置：`src/lib/network/subsonicNetworkGuard.ts` — `shouldAttemptSubsonicForServer`
- 实现或配置：`src/lib/server/serverEndpoint.ts` — `ensureConnectUrlResolved`
- 实现或配置：`src/features/mobileShell/utils/owedPlaysOnReturn.ts`

**Wave 1 Evidence**:
- 实现：`src/store/localSourceSession.ts`、`src/lib/util/mobileLocalFolderPicker.ts`；测试：`src/store/localSourceSession.test.ts`

## 核验边界

源码、配置和列明测试入口核对；除另有明确执行记录外，未运行目标设备或这些测试，不把平台支持等同于真机验收。
