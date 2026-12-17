// cargo run --example subscriber

use smart_home::{Room, SmartDevice, SmartSocket, SmartThermometer, Subscriber};

#[derive(Default)]
struct SocketCounter {
    count: usize,
}

impl Subscriber for SocketCounter {
    fn on_device_added(&mut self, key: &str, device: &SmartDevice) {
        if let SmartDevice::Socket(_) = device {
            self.count += 1;
            println!(
                "[counter] socket '{}' added, sockets total: {}",
                key, self.count
            );
        }
    }
}

fn log_device(key: &str, device: &SmartDevice) {
    let kind = match device {
        SmartDevice::Socket(_) => "socket",
        SmartDevice::Thermometer(_) => "thermometer",
    };
    println!("[log] new {} '{}'", kind, key);
}

fn main() {
    let mut room = Room::default();

    // объект-подписчик
    room.subscribe(SocketCounter::default());
    // замыкание
    room.subscribe(|key: &str, _: &SmartDevice| println!("[closure] added '{}'", key));
    // обычная функция тоже подходит
    room.subscribe(log_device);

    room.add_device("kettle", SmartSocket::new(true, 1800.0));
    room.add_device("t1", SmartThermometer::default());
    room.add_device("lamp", SmartSocket::default());
}
