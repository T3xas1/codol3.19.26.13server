use lobby319_demo::{serve_client, Lobby, LOBBY_NAME};
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

struct Client(BufReader<TcpStream>);

impl Client {
    fn connect(address: SocketAddr) -> Self {
        let stream = TcpStream::connect(address).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        Self(BufReader::new(stream))
    }

    fn send(&mut self, command: &str) {
        writeln!(self.0.get_mut(), "{command}").unwrap();
    }

    fn ask(&mut self, command: &str) -> String {
        self.send(command);
        let mut line = String::new();
        assert_ne!(self.0.read_line(&mut line).unwrap(), 0);
        line.trim_end_matches(['\r', '\n']).to_owned()
    }
}

fn server(connections: usize) -> (SocketAddr, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        let lobby = Arc::new(Lobby::default());
        let mut workers = Vec::new();
        for stream in listener.incoming().take(connections) {
            let stream = stream.unwrap();
            let lobby = Arc::clone(&lobby);
            workers.push(thread::spawn(move || serve_client(stream, &lobby).unwrap()));
        }
        for worker in workers {
            worker.join().unwrap();
        }
    });
    (address, handle)
}

#[test]
fn two_members_join_list_and_leave() {
    let (address, server) = server(2);
    let mut alpha = Client::connect(address);
    assert_eq!(alpha.ask("JOIN Alpha"), format!("JOINED {LOBBY_NAME}"));
    assert_eq!(alpha.ask("LIST"), "MEMBERS Alpha");
    let mut bravo = Client::connect(address);
    assert_eq!(bravo.ask("JOIN Bravo"), format!("JOINED {LOBBY_NAME}"));
    assert_eq!(alpha.ask("LIST"), "MEMBERS Alpha Bravo");
    assert_eq!(bravo.ask("LIST"), "MEMBERS Alpha Bravo");
    assert_eq!(bravo.ask("QUIT"), "BYE");
    assert_eq!(alpha.ask("LIST"), "MEMBERS Alpha");
    assert_eq!(alpha.ask("QUIT"), "BYE");
    server.join().unwrap();
}

#[test]
fn rejects_invalid_duplicate_and_out_of_order_commands() {
    let (address, server) = server(5);
    let mut alpha = Client::connect(address);
    assert_eq!(alpha.ask("JOIN Alpha"), format!("JOINED {LOBBY_NAME}"));
    assert_eq!(alpha.ask("HELLO"), "ERR UNKNOWN_COMMAND");
    assert_eq!(
        Client::connect(address).ask("JOIN bad name"),
        "ERR INVALID_NAME"
    );
    assert_eq!(Client::connect(address).ask("JOIN Alpha"), "ERR NAME_TAKEN");
    assert_eq!(Client::connect(address).ask("LIST"), "ERR JOIN_REQUIRED");
    assert_eq!(alpha.ask("QUIT"), "BYE");
    let mut next_alpha = Client::connect(address);
    assert_eq!(next_alpha.ask("JOIN Alpha"), format!("JOINED {LOBBY_NAME}"));
    assert_eq!(next_alpha.ask("QUIT"), "BYE");
    server.join().unwrap();
}

#[test]
fn shop_categories_filter_without_affecting_lobby() {
    let (address, server) = server(2);
    assert_eq!(
        Client::connect(address).ask("SHOP all"),
        "ERR JOIN_REQUIRED"
    );
    let mut client = Client::connect(address);
    assert_eq!(client.ask("JOIN Alpha"), format!("JOINED {LOBBY_NAME}"));
    let all = client.ask("SHOP all");
    assert_eq!(all.split_whitespace().count(), 5);
    for (category, product) in [
        ("hot", "badge:hot:星形徽章:25"),
        ("new", "banner:new:风帆旗帜:40"),
        ("pvp", "marker:pvp:蓝队标记:60"),
        ("pve", "lamp:pve:营地灯牌:80"),
    ] {
        assert!(all.split_whitespace().any(|item| item == product));
        assert_eq!(
            client.ask(&format!("SHOP {category}")),
            format!("PRODUCTS {product}")
        );
    }
    assert_eq!(client.ask("SHOP unknown"), "ERR INVALID_CATEGORY");
    assert_eq!(client.ask("LIST"), "MEMBERS Alpha");
    assert_eq!(client.ask("QUIT"), "BYE");
    server.join().unwrap();
}

#[test]
fn purchase_is_atomic_and_inventory_belongs_to_connection() {
    let (address, server) = server(3);
    let mut alpha = Client::connect(address);
    assert_eq!(alpha.ask("JOIN Alpha"), format!("JOINED {LOBBY_NAME}"));
    assert_eq!(alpha.ask("BALANCE"), "BALANCE 100");
    assert_eq!(alpha.ask("INVENTORY"), "INVENTORY EMPTY");
    assert_eq!(alpha.ask("BUY badge"), "BOUGHT badge 75");
    assert_eq!(alpha.ask("BUY badge"), "BOUGHT badge 50");
    assert_eq!(alpha.ask("INVENTORY"), "INVENTORY badge:2");
    assert_eq!(alpha.ask("BUY lamp"), "ERR INSUFFICIENT_FUNDS");
    assert_eq!(alpha.ask("BUY missing"), "ERR UNKNOWN_PRODUCT");
    assert_eq!(alpha.ask("BALANCE"), "BALANCE 50");
    assert_eq!(alpha.ask("INVENTORY"), "INVENTORY badge:2");

    let mut bravo = Client::connect(address);
    assert_eq!(bravo.ask("JOIN Bravo"), format!("JOINED {LOBBY_NAME}"));
    assert_eq!(bravo.ask("BALANCE"), "BALANCE 100");
    assert_eq!(bravo.ask("INVENTORY"), "INVENTORY EMPTY");
    assert_eq!(bravo.ask("QUIT"), "BYE");
    assert_eq!(alpha.ask("QUIT"), "BYE");
    let mut alpha = Client::connect(address);
    assert_eq!(alpha.ask("JOIN Alpha"), format!("JOINED {LOBBY_NAME}"));
    assert_eq!(alpha.ask("BALANCE"), "BALANCE 100");
    assert_eq!(alpha.ask("INVENTORY"), "INVENTORY EMPTY");
    assert_eq!(alpha.ask("QUIT"), "BYE");
    server.join().unwrap();
}

#[test]
fn armory_previews_and_cycles_rewards_without_charging_on_failure() {
    let (address, server) = server(4);
    assert_eq!(Client::connect(address).ask("OPEN"), "ERR JOIN_REQUIRED");
    let mut alpha = Client::connect(address);
    assert_eq!(alpha.ask("JOIN Alpha"), format!("JOINED {LOBBY_NAME}"));
    for (id, name, remaining) in [
        ("armory_emblem", "铜色纪念章", 80),
        ("armory_pennant", "演习三角旗", 60),
        ("armory_charm", "星空挂饰", 40),
        ("armory_emblem", "铜色纪念章", 20),
        ("armory_pennant", "演习三角旗", 0),
    ] {
        let preview = format!("ARMORY {id} {name} 20");
        assert_eq!(alpha.ask("ARMORY"), preview);
        assert_eq!(alpha.ask("ARMORY"), preview);
        assert_eq!(alpha.ask("BALANCE"), format!("BALANCE {}", remaining + 20));
        assert_eq!(alpha.ask("OPEN"), format!("OPENED {id} {name} {remaining}"));
    }
    let inventory = "INVENTORY armory_charm:1 armory_emblem:2 armory_pennant:2";
    assert_eq!(alpha.ask("INVENTORY"), inventory);
    assert_eq!(alpha.ask("OPEN"), "ERR INSUFFICIENT_FUNDS");
    assert_eq!(alpha.ask("BALANCE"), "BALANCE 0");
    assert_eq!(alpha.ask("INVENTORY"), inventory);
    assert_eq!(alpha.ask("ARMORY"), "ARMORY armory_charm 星空挂饰 20");

    let mut bravo = Client::connect(address);
    assert_eq!(bravo.ask("JOIN Bravo"), format!("JOINED {LOBBY_NAME}"));
    assert_eq!(bravo.ask("ARMORY"), "ARMORY armory_emblem 铜色纪念章 20");
    assert_eq!(bravo.ask("INVENTORY"), "INVENTORY EMPTY");
    assert_eq!(bravo.ask("QUIT"), "BYE");
    assert_eq!(alpha.ask("QUIT"), "BYE");
    let mut alpha = Client::connect(address);
    assert_eq!(alpha.ask("JOIN Alpha"), format!("JOINED {LOBBY_NAME}"));
    assert_eq!(alpha.ask("ARMORY"), "ARMORY armory_emblem 铜色纪念章 20");
    assert_eq!(alpha.ask("BALANCE"), "BALANCE 100");
    assert_eq!(alpha.ask("INVENTORY"), "INVENTORY EMPTY");
    assert_eq!(alpha.ask("QUIT"), "BYE");
    server.join().unwrap();
}
