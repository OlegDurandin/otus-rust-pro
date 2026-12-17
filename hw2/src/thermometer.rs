#[derive(Debug)]
pub struct SmartThermometer {
    temperature: f32,
}

impl SmartThermometer {
    pub fn new(temperature: f32) -> Self {
        Self { temperature }
    }

    pub fn temperature(&self) -> f32 {
        self.temperature
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create() {
        let t = SmartThermometer::new(22.5);
        assert_eq!(t.temperature(), 22.5);
    }
}
