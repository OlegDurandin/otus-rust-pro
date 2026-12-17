// cargo run --example reporter

use smart_home::{Reporter, SmartDevice, SmartSocket, SmartThermometer, room};

fn main() {
    let room = room![
        ("kettle", SmartSocket::new(true, 1800.0)),
        ("t1", SmartThermometer::new(22.0)),
    ];
    let device = SmartDevice::from(SmartSocket::new(true, 120.0));
    let socket1 = SmartSocket::default();
    let socket2 = SmartSocket::new(true, 40.0);
    let thermo1 = SmartThermometer::default();
    let thermo2 = SmartThermometer::new(18.3);

    Reporter::new()
        .add(&room)
        .add(&device)
        .add(&socket1)
        .add(&socket2)
        .add(&thermo1)
        .add(&thermo2)
        .report();
}
