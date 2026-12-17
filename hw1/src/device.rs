use crate::{SmartSocket, SmartThermometer};

#[derive(Debug)]
pub enum SmartDevice {
    Thermometer(SmartThermometer),
    Socket(SmartSocket),
}

impl SmartDevice {
    pub fn status(&self) -> String {
        match self {
            SmartDevice::Thermometer(t) => {
                format!("thermometer {}: {:.1} C", t.name(), t.temperature())
            }
            SmartDevice::Socket(s) => {
                let state = if s.is_on() { "on" } else { "off" };
                format!("socket {}: {}, {:.0} W", s.name(), state, s.power())
            }
        }
    }

    pub fn print_status(&self) {
        println!("{}", self.status());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status() {
        let t = SmartDevice::Thermometer(SmartThermometer::new("hall", 20.0));
        assert_eq!(t.status(), "thermometer hall: 20.0 C");

        let s = SmartDevice::Socket(SmartSocket::new("tv", false, 120.0));
        assert_eq!(s.status(), "socket tv: off, 0 W");
    }
}
