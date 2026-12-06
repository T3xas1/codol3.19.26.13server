# 319 大厅演示

一个独立的 Rust 本地大厅示例：连接、选择昵称、加入大厅、查看在线成员、离开。人数上限 16，成员状态只保存在内存中。

**这不是原版游戏服务端。** 它只监听本机 `127.0.0.1:31913`，使用自己的文本协议，仅支持自带的命令行客户端。不使用原版客户端、协议、账户数据、证书或补丁；昵称仅用于显示，不是账号或身份凭据。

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

## 验证

```powershell
cargo fmt --check
cargo test --offline
```

无第三方依赖。测试用临时回环端口，不占用演示端口。
