use crate::{Report, SmartSocket, SmartThermometer};

#[derive(Debug)]
pub enum SmartDevice {
    Thermometer(SmartThermometer),
    Socket(SmartSocket),
}

impl From<SmartThermometer> for SmartDevice {
    fn from(t: SmartThermometer) -> Self {
        SmartDevice::Thermometer(t)
    }
}

impl From<SmartSocket> for SmartDevice {
    fn from(s: SmartSocket) -> Self {
        SmartDevice::Socket(s)
    }
}

impl Report for SmartDevice {
    fn report(&self) -> String {
        match self {
            SmartDevice::Thermometer(t) => format!("thermometer, {:.1} C\n", t.temperature()),
            SmartDevice::Socket(s) => {
                let state = if s.is_on() { "on" } else { "off" };
                format!("socket, {}, {:.0} W\n", state, s.power())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from() {
        let t: SmartDevice = SmartThermometer::new(20.0).into();
        assert!(matches!(t, SmartDevice::Thermometer(_)));

        let s: SmartDevice = SmartSocket::new(true, 100.0).into();
        assert!(matches!(s, SmartDevice::Socket(_)));
    }

    #[test]
    fn report() {
        let t = SmartDevice::from(SmartThermometer::new(20.0));
        assert_eq!(t.report(), "thermometer, 20.0 C\n");

        let s = SmartDevice::from(SmartSocket::new(false, 120.0));
        assert_eq!(s.report(), "socket, off, 0 W\n");
    }
}
