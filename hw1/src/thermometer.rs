#[derive(Debug)]
pub struct SmartThermometer {
    name: String,
    temperature: f32,
}

impl SmartThermometer {
    pub fn new(name: &str, temperature: f32) -> Self {
        Self {
            name: name.to_string(),
            temperature,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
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
        let t = SmartThermometer::new("kitchen", 22.5);
        assert_eq!(t.name(), "kitchen");
        assert_eq!(t.temperature(), 22.5);
    }
}
