use smart_home::{Report, SmartDevice, SmartHouse, SmartSocket, SmartThermometer, room};

fn show(title: &str, item: &impl Report) {
    println!("--- {} ---", title);
    item.print_report();
    println!();
}

fn main() {
    let mut house = SmartHouse::new("home");
    house.add_room(
        "kitchen",
        room![
            ("t1", SmartThermometer::new(23.4)),
            ("kettle", SmartSocket::new(true, 1800.0)),
        ],
    );
    house.add_room(
        "living room",
        room![
            ("t2", SmartThermometer::new(21.0)),
            ("tv", SmartSocket::new(true, 120.0)),
        ],
    );
    show("house", &house);

    house.add_room(
        "garage",
        room![("charger", SmartSocket::new(false, 3500.0))],
    );
    show("garage added", &house);
    house.remove_room("garage");
    show("garage removed", &house);

    let living_room = house.room_mut("living room").unwrap();
    living_room.add_device("lamp", SmartSocket::new(true, 40.0));
    living_room.remove_device("tv");
    show("living room: lamp added, tv removed", living_room);

    if let Some(SmartDevice::Socket(kettle)) = house
        .room_mut("kitchen")
        .and_then(|r| r.device_mut("kettle"))
    {
        kettle.turn_off().unwrap();
    }

    show("house", &house);
    if let Some(kitchen) = house.room("kitchen") {
        show("kitchen", kitchen);
    }
    if let Ok(kettle) = house.device("kitchen", "kettle") {
        show("kettle", kettle);
    }

    for (room, device) in [("kitchen", "t1"), ("kitchen", "tv"), ("garage", "charger")] {
        match house.device(room, device) {
            Ok(d) => print!("{}/{}: {}", room, device, d.report()),
            Err(e) => println!("{}/{}: error: {}", room, device, e),
        }
    }
}
