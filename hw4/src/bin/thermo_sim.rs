// Имитатор умного термометра.
// Запуск: cargo run --bin thermo_sim -- config/kitchen_thermo.conf
//
// В конфиге:
//   addr=127.0.0.1:4001   куда слать UDP-пакеты
//   period_ms=1000        как часто

use std::env;
use std::fs;
use std::io::ErrorKind;
use std::net::UdpSocket;
use std::process;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Config {
    addr: String,
    period: Duration,
}

fn read_config(path: &str) -> Result<Config, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("can't read {}: {}", path, e))?;

    let mut addr = None;
    let mut period = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("bad line: {}", line));
        };
        match key.trim() {
            "addr" => addr = Some(value.trim().to_string()),
            "period_ms" => {
                let ms: u64 = value
                    .trim()
                    .parse()
                    .map_err(|_| format!("bad period_ms: {}", value))?;
                period = Some(Duration::from_millis(ms));
            }
            other => return Err(format!("unknown key: {}", other)),
        }
    }

    Ok(Config {
        addr: addr.ok_or("addr is missing")?,
        period: period.ok_or("period_ms is missing")?,
    })
}

fn main() {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: thermo_sim <config file>");
        process::exit(1);
    };
    let config = read_config(&path).unwrap_or_else(|e| {
        eprintln!("{}", e);
        process::exit(1);
    });

    let socket = UdpSocket::bind("127.0.0.1:0").expect("can't bind udp socket");
    socket.set_nonblocking(true).unwrap();
    println!(
        "thermometer simulator: sending to {} every {:?}",
        config.addr, config.period
    );

    let mut temperature = 22.0;
    loop {
        temperature += noise(0.5);
        let msg = format!("{:.1}", temperature);
        match socket.send_to(msg.as_bytes(), &config.addr) {
            Ok(_) => println!("sent {}", msg),
            Err(e) if e.kind() == ErrorKind::WouldBlock => println!("socket busy, skip"),
            Err(e) => eprintln!("send error: {}", e),
        }
        thread::sleep(config.period);
    }
}

fn noise(amp: f32) -> f32 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    (nanos % 2001) as f32 / 1000.0 * amp - amp
}
