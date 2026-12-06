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
