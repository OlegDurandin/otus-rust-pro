use std::collections::BTreeMap;

use crate::{HouseError, Report, Room, SmartDevice};

#[derive(Debug)]
pub struct SmartHouse {
    name: String,
    rooms: BTreeMap<String, Room>,
}

impl SmartHouse {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            rooms: BTreeMap::new(),
        }
    }

    pub fn add_room(&mut self, key: &str, room: Room) -> Option<Room> {
        self.rooms.insert(key.to_string(), room)
    }

    pub fn remove_room(&mut self, key: &str) -> Option<Room> {
        self.rooms.remove(key)
    }

    pub fn room(&self, key: &str) -> Option<&Room> {
        self.rooms.get(key)
    }

    pub fn room_mut(&mut self, key: &str) -> Option<&mut Room> {
        self.rooms.get_mut(key)
    }

    pub fn device(&self, room: &str, device: &str) -> Result<&SmartDevice, HouseError> {
        let r = self
            .room(room)
            .ok_or_else(|| HouseError::RoomNotFound(room.to_string()))?;
        r.device(device).ok_or_else(|| HouseError::DeviceNotFound {
            room: room.to_string(),
            device: device.to_string(),
        })
    }
}

impl Report for SmartHouse {
    fn report(&self) -> String {
        let mut out = format!("House {}\n", self.name);
        for (key, room) in &self.rooms {
            out.push_str(&format!("[{}]\n", key));
            for line in room.report().lines() {
                out.push_str(&format!("  {}\n", line));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SmartSocket, SmartThermometer, room};

    fn house() -> SmartHouse {
        let mut h = SmartHouse::new("home");
        h.add_room("kitchen", room![("kettle", SmartSocket::new(true, 1800.0))]);
        h.add_room("bedroom", room![("t1", SmartThermometer::new(19.0))]);
        h
    }

    #[test]
    fn get_room() {
        let mut h = house();
        assert!(h.room("kitchen").is_some());
        assert!(h.room_mut("bedroom").is_some());
        assert!(h.room("garage").is_none());
        assert!(h.room_mut("garage").is_none());
    }

    #[test]
    fn add_and_remove_room() {
        let mut h = house();
        assert!(h.add_room("garage", Room::new()).is_none());
        assert!(h.room("garage").is_some());
        assert!(h.remove_room("garage").is_some());
        assert!(h.room("garage").is_none());
        assert!(h.remove_room("garage").is_none());
    }

    #[test]
    fn get_device() {
        let h = house();
        assert!(matches!(
            h.device("kitchen", "kettle"),
            Ok(SmartDevice::Socket(_))
        ));
        assert_eq!(
            h.device("garage", "kettle").unwrap_err(),
            HouseError::RoomNotFound("garage".to_string())
        );
        assert_eq!(
            h.device("kitchen", "tv").unwrap_err(),
            HouseError::DeviceNotFound {
                room: "kitchen".to_string(),
                device: "tv".to_string()
            }
        );
    }

    #[test]
    fn error_message() {
        let h = house();
        let err = h.device("kitchen", "tv").unwrap_err();
        assert_eq!(err.to_string(), "device 'tv' not found in room 'kitchen'");
    }

    #[test]
    fn report() {
        assert_eq!(
            house().report(),
            "House home\n\
             [bedroom]\n  t1: thermometer, 19.0 C\n\
             [kitchen]\n  kettle: socket, on, 1800 W\n"
        );
    }
}
