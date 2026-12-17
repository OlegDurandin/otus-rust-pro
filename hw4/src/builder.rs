use crate::{Room, SmartDevice, SmartHouse};

/// Билдер дома. Пока не добавлена комната, `add_device` просто нет,
/// поэтому такой код не скомпилируется:
///
/// ```compile_fail
/// use smart_home::{HouseBuilder, SmartSocket};
///
/// let house = HouseBuilder::new("home")
///     .add_device("socket", SmartSocket::default())
///     .build();
/// ```
pub struct HouseBuilder {
    house: SmartHouse,
}

/// Состояние билдера после `add_room`: устройства добавляются в последнюю комнату.
pub struct RoomBuilder {
    house: SmartHouse,
    name: String,
    room: Room,
}

impl HouseBuilder {
    pub fn new(name: &str) -> Self {
        Self {
            house: SmartHouse::new(name),
        }
    }

    pub fn add_room(self, name: &str) -> RoomBuilder {
        RoomBuilder {
            house: self.house,
            name: name.to_string(),
            room: Room::new(),
        }
    }

    pub fn build(self) -> SmartHouse {
        self.house
    }
}

impl RoomBuilder {
    pub fn add_device(mut self, key: &str, device: impl Into<SmartDevice>) -> Self {
        self.room.add_device(key, device);
        self
    }

    pub fn add_room(self, name: &str) -> RoomBuilder {
        self.finish_room().add_room(name)
    }

    pub fn build(self) -> SmartHouse {
        self.finish_room().build()
    }

    fn finish_room(self) -> HouseBuilder {
        let mut house = self.house;
        house.add_room(&self.name, self.room);
        HouseBuilder { house }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SmartSocket, SmartThermometer};

    #[test]
    fn build_house() {
        let house = HouseBuilder::new("home")
            .add_room("kitchen")
            .add_device("socket_1", SmartSocket::default())
            .add_device("thermo_1", SmartThermometer::default())
            .add_room("bedroom")
            .add_device("socket_2", SmartSocket::new(true, 40.0))
            .build();

        let kitchen = house.room("kitchen").unwrap();
        assert_eq!(kitchen.keys().collect::<Vec<_>>(), ["socket_1", "thermo_1"]);

        assert!(matches!(
            house.device("bedroom", "socket_2"),
            Ok(SmartDevice::Socket(_))
        ));
        assert!(house.device("bedroom", "socket_1").is_err());
    }

    #[test]
    fn empty_room() {
        let house = HouseBuilder::new("home").add_room("garage").build();
        assert_eq!(house.room("garage").unwrap().keys().count(), 0);
    }

    #[test]
    fn empty_house() {
        let house = HouseBuilder::new("home").build();
        assert!(house.room("kitchen").is_none());
    }
}
