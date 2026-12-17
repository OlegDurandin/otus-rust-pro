use smart_home::{Room, SmartDevice, SmartHouse, SmartSocket, SmartThermometer};

fn main() {
    let kitchen = Room::new(
        "kitchen",
        vec![
            SmartDevice::Thermometer(SmartThermometer::new("t1", 23.4)),
            SmartDevice::Socket(SmartSocket::new("kettle", true, 1800.0)),
        ],
    );
    let living_room = Room::new(
        "living room",
        vec![
            SmartDevice::Thermometer(SmartThermometer::new("t2", 21.0)),
            SmartDevice::Socket(SmartSocket::new("tv", true, 120.0)),
            SmartDevice::Socket(SmartSocket::new("lamp", false, 40.0)),
        ],
    );

    let mut house = SmartHouse::new("home", vec![kitchen, living_room]);
    house.print_report();

    if let SmartDevice::Socket(kettle) = house.room_mut(0).device_mut(1) {
        kettle.turn_off();
    }

    println!();
    println!("kettle turned off");
    house.print_report();
}
