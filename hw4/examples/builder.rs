// cargo run --example builder

use smart_home::{HouseBuilder, Report, SmartSocket, SmartThermometer};

fn main() {
    let house = HouseBuilder::new("home")
        .add_room("First room")
        .add_device("Socket_1", SmartSocket::default())
        .add_device("Socket_2", SmartSocket::new(true, 1800.0))
        .add_device("Thermo_1", SmartThermometer::default())
        .add_room("Second room")
        .add_device("Socket_3", SmartSocket::new(true, 60.0))
        .add_device("Thermo_2", SmartThermometer::new(23.5))
        .add_room("Empty room")
        .build();

    house.print_report();

    // а так нельзя - до первой комнаты add_device нет:
    // HouseBuilder::new("home").add_device("Socket_1", SmartSocket::default());
}
