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
            SmartDevice::Thermometer(t) => match t.temperature() {
                Ok(value) => format!("thermometer, {:.1} C\n", value),
                Err(e) => format!("thermometer, ERROR: {}\n", e),
            },
            SmartDevice::Socket(s) => match (s.is_on(), s.power()) {
                (Ok(on), Ok(power)) => {
                    let state = if on { "on" } else { "off" };
                    format!("socket, {}, {:.0} W\n", state, power)
                }
                (Err(e), _) | (_, Err(e)) => format!("socket, ERROR: {}\n", e),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DeviceError;
    use std::net::TcpListener;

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

    #[test]
    fn report_with_errors() {
        let t = SmartDevice::from(SmartThermometer::listen("127.0.0.1:0").unwrap());
        assert_eq!(
            t.report(),
            format!("thermometer, ERROR: {}\n", DeviceError::NoData)
        );

        let addr = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let s = SmartDevice::from(SmartSocket::remote(addr));
        assert!(s.report().starts_with("socket, ERROR: connection error"));
    }
}
