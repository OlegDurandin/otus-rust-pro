use crate::SmartDevice;

#[derive(Debug)]
pub struct Room {
    name: String,
    devices: Vec<SmartDevice>,
}

impl Room {
    pub fn new(name: &str, devices: Vec<SmartDevice>) -> Self {
        Self {
            name: name.to_string(),
            devices,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn device(&self, idx: usize) -> &SmartDevice {
        if idx >= self.devices.len() {
            panic!("room {}: no device with index {}", self.name, idx);
        }
        &self.devices[idx]
    }

    pub fn device_mut(&mut self, idx: usize) -> &mut SmartDevice {
        if idx >= self.devices.len() {
            panic!("room {}: no device with index {}", self.name, idx);
        }
        &mut self.devices[idx]
    }

    pub fn print_report(&self) {
        println!("[{}]", self.name);
        for d in &self.devices {
            println!("  {}", d.status());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SmartSocket, SmartThermometer};

    fn kitchen() -> Room {
        Room::new(
            "kitchen",
            vec![
                SmartDevice::Thermometer(SmartThermometer::new("t1", 21.0)),
                SmartDevice::Socket(SmartSocket::new("kettle", true, 1800.0)),
            ],
        )
    }

    #[test]
    fn get_device() {
        let room = kitchen();
        assert!(matches!(room.device(0), SmartDevice::Thermometer(_)));
        assert!(matches!(room.device(1), SmartDevice::Socket(_)));
    }

    #[test]
    fn turn_off_through_mut_ref() {
        let mut room = kitchen();
        if let SmartDevice::Socket(s) = room.device_mut(1) {
            s.turn_off();
        }
        match room.device(1) {
            SmartDevice::Socket(s) => assert!(!s.is_on()),
            _ => unreachable!(),
        }
    }

    #[test]
    #[should_panic]
    fn bad_index() {
        kitchen().device(2);
    }

    #[test]
    #[should_panic]
    fn bad_index_mut() {
        kitchen().device_mut(100);
    }
}
