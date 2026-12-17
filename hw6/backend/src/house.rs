// Дом в памяти. Комнаты и устройства храним по id, id выдаём по порядку.

use std::collections::BTreeMap;

use shared::{Device, DeviceKind, DeviceStatus, NewDevice, Report, Room};

use crate::error::AppError;

const MAX_NAME_LEN: usize = 50;

#[derive(Debug, Default)]
pub struct House {
    rooms: BTreeMap<u64, RoomData>,
    next_id: u64,
}

#[derive(Debug)]
struct RoomData {
    name: String,
    devices: BTreeMap<u64, Device>,
}

impl RoomData {
    fn info(&self, id: u64) -> Room {
        Room {
            id,
            name: self.name.clone(),
            devices: self.devices.len(),
        }
    }
}

fn check_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("name must not be empty".to_string()));
    }
    if name.chars().count() > MAX_NAME_LEN {
        return Err(AppError::BadRequest(format!(
            "name is too long (max {} chars)",
            MAX_NAME_LEN
        )));
    }
    Ok(name.to_string())
}

fn room_not_found(id: u64) -> AppError {
    AppError::NotFound(format!("room {} not found", id))
}

impl House {
    fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    fn room_data(&self, id: u64) -> Result<&RoomData, AppError> {
        self.rooms.get(&id).ok_or_else(|| room_not_found(id))
    }

    pub fn rooms(&self) -> Vec<Room> {
        self.rooms.iter().map(|(id, r)| r.info(*id)).collect()
    }

    pub fn room(&self, id: u64) -> Result<Room, AppError> {
        Ok(self.room_data(id)?.info(id))
    }

    pub fn add_room(&mut self, name: &str) -> Result<Room, AppError> {
        let name = check_name(name)?;
        if self.rooms.values().any(|r| r.name == name) {
            return Err(AppError::Conflict(format!(
                "room '{}' already exists",
                name
            )));
        }
        let id = self.new_id();
        let room = RoomData {
            name,
            devices: BTreeMap::new(),
        };
        let info = room.info(id);
        self.rooms.insert(id, room);
        Ok(info)
    }

    pub fn remove_room(&mut self, id: u64) -> Result<(), AppError> {
        self.rooms
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| room_not_found(id))
    }

    pub fn devices(&self, room_id: u64) -> Result<Vec<Device>, AppError> {
        Ok(self.room_data(room_id)?.devices.values().cloned().collect())
    }

    pub fn device(&self, room_id: u64, id: u64) -> Result<Device, AppError> {
        self.room_data(room_id)?
            .devices
            .get(&id)
            .cloned()
            .ok_or_else(|| {
                AppError::NotFound(format!("device {} not found in room {}", id, room_id))
            })
    }

    pub fn add_device(&mut self, room_id: u64, new: NewDevice) -> Result<Device, AppError> {
        let name = check_name(&new.name)?;
        // проверяем комнату до выдачи id
        let room = self.room_data(room_id)?;
        if room.devices.values().any(|d| d.name == name) {
            return Err(AppError::Conflict(format!(
                "device '{}' already exists in room {}",
                name, room_id
            )));
        }

        let id = self.new_id();
        let device = Device {
            id,
            name,
            kind: new.kind,
            status: new.status,
        };
        // комната точно есть, проверили выше
        let room = self.rooms.get_mut(&room_id).unwrap();
        room.devices.insert(id, device.clone());
        Ok(device)
    }

    pub fn remove_device(&mut self, room_id: u64, id: u64) -> Result<(), AppError> {
        let room = self
            .rooms
            .get_mut(&room_id)
            .ok_or_else(|| room_not_found(room_id))?;
        room.devices.remove(&id).map(|_| ()).ok_or_else(|| {
            AppError::NotFound(format!("device {} not found in room {}", id, room_id))
        })
    }

    pub fn report(&self) -> Report {
        let all: Vec<&Device> = self
            .rooms
            .values()
            .flat_map(|r| r.devices.values())
            .collect();
        let count_kind = |k: DeviceKind| all.iter().filter(|d| d.kind == k).count();
        let count_status = |s: DeviceStatus| all.iter().filter(|d| d.status == s).count();

        Report {
            rooms_count: self.rooms.len(),
            devices_count: all.len(),
            sockets: count_kind(DeviceKind::Socket),
            thermometers: count_kind(DeviceKind::Thermometer),
            on: count_status(DeviceStatus::On),
            off: count_status(DeviceStatus::Off),
            rooms: self.rooms(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn socket(name: &str) -> NewDevice {
        NewDevice {
            name: name.to_string(),
            kind: DeviceKind::Socket,
            status: DeviceStatus::On,
        }
    }

    #[test]
    fn name_is_trimmed_and_checked() {
        let mut h = House::default();
        assert_eq!(h.add_room("  kitchen ").unwrap().name, "kitchen");
        assert!(matches!(h.add_room("   "), Err(AppError::BadRequest(_))));
        assert!(matches!(
            h.add_room(&"x".repeat(51)),
            Err(AppError::BadRequest(_))
        ));
        assert!(matches!(h.add_room("kitchen"), Err(AppError::Conflict(_))));
    }

    #[test]
    fn ids_are_unique() {
        let mut h = House::default();
        let r1 = h.add_room("a").unwrap();
        let r2 = h.add_room("b").unwrap();
        let d = h.add_device(r1.id, socket("s")).unwrap();
        assert_ne!(r1.id, r2.id);
        assert_ne!(d.id, r2.id);
    }

    #[test]
    fn device_in_wrong_room() {
        let mut h = House::default();
        let r1 = h.add_room("a").unwrap();
        let r2 = h.add_room("b").unwrap();
        let d = h.add_device(r1.id, socket("s")).unwrap();
        assert!(h.device(r1.id, d.id).is_ok());
        assert!(matches!(h.device(r2.id, d.id), Err(AppError::NotFound(_))));
        assert!(matches!(
            h.remove_device(r2.id, d.id),
            Err(AppError::NotFound(_))
        ));
    }

    #[test]
    fn report_counts() {
        let mut h = House::default();
        let r = h.add_room("a").unwrap();
        h.add_device(r.id, socket("s1")).unwrap();
        h.add_device(
            r.id,
            NewDevice {
                name: "t1".to_string(),
                kind: DeviceKind::Thermometer,
                status: DeviceStatus::Off,
            },
        )
        .unwrap();
        h.add_room("empty").unwrap();

        let rep = h.report();
        assert_eq!(rep.rooms_count, 2);
        assert_eq!(rep.devices_count, 2);
        assert_eq!((rep.sockets, rep.thermometers), (1, 1));
        assert_eq!((rep.on, rep.off), (1, 1));
        assert_eq!(rep.rooms[0].devices, 2);
        assert_eq!(rep.rooms[1].devices, 0);
    }
}
