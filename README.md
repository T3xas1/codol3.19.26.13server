# 319 服务端

一个独立的 Rust 本地大厅示例：连接、选择昵称、加入大厅、查看在线成员、离开。人数上限 16，成员状态只保存在内存中。

**这不是原版游戏服务端。** 它只监听本机 `127.0.0.1:31913`，使用自己的文本协议，仅支持自带的命令行客户端。不使用原版客户端、协议、账户数据、证书或补丁；昵称仅用于显示，不是账号或身份凭据。
# CODOL 计划服务端

`codol-platform` 是当前的 Rust 服务端。它负责项目账号、玩家数据、大厅、房间和对局调度；每局游戏由独立的原生 worker 执行。要安装和启动游戏，请看[玩家启动器](https://gitea.codolai.win:2096/codol-dev/codol_launcher/src/branch/main/README.md)；要运行或开发平台，从下面的入口开始。

**当前只推进 Build 1649370，离线对局重点是人机 PVP。** 1604220 专项、双版本混配均已暂停；PVE、LAN 建房/加入、公网 P2P 和中继不是本阶段的验收条件。[当前阶段](docs/BUILD1604220_IMPLEMENTATION_PLAN.md#current-build-stage)说明做什么，[功能成果与缺口](docs/FEATURE_PROGRESS.md)说明哪些能力已有验证。服务启动或地图就绪，不等于玩家已经能打完并结算一局。

**按需阅读：** [运行平台](#start) · [部署与玩家包](#targets) · [产品路线](#modes) · [对局与验收](#match) · [开发联调](#development)

<a id="start"></a>

## 运行当前平台


| 我想做什么              | 从哪里开始                                                                                                                                                                                                                                                                                                                          |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 在 Windows 启动独立服务 | 按[Windows 服务端说明](docs/WINDOWS_SERVER.md)从[运行配置模板](config/server-run.example.json)准备本机配置、独立数据目录和匹配的服务端包，再双击 [Start-Server.cmd](Start-Server.cmd)。看到「服务已就绪」后再连接启动器；按 **Q** 或 **Enter** 正常停止。模板中的 `native1604220` 是可选兼容配置，不是 1649370 离线玩家的启动步骤。 |
| 从源码验证账号 API      | 按[源码快速开始](docs/QUICKSTART.md)准备 Rust、锁定依赖和专用测试库；构建 `codol-platform`，先用该程序的 `migrate` 子命令初始化数据库，再按说明启动平台。此流程不启动原游戏。                                                                                                                                                       |
| 在玩家包中运行离线服务  | 由启动器管理随包的预构建平台与 worker，原版客户端经本机原生 Auth/LSG 接入。玩家不需要先开独立服务端窗口，也不需要安装 PostgreSQL。见[本地平台组件](docs/LOCAL_PLATFORM_COMPONENT.md)和[离线实施计划](docs/OFFLINE_LOCAL_SERVER_PLAN.md)。                                                                                           |

<a id="targets"></a>

## 同一套后端，两种交付目标


| 目标               | 存储与职责                                                                                                                                                                                                                                              |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **服务器部署包**   | 按所选配置组装平台、协议和对局服务。远端平台及服务器部署继续支持 PostgreSQL，也可按配置使用 SQLite；参见[数据库选择与迁移](docs/DATABASES.md)和[部署规则](docs/operations/DEPLOYMENT.md)。                                                              |
| **玩家包内置平台** | 使用独立的本地身份和 SQLite 存档，不编入或携带 PostgreSQL 驱动。目标是保留适用于单机的玩家能力，包括档案、配装、购买、成长与对局结算；不把管理、支付等远端职责带进玩家包。保留范围与验收缺口见[离线玩家能力合同](docs/OFFLINE_PLAYER_CAPABILITIES.md)。 |

两种目标不是两个 Build，也不各自维护一套业务。修改共享表、事务、错误处理或结算时，需要同时考虑 SQLite 和 PostgreSQL 消费者，见[数据库双后端合同](docs/contracts/DATABASE_CONTRACT.md)。

<a id="modes"></a>

## 产品路线：谁主持对局，谁负责结算？

长期目标是让一个启动器、一套平台业务承载不同模式，而不是给离线、联网或不同 Build 各写一套账号与结算。以下是设计边界；[功能成果与缺口](docs/FEATURE_PROGRESS.md)按实际消费者记录完成度。


| 模式                 | 对局与数据归属                                                                         | 阶段与边界                                                                                                                                                            |
| -------------------- | -------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 离线人机 PVP         | 本机平台管理本地身份和 SQLite，原生 worker 承载 AI 对局                                | 当前重点。保留库存、配装、钱包、商城、经验与挑战，使用离线价格和奖励；同一存档应能结算、再开和重登，不接支付，不覆盖线上资产。见[离线经济](docs/OFFLINE_ECONOMY.md)。 |
| 可信服务器联网       | 所选远端平台管理账号、房间和对局分配；可信 worker 上报比赛事实，平台核算并持久保存奖励 | 保留独立服务器部署，完整联网服务端不随玩家包分发；账号 API 通、原生接入成功与完整对局分别验收。                                                                       |
| 局域网（后续）       | 房主运行内置平台与 worker，加入方连接房主，不共享数据库文件                            | 设计上不依赖中央平台，也不进入线上经济；不是本期离线交付前置。                                                                                                        |
| 公网玩家托管（长期） | 中央平台管理身份、匹配与准入，玩家主机只运行获分配的 worker                            | 优先直连，失败才走有认证和限额的中继；玩家托管结果单独标识，不进入正式排名、经济及高价值奖励。见[托管与信任边界](docs/ARCHITECTURE.md#player-hosted-p2p)。            |

双版本的长期设计是共用玩家数据、房间和业务，只有已证实的协议或资源差异才单独适配，混配资格要实测。当前仍只推进 1649370；1604220 的历史成果保留，但不会在本阶段结束后自动恢复。正式玩家交付以**原版零补丁＋原生 Auth/LSG**为目标，不把恢复镜像上的联调结论记作原版通过。见[双版本计划](docs/BUILD1604220_IMPLEMENTATION_PLAN.md#dual-build-plan)与[产品和发行架构](docs/ARCHITECTURE.md#product-modes)。

<a id="match"></a>

## 一场对局怎样才算走完？

1. **入场前：** 平台验证身份，记录房间成员、地图、模式及准备状态，再为本局分配 worker。worker 报告地图就绪不等于玩家已入场或出生。
2. **局内到终局：** worker 执行玩法并报告比赛事实；平台核对对局、分配、参与者和结果来源。以可信服为例，同一比赛、同一结果重试应返回原收据；不同结果不能覆盖旧记录或再次发奖。
3. **返回与恢复：** 正常终局应让玩家回到原游戏大厅并能再开，不是直接关闭客户端。取消、断开、worker 异常和平台重启另走恢复流程；只回收所属实例，持久存档和待处理结果不随临时目录删除。完整约定见[房间、分配与结果生命周期](docs/ARCHITECTURE.md#match-lifecycle)。

**已有验证举例：** 在固定的恢复版 1649370 组合中，WAR、DM、DOM 和 SD 等模式已有结果或原报告回房记录；另有 WAR 在 Nuked → Cargo → Nuked 三次入场、离图并回收 worker 的样本。它们分别证明对应模式或地图切换，不是所有地图、Bot 行为、奖励或原版正式包整局通过。查进度应按问题进入[启动与大厅](docs/features/launch-and-lobby.md)、[玩家服务](docs/features/player-services.md)、[房间与运行时](docs/features/rooms-and-runtime.md)、[PVP](docs/features/pvp.md)、[训练与靶场](docs/features/training.md)或[PVE](docs/features/pve.md)。

<a id="development"></a>

## 开发与排障索引


| 要查什么                                          | 对应文档                                                                                           |
| ------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| 平台、协议、启动器和 worker 各自负责什么          | [共同架构](docs/ARCHITECTURE.md) · [平台 API 与配置](docs/FOUNDATION.md)                          |
| worker 在哪里写日志、保存结果，异常退出后如何恢复 | [Worker 运行目录与归档合同](docs/WORKER_DIRECTORY_CONTRACT.md)                                     |
| 已验证的功能、仍缺的环节和历史测试范围            | [功能成果与缺口](docs/FEATURE_PROGRESS.md) · [技术交付与开发状态](docs/DEVELOPMENT_STATUS.md)     |
| 原生构建输入、名称与 ID/SKU 映射、协议研究        | [开发资料索引](docs/DEVELOPMENT_INPUTS.md) · [1649370 快照研究](docs/NATIVE_SNAPSHOT_RESEARCH.md) |

本仓与启动器各自维护 Cargo workspace 和锁文件；开发平台不需要相邻的启动器源码，跨仓联调时显式指定对方产物。首次贡献先读[仓库规则](AGENTS.md)、[规则索引](docs/RULES_INDEX.md)和[环境说明](docs/ENVIRONMENT.md)；若存在，也要读取本机的 `rules/local/AGENTS.md`。

### 从源码走最短的验证路径

- **只改业务规则：** 从[平台业务库](crates/platform-core)及其定向测试开始。按[快速开始](docs/QUICKSTART.md)通过仓库包装器运行 `cargo test --locked -p codol-platform-core`。只在依赖已缓存时加 `--offline`；不需要商业客户端、Qt 或启动整个平台。
- **改账号或持久化：** [平台程序](apps/codol-platform)读取进程环境，不会自动加载 `.env`。用[配置模板](config/platform.env.example)和独立测试库验证迁移、登录及重启；共享迁移还要核对[SQLite](crates/storage-sqlite)和[PostgreSQL](crates/storage-postgres)两侧，而不是在单侧跑通就结束。
- **联动启动器：** [基础连通性检查](tools/smoke_foundation.ps1)接收 `-BinaryDirectory`，可用 `-LauncherBinary` 指定另一仓已构建的 CLI；[账号与数据库验证](tools/verify_identity.ps1)可配专用 PostgreSQL 验证真实重启。未提供 CLI 不算启动器已验证。这两个入口不替代原游戏入场、自然终局或恢复验收。

后续工作从[服务端任务引导](docs/SERVER_TASK.md)、[启动器任务引导](https://gitea.codolai.win:2096/codol-dev/codol_launcher/src/branch/main/docs/LAUNCHER_TASK.md)进入，不按历史机器路径或某个固定测试包决定当前任务。

## 历史入口：`codol-server` 与旧 Compose

`cargo run -p codol-server` 运行的是早期独立认证服务，**不会启动 `codol-platform`**。[旧 Compose 模板](deploy/compose/README.md)及其 `CODOL_LEGACY_*` 配置用于复核该服务，不是新平台部署示例。查旧协议或双版本设计时可参阅[长期建设计划](docs/BUILD1604220_IMPLEMENTATION_PLAN.md)；这些记录不改变当前 Build 范围。

## 参与与许可

本项目面向非商业研究、学习与交流，不提供商业客户端或受保护游戏资源下载，也不代表原游戏官方。参见[项目说明](docs/PROJECT.md)、[余火社区](https://gitea.codolai.win:2096/ember-forge/codol-ember)、[贡献指南](CONTRIBUTING.md)和[安全问题报告](SECURITY.md)。

**项目可独立授权的原创内容采用[非商业研究交流许可](LICENSE)：禁止商业使用、倒卖及直接或间接盈利。第三方及此前有效许可保留，适用范围以许可全文和[第三方通知](THIRD_PARTY_NOTICES.md)为准。


## 在 Windows 上运行

需要 Rust 1.83 或更新版本和 Windows Rust 工具链对应的链接器。在项目根目录打开三个终端：

```powershell
cargo run --offline -- server
```

在另外两个终端分别运行：

```powershell
cargo run --offline -- join Alpha
cargo run --offline -- join Bravo
```

每条 `join` 命令应在独立的终端执行。在客户端按回车可刷新在线名单，输入 `q` 并回车离开；在服务端按 `Ctrl+C` 停止。昵称允许 1–20 个英文字母、数字、下划线或连字符，同名不能同时加入。

## 商城与仓库

在加入后的客户端终端中逐行输入：

```text
shop hot
shop new
buy badge
balance
inventory
```

`shop` 查看全部商品，也可以指定 `hot`（热卖）、`new`（新品）、`pvp` 或 `pve`。`buy badge` 花费 25 演示币，余额从 100 降为 75，仓库增加一枚徽章。余额不足或商品不存在时，不扣款、不发货。

商品是合成示例，演示币没有真实价值。每条连接独立持有余额与仓库，断开后即清空；用相同昵称重新加入也不会恢复。此功能不修复原版游戏商城，也不连接原版客户端。

## 军火基地

在已加入大厅的客户端终端中逐行输入：

```text
armory
open
inventory
balance
armory
```

`armory` 免费预览下一件奖励，`open` 花费 20 演示币领取并立即入库。全新连接的首件奖励是铜色纪念章，领取后剩余 80 演示币，接着轮到演习三角旗、星空挂饰，然后从头循环。预览不会改变顺序；余额不足时不扣款、不发奖，也不会跳过当前奖励。

军火基地和商城共用当前连接的演示币和仓库。奖品为合成示例，顺序固定，不涉及随机抽奖或真钱；断线后余额、仓库和奖励进度都会重置。

## 验证

```powershell
cargo fmt --check
cargo test --offline
```

无第三方依赖。测试用临时回环端口，不占用演示端口。
