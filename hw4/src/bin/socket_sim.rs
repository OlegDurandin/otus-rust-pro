// Имитатор умной розетки.
// Запуск: cargo run --bin socket_sim -- 127.0.0.1:7001 [мощность]
//
// Протокол текстовый, одна команда - одна строка:
//   on / off -> ok
//   state    -> on | off
//   power    -> число (Вт)

use std::env;
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Client {
    stream: TcpStream,
    addr: SocketAddr,
    buf: Vec<u8>,
}

struct Socket {
    on: bool,
    power: f32,
}

fn main() {
    let Some(addr) = env::args().nth(1) else {
        eprintln!("usage: socket_sim <addr> [power]");
        process::exit(1);
    };
    let power = env::args()
        .nth(2)
        .and_then(|p| p.parse().ok())
        .unwrap_or(1000.0);

    let listener = TcpListener::bind(&addr).unwrap_or_else(|e| {
        eprintln!("can't listen on {}: {}", addr, e);
        process::exit(1);
    });
    listener.set_nonblocking(true).unwrap();
    println!("socket simulator on {}, power {} W", addr, power);

    let mut socket = Socket { on: false, power };
    let mut clients: Vec<Client> = Vec::new();

    loop {
        // новые подключения
        loop {
            match listener.accept() {
                Ok((stream, addr)) => {
                    if stream.set_nonblocking(true).is_ok() {
                        clients.push(Client {
                            stream,
                            addr,
                            buf: Vec::new(),
                        });
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) => {
                    eprintln!("accept error: {}", e);
                    break;
                }
            }
        }

        // обслуживаем всех клиентов, отвалившихся выкидываем
        clients.retain_mut(|c| handle_client(c, &mut socket));

        thread::sleep(Duration::from_millis(10));
    }
}

// false - клиента надо удалить
fn handle_client(client: &mut Client, socket: &mut Socket) -> bool {
    let mut alive = true;
    let mut tmp = [0u8; 256];
    loop {
        match client.stream.read(&mut tmp) {
            Ok(0) => {
                alive = false;
                break;
            }
            Ok(n) => client.buf.extend_from_slice(&tmp[..n]),
            Err(e) if e.kind() == ErrorKind::WouldBlock => break,
            Err(_) => return false,
        }
    }

    while let Some(pos) = client.buf.iter().position(|&b| b == b'\n') {
        let line: Vec<u8> = client.buf.drain(..=pos).collect();
        let cmd = String::from_utf8_lossy(&line).trim().to_string();
        let answer = execute(&cmd, socket);
        println!("{}: {} -> {}", client.addr, cmd, answer);
        if client
            .stream
            .write_all(format!("{}\n", answer).as_bytes())
            .is_err()
        {
            return false;
        }
    }

    alive
}

fn execute(cmd: &str, socket: &mut Socket) -> String {
    match cmd {
        "on" => {
            socket.on = true;
            "ok".to_string()
        }
        "off" => {
            socket.on = false;
            "ok".to_string()
        }
        "state" => if socket.on { "on" } else { "off" }.to_string(),
        "power" => {
            if socket.on {
                format!("{:.1}", socket.power + noise(50.0))
            } else {
                "0".to_string()
            }
        }
        _ => format!("error: unknown command '{}'", cmd),
    }
}

// "случайное" число в диапазоне [-amp, amp], чтобы не тащить rand
fn noise(amp: f32) -> f32 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    (nanos % 2001) as f32 / 1000.0 * amp - amp
}
