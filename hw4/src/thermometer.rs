use std::io::{self, ErrorKind};
use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::{DeviceError, Report};

#[derive(Debug)]
pub struct SmartThermometer {
    last: Arc<Mutex<Option<f32>>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    addr: Option<SocketAddr>,
}

impl SmartThermometer {
    // имитация: температура задана сразу, никакой сети
    pub fn new(temperature: f32) -> Self {
        Self {
            last: Arc::new(Mutex::new(Some(temperature))),
            stop: Arc::new(AtomicBool::new(false)),
            worker: None,
            addr: None,
        }
    }

    // слушает UDP на addr в отдельном потоке и запоминает последнее значение
    pub fn listen(addr: &str) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr)?;
        // таймаут нужен, чтобы поток периодически проверял флаг остановки
        socket.set_read_timeout(Some(Duration::from_millis(100)))?;
        let local = socket.local_addr()?;

        let last = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));

        let worker = {
            let last = last.clone();
            let stop = stop.clone();
            thread::spawn(move || {
                let mut buf = [0u8; 64];
                while !stop.load(Ordering::Relaxed) {
                    match socket.recv_from(&mut buf) {
                        Ok((n, _)) => {
                            let text = String::from_utf8_lossy(&buf[..n]);
                            if let Ok(t) = text.trim().parse::<f32>() {
                                *last.lock().unwrap() = Some(t);
                            }
                        }
                        Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                        Err(e) if e.kind() == ErrorKind::TimedOut => {}
                        Err(e) => {
                            eprintln!("thermometer {}: {}", local, e);
                            break;
                        }
                    }
                }
            })
        };

        Ok(Self {
            last,
            stop,
            worker: Some(worker),
            addr: Some(local),
        })
    }

    pub fn addr(&self) -> Option<SocketAddr> {
        self.addr
    }

    pub fn temperature(&self) -> Result<f32, DeviceError> {
        self.last.lock().unwrap().ok_or(DeviceError::NoData)
    }
}

impl Default for SmartThermometer {
    fn default() -> Self {
        Self::new(20.0)
    }
}

impl Report for SmartThermometer {
    fn report(&self) -> String {
        match self.temperature() {
            Ok(value) => format!("thermometer, {:.1} C\n", value),
            Err(e) => format!("thermometer, ERROR: {}\n", e),
        }
    }
}

impl Drop for SmartThermometer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn fake() {
        let t = SmartThermometer::new(22.5);
        assert_eq!(t.temperature().unwrap(), 22.5);
        assert!(t.addr().is_none());
    }

    #[test]
    fn no_data_before_first_packet() {
        let t = SmartThermometer::listen("127.0.0.1:0").unwrap();
        assert!(matches!(t.temperature(), Err(DeviceError::NoData)));
    }

    #[test]
    fn receives_udp() {
        let t = SmartThermometer::listen("127.0.0.1:0").unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();

        for value in ["21.5", "not a number", "19.0"] {
            sender.send_to(value.as_bytes(), t.addr().unwrap()).unwrap();
        }

        // ждём, пока поток обработает пакеты
        let start = Instant::now();
        while t.temperature().ok() != Some(19.0) {
            assert!(start.elapsed() < Duration::from_secs(2), "no data");
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn drop_stops_thread() {
        let t = SmartThermometer::listen("127.0.0.1:0").unwrap();
        let addr = t.addr().unwrap();
        drop(t);
        // поток завершился и сокет закрыт - порт снова можно занять
        assert!(UdpSocket::bind(addr).is_ok());
    }
}
