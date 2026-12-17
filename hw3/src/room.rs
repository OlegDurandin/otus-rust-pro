use std::collections::BTreeMap;

use crate::{Report, SmartDevice};

#[derive(Debug, Default)]
pub struct Room {
    devices: BTreeMap<String, SmartDevice>,
}

#[macro_export]
macro_rules! room {
    ($(($key:expr, $device:expr)),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut room = $crate::Room::new();
        $(room.add_device($key, $device);)*
        room
    }};
}

impl Room {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_device(&mut self, key: &str, device: impl Into<SmartDevice>) -> Option<SmartDevice> {
        self.devices.insert(key.to_string(), device.into())
    }

    pub fn remove_device(&mut self, key: &str) -> Option<SmartDevice> {
        self.devices.remove(key)
    }

    pub fn device(&self, key: &str) -> Option<&SmartDevice> {
        self.devices.get(key)
    }

    pub fn device_mut(&mut self, key: &str) -> Option<&mut SmartDevice> {
        self.devices.get_mut(key)
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.devices.keys().map(|k| k.as_str())
    }
}

impl Report for Room {
    fn report(&self) -> String {
        if self.devices.is_empty() {
            return "no devices\n".to_string();
        }
        let mut out = String::new();
        for (key, device) in &self.devices {
            out.push_str(&format!("{}: {}", key, device.report()));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SmartSocket, SmartThermometer};

    fn kitchen() -> Room {
        room![
            ("t1", SmartThermometer::new(21.0)),
            ("kettle", SmartSocket::new(true, 1800.0)),
        ]
    }

    #[test]
    fn macro_creates_room() {
        let room = kitchen();
        assert_eq!(room.keys().collect::<Vec<_>>(), ["kettle", "t1"]);
        assert!(matches!(
            room.device("t1"),
            Some(SmartDevice::Thermometer(_))
        ));
        assert!(matches!(
            room.device("kettle"),
            Some(SmartDevice::Socket(_))
        ));
    }

    #[test]
    fn empty_macro() {
        let room = room![];
        assert_eq!(room.keys().count(), 0);
    }

    #[test]
    fn missing_device() {
        let mut room = kitchen();
        assert!(room.device("fridge").is_none());
        assert!(room.device_mut("fridge").is_none());
    }

    #[test]
    fn add_and_remove() {
        let mut room = kitchen();
        assert!(
            room.add_device("lamp", SmartSocket::new(false, 40.0))
                .is_none()
        );
        assert!(room.device("lamp").is_some());

        // повторное добавление по тому же ключу заменяет устройство
        let old = room.add_device("lamp", SmartThermometer::new(18.0));
        assert!(matches!(old, Some(SmartDevice::Socket(_))));

        assert!(room.remove_device("lamp").is_some());
        assert!(room.remove_device("lamp").is_none());
        assert!(room.device("lamp").is_none());
    }

    #[test]
    fn turn_off_through_mut_ref() {
        let mut room = kitchen();
        if let Some(SmartDevice::Socket(s)) = room.device_mut("kettle") {
            s.turn_off().unwrap();
        }
        match room.device("kettle") {
            Some(SmartDevice::Socket(s)) => assert!(!s.is_on().unwrap()),
            _ => unreachable!(),
        }
    }

    #[test]
    fn report() {
        assert_eq!(
            kitchen().report(),
            "kettle: socket, on, 1800 W\nt1: thermometer, 21.0 C\n"
        );
        assert_eq!(Room::new().report(), "no devices\n");
    }
}
