#[derive(Debug)]
pub struct SmartSocket {
    name: String,
    on: bool,
    power: f32,
}

impl SmartSocket {
    pub fn new(name: &str, on: bool, power: f32) -> Self {
        Self {
            name: name.to_string(),
            on,
            power,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn turn_on(&mut self) {
        self.on = true;
    }

    pub fn turn_off(&mut self) {
        self.on = false;
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    pub fn power(&self) -> f32 {
        if self.on { self.power } else { 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_off() {
        let mut s = SmartSocket::new("kettle", false, 1800.0);
        assert!(!s.is_on());
        s.turn_on();
        assert!(s.is_on());
        s.turn_off();
        assert!(!s.is_on());
    }

    #[test]
    fn no_power_when_off() {
        let mut s = SmartSocket::new("kettle", true, 1800.0);
        assert_eq!(s.power(), 1800.0);
        s.turn_off();
        assert_eq!(s.power(), 0.0);
    }
}
