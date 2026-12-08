# 319 服务端

一个独立的 Rust 本地大厅示例：连接、选择昵称、加入大厅、查看在线成员、离开。人数上限 16，成员状态只保存在内存中。

**这不是原版游戏服务端。** 它只监听本机 `127.0.0.1:31913`，使用自己的文本协议，仅支持自带的命令行客户端。不使用原版客户端、协议、账户数据、证书或补丁；昵称仅用于显示，不是账号或身份凭据。
# CODOL 计划服务端

`codol-platform` 是当前的 Rust 服务端。它负责项目账号、玩家数据、大厅、房间和对局调度；每局游戏由独立的原生 worker 执行。要安装和启动游戏，请看[玩家启动器](https://gitea.codolai.win:2096/codol-dev/codol_launcher/src/branch/main/README.md)；要运行或开发平台，从下面的入口开始。

**当前只推进 Build 1649370，离线对局重点是人机 PVP。** 1604220 专项、双版本混配均已暂停；PVE、LAN 建房/加入、公网 P2P 和中继不是本阶段的验收条件。[当前阶段](docs/BUILD1604220_IMPLEMENTATION_PLAN.md#current-build-stage)说明做什么，[功能成果与缺口](docs/FEATURE_PROGRESS.md)说明哪些能力已有验证。服务启动或地图就绪，不等于玩家已经能打完并结算一局。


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
