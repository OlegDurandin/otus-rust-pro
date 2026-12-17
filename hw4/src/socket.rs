use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use crate::{DeviceError, Report};

const TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Debug)]
enum Link {
    // локальная имитация, для тестов
    Fake { on: bool, power: f32 },
    // настоящая розетка (или socket_sim) по TCP
    Tcp(SocketAddr),
}

#[derive(Debug)]
pub struct SmartSocket {
    link: Link,
}

impl SmartSocket {
    pub fn new(on: bool, power: f32) -> Self {
        Self {
            link: Link::Fake { on, power },
        }
    }

    pub fn remote(addr: SocketAddr) -> Self {
        Self {
            link: Link::Tcp(addr),
        }
    }

    pub fn turn_on(&mut self) -> Result<(), DeviceError> {
        self.switch(true)
    }

    pub fn turn_off(&mut self) -> Result<(), DeviceError> {
        self.switch(false)
    }

    fn switch(&mut self, value: bool) -> Result<(), DeviceError> {
        match &mut self.link {
            Link::Fake { on, .. } => {
                *on = value;
                Ok(())
            }
            Link::Tcp(addr) => {
                let answer = request(*addr, if value { "on" } else { "off" })?;
                if answer == "ok" {
                    Ok(())
                } else {
                    Err(DeviceError::BadResponse(answer))
                }
            }
        }
    }

    pub fn is_on(&self) -> Result<bool, DeviceError> {
        match &self.link {
            Link::Fake { on, .. } => Ok(*on),
            Link::Tcp(addr) => {
                let answer = request(*addr, "state")?;
                match answer.as_str() {
                    "on" => Ok(true),
                    "off" => Ok(false),
                    _ => Err(DeviceError::BadResponse(answer)),
                }
            }
        }
    }

    pub fn power(&self) -> Result<f32, DeviceError> {
        match &self.link {
            Link::Fake { on, power } => Ok(if *on { *power } else { 0.0 }),
            Link::Tcp(addr) => {
                let answer = request(*addr, "power")?;
                answer.parse().map_err(|_| DeviceError::BadResponse(answer))
            }
        }
    }
}

impl Default for SmartSocket {
    fn default() -> Self {
        Self::new(false, 1000.0)
    }
}

impl Report for SmartSocket {
    fn report(&self) -> String {
        match (self.is_on(), self.power()) {
            (Ok(on), Ok(power)) => {
                let state = if on { "on" } else { "off" };
                format!("socket, {}, {:.0} W\n", state, power)
            }
            (Err(e), _) | (_, Err(e)) => format!("socket, ERROR: {}\n", e),
        }
    }
}

// одна команда = одно соединение: отправили строку, прочитали строку ответа
fn request(addr: SocketAddr, cmd: &str) -> Result<String, DeviceError> {
    let mut stream = TcpStream::connect_timeout(&addr, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.write_all(format!("{}\n", cmd).as_bytes())?;

    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    let line = line.trim().to_string();
    if line.is_empty() {
        return Err(DeviceError::BadResponse(line));
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn fake_on_off() {
        let mut s = SmartSocket::new(false, 1800.0);
        assert!(!s.is_on().unwrap());
        s.turn_on().unwrap();
        assert!(s.is_on().unwrap());
        s.turn_off().unwrap();
        assert!(!s.is_on().unwrap());
    }

    #[test]
    fn fake_no_power_when_off() {
        let mut s = SmartSocket::new(true, 1800.0);
        assert_eq!(s.power().unwrap(), 1800.0);
        s.turn_off().unwrap();
        assert_eq!(s.power().unwrap(), 0.0);
    }

    // маленький сервер, который на каждую команду отвечает заранее заданной строкой
    fn server(answers: Vec<&'static str>) -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            for answer in answers {
                let (stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream);
                let mut cmd = String::new();
                reader.read_line(&mut cmd).unwrap();
                writeln!(reader.get_mut(), "{}", answer).unwrap();
            }
        });
        addr
    }

    #[test]
    fn remote_socket() {
        let addr = server(vec!["ok", "on", "1234.5"]);
        let mut s = SmartSocket::remote(addr);
        s.turn_on().unwrap();
        assert!(s.is_on().unwrap());
        assert_eq!(s.power().unwrap(), 1234.5);
    }

    #[test]
    fn remote_bad_answer() {
        let addr = server(vec!["hello"]);
        let s = SmartSocket::remote(addr);
        assert!(matches!(s.power(), Err(DeviceError::BadResponse(_))));
    }

    #[test]
    fn remote_not_running() {
        // берём свободный порт и сразу его освобождаем
        let addr = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let s = SmartSocket::remote(addr);
        assert!(matches!(s.is_on(), Err(DeviceError::Io(_))));
    }
}
