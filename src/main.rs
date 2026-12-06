use lobby319_demo::{serve_client, Lobby, ADDRESS};
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::{env, thread};

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let result = match args.as_slice() {
        [mode] if mode == "server" => run_server(),
        [mode, name] if mode == "join" => run_client(name),
        _ => {
            eprintln!("用法：lobby319-demo server | join <昵称>");
            std::process::exit(2);
        }
    };
    if let Err(err) = result {
        eprintln!("错误：{err}");
        std::process::exit(1);
    }
}

fn run_server() -> io::Result<()> {
    let listener = TcpListener::bind(ADDRESS)?;
    let lobby = Arc::new(Lobby::default());
    println!("大厅已启动：{ADDRESS}（仅本机）");
    for client in listener.incoming() {
        let stream = client?;
        let lobby = Arc::clone(&lobby);
        thread::spawn(move || {
            if let Err(err) = serve_client(stream, &lobby) {
                eprintln!("连接已关闭：{err}");
            }
        });
    }
    Ok(())
}

fn run_client(name: &str) -> io::Result<()> {
    if name.contains(['\r', '\n']) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "昵称不能换行"));
    }
    let mut stream = TcpStream::connect(ADDRESS)?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let response = request(&mut stream, &mut reader, &format!("JOIN {name}"))?;
    let Some(lobby) = response.strip_prefix("JOINED ") else {
        let message = match response.as_str() {
            "ERR INVALID_NAME" => "昵称须为 1–20 位英文字母、数字、下划线或连字符",
            "ERR NAME_TAKEN" => "昵称已被占用",
            "ERR LOBBY_FULL" => "大厅已满",
            _ => "服务端未确认加入",
        };
        return Err(io::Error::other(message));
    };
    println!("已进入：{lobby}");
    show_members(&mut stream, &mut reader)?;
    show_help();
    for line in io::stdin().lock().lines() {
        let line = line?;
        let mut words = line.split_whitespace();
        match (words.next(), words.next(), words.next()) {
            (None, None, None) => show_members(&mut stream, &mut reader)?,
            (Some("q"), None, None) => break,
            (Some("shop"), category, None) => {
                let category = category.unwrap_or("all");
                if matches!(category, "all" | "hot" | "new" | "pvp" | "pve") {
                    show_shop_reply(&request(
                        &mut stream,
                        &mut reader,
                        &format!("SHOP {category}"),
                    )?);
                } else {
                    println!("未知分类：可选 all、hot、new、pvp、pve。");
                }
            }
            (Some("buy"), Some(id), None) if id.len() <= 32 => {
                show_shop_reply(&request(&mut stream, &mut reader, &format!("BUY {id}"))?);
            }
            (Some("inventory"), None, None) => {
                show_shop_reply(&request(&mut stream, &mut reader, "INVENTORY")?);
            }
            (Some("balance"), None, None) => {
                show_shop_reply(&request(&mut stream, &mut reader, "BALANCE")?);
            }
            (Some("armory"), None, None) => {
                show_shop_reply(&request(&mut stream, &mut reader, "ARMORY")?);
            }
            (Some("open"), None, None) => {
                show_shop_reply(&request(&mut stream, &mut reader, "OPEN")?);
            }
            _ => show_help(),
        }
    }
    if request(&mut stream, &mut reader, "QUIT")? != "BYE" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "服务端未确认离开",
        ));
    }
    println!("已离开大厅。");
    Ok(())
}

fn show_help() {
    println!("回车：刷新成员 | shop [hot|new|pvp|pve]：商城 | buy <编号>：购买");
    println!("inventory：仓库 | balance：余额 | q：退出");
    println!("armory：预览军火基地奖励 | open：领取奖励");
}

fn show_shop_reply(response: &str) {
    if let Some(products) = response.strip_prefix("PRODUCTS ") {
        println!("商城商品（编号 / 分类 / 名称 / 价格）：");
        for product in products.split_whitespace() {
            println!("  {}", product.replace(':', " / "));
        }
    } else if let Some(receipt) = response.strip_prefix("BOUGHT ") {
        if let Some((id, balance)) = receipt.split_once(' ') {
            println!("已购买 {id}，剩余 {balance} 演示币。");
        }
    } else if let Some(preview) = response.strip_prefix("ARMORY ") {
        let mut fields = preview.split_whitespace();
        if let (Some(id), Some(name), Some(cost)) = (fields.next(), fields.next(), fields.next()) {
            println!("下一件奖励：{name}（{id}），领取需 {cost} 演示币。");
        }
    } else if let Some(reward) = response.strip_prefix("OPENED ") {
        let mut fields = reward.split_whitespace();
        if let (Some(id), Some(name), Some(balance)) = (fields.next(), fields.next(), fields.next())
        {
            println!("已领取 {name}（{id}），已入库，剩余 {balance} 演示币。");
        }
    } else if let Some(balance) = response.strip_prefix("BALANCE ") {
        println!("余额：{balance} 演示币");
    } else if let Some(items) = response.strip_prefix("INVENTORY ") {
        if items == "EMPTY" {
            println!("仓库为空。");
        } else {
            println!("仓库（编号:数量）：{items}");
        }
    } else {
        match response {
            "ERR INSUFFICIENT_FUNDS" => println!("余额不足，未扣款或发货。"),
            "ERR UNKNOWN_PRODUCT" => println!("商品不存在，未扣款或发货。"),
            "ERR INVENTORY_FULL" => println!("仓库已满，未扣款或发货。"),
            _ => println!("商城请求未成功。"),
        }
    }
}

fn request(stream: &mut TcpStream, reader: &mut impl BufRead, command: &str) -> io::Result<String> {
    writeln!(stream, "{command}")?;
    let mut response = String::new();
    if reader.read_line(&mut response)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "服务端关闭了连接",
        ));
    }
    response.truncate(response.trim_end_matches(['\r', '\n']).len());
    Ok(response)
}

fn show_members(stream: &mut TcpStream, reader: &mut impl BufRead) -> io::Result<()> {
    let response = request(stream, reader, "LIST")?;
    let Some(names) = response.strip_prefix("MEMBERS ") else {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "无效的成员列表"));
    };
    let names: Vec<_> = names.split_whitespace().collect();
    println!("在线成员（{}）：{}", names.len(), names.join("、"));
    Ok(())
}
