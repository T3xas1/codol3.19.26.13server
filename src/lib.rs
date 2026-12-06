mod shop;

use std::collections::BTreeSet;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::Mutex;

pub const ADDRESS: &str = "127.0.0.1:31913";
pub const LOBBY_NAME: &str = "319 演示大厅";
const MAX_COMMAND_BYTES: usize = 64;
const MAX_MEMBERS: usize = 16;

#[derive(Default)]
pub struct Lobby {
    members: Mutex<BTreeSet<String>>,
}

impl Lobby {
    fn join(&self, name: &str) -> Result<Membership<'_>, &'static str> {
        if !(1..=20).contains(&name.len())
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err("INVALID_NAME");
        }

        let mut members = self.members.lock().unwrap();
        if members.contains(name) {
            return Err("NAME_TAKEN");
        }
        if members.len() >= MAX_MEMBERS {
            return Err("LOBBY_FULL");
        }
        members.insert(name.to_owned());
        Ok(Membership {
            lobby: self,
            name: name.to_owned(),
        })
    }

    fn roster(&self) -> String {
        self.members
            .lock()
            .unwrap()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

struct Membership<'a> {
    lobby: &'a Lobby,
    name: String,
}

impl Drop for Membership<'_> {
    fn drop(&mut self) {
        self.lobby.members.lock().unwrap().remove(&self.name);
    }
}

fn next_command(reader: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut line = String::new();
    if reader.take(MAX_COMMAND_BYTES as u64).read_line(&mut line)? == 0 {
        return Ok(None);
    }
    if !line.ends_with('\n') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "incomplete or oversized command",
        ));
    }
    line.pop();
    if line.ends_with('\r') {
        line.pop();
    }
    Ok(Some(line))
}

pub fn serve_client(stream: TcpStream, lobby: &Lobby) -> io::Result<()> {
    let mut reader = BufReader::new(&stream);
    let mut writer = &stream;
    let Some(command) = next_command(&mut reader)? else {
        return Ok(());
    };
    let Some(name) = command.strip_prefix("JOIN ") else {
        return writeln!(writer, "ERR JOIN_REQUIRED");
    };
    let member = match lobby.join(name) {
        Ok(member) => member,
        Err(reason) => return writeln!(writer, "ERR {reason}"),
    };

    writeln!(writer, "JOINED {LOBBY_NAME}")?;
    let mut shop = shop::Shop::default();
    while let Some(command) = next_command(&mut reader)? {
        match command.as_str() {
            "LIST" => writeln!(writer, "MEMBERS {}", lobby.roster())?,
            "QUIT" => {
                drop(member);
                return writeln!(writer, "BYE");
            }
            _ => match shop.reply(&command) {
                Some(reply) => writeln!(writer, "{reply}")?,
                None => writeln!(writer, "ERR UNKNOWN_COMMAND")?,
            },
        }
    }
    Ok(())
}
