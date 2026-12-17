use crate::SmartDevice;

pub trait Subscriber {
    fn on_device_added(&mut self, key: &str, device: &SmartDevice);
}

// чтобы в subscribe можно было передать просто замыкание
impl<F> Subscriber for F
where
    F: FnMut(&str, &SmartDevice),
{
    fn on_device_added(&mut self, key: &str, device: &SmartDevice) {
        self(key, device)
    }
}
