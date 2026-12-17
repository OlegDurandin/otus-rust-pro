// Дом с устройствами, которые работают с имитаторами.
// Перед запуском поднять имитаторы (см. README.md), потом:
//   cargo run --example remote_house

use std::thread;
use std::time::Duration;

use smart_home::{HouseBuilder, Report, SmartDevice, SmartSocket, SmartThermometer};

fn main() {
    let kitchen_t = SmartThermometer::listen("127.0.0.1:4001").expect("can't listen 4001");
    let bedroom_t = SmartThermometer::listen("127.0.0.1:4002").expect("can't listen 4002");

    let mut house = HouseBuilder::new("remote home")
        .add_room("kitchen")
        .add_device("t1", kitchen_t)
        .add_device(
            "kettle",
            SmartSocket::remote("127.0.0.1:7001".parse().unwrap()),
        )
        .add_room("bedroom")
        .add_device("t2", bedroom_t)
        .add_device(
            "lamp",
            SmartSocket::remote("127.0.0.1:7002".parse().unwrap()),
        )
        .build();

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
