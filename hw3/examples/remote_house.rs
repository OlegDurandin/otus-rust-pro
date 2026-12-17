// Дом с устройствами, которые работают с имитаторами.
// Перед запуском поднять имитаторы (см. README.md), потом:
//   cargo run --example remote_house

use std::thread;
use std::time::Duration;

use smart_home::{Report, SmartDevice, SmartHouse, SmartSocket, SmartThermometer, room};

fn main() {
    let kitchen_t = SmartThermometer::listen("127.0.0.1:4001").expect("can't listen 4001");
    let bedroom_t = SmartThermometer::listen("127.0.0.1:4002").expect("can't listen 4002");

    let mut house = SmartHouse::new("remote home");
    house.add_room(
        "kitchen",
        room![
            ("t1", kitchen_t),
            (
                "kettle",
                SmartSocket::remote("127.0.0.1:7001".parse().unwrap())
            ),
        ],
    );
    house.add_room(
        "bedroom",
        room![
            ("t2", bedroom_t),
            (
                "lamp",
                SmartSocket::remote("127.0.0.1:7002".parse().unwrap())
            ),
        ],
    );

    println!("waiting for thermometers...");
    thread::sleep(Duration::from_secs(2));
    house.print_report();

    println!();
    if let Some(SmartDevice::Socket(kettle)) = house
        .room_mut("kitchen")
        .and_then(|r| r.device_mut("kettle"))
    {
        match kettle.turn_on() {
            Ok(()) => println!("kettle turned on"),
            Err(e) => println!("can't turn on kettle: {}", e),
        }
    }
    house.print_report();
}
