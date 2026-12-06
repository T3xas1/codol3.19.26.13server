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
    println!("按回车刷新成员，输入 q 后回车退出。");
    for line in io::stdin().lock().lines() {
        match line?.trim() {
            "" => show_members(&mut stream, &mut reader)?,
            "q" => break,
            _ => println!("按回车刷新成员，输入 q 后回车退出。"),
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
