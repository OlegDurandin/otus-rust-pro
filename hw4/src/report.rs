pub trait Report {
    fn report(&self) -> String;

    fn print_report(&self) {
        print!("{}", self.report());
    }
}

impl<T: Report + ?Sized> Report for &T {
    fn report(&self) -> String {
        (**self).report()
    }
}

// пустой компоновщик
impl Report for () {
    fn report(&self) -> String {
        String::new()
    }
}

// пара = то, что уже было добавлено, + новый объект
impl<A: Report, B: Report> Report for (A, B) {
    fn report(&self) -> String {
        self.0.report() + &self.1.report()
    }
}

/// Компоновщик отчётов. Каждый `add` оборачивает накопленное в кортеж,
/// так что тип известен на этапе компиляции, без `dyn`.
pub struct Reporter<T> {
    items: T,
}

impl Reporter<()> {
    pub fn new() -> Self {
        Reporter { items: () }
    }
}

impl Default for Reporter<()> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Report> Reporter<T> {
    // имя как в задании, к std::ops::Add отношения не имеет
    #[allow(clippy::should_implement_trait)]
    pub fn add<R: Report>(self, item: R) -> Reporter<(T, R)> {
        Reporter {
            items: (self.items, item),
        }
    }

    pub fn report(&self) {
        self.items.print_report();
    }

    pub fn text(&self) -> String {
        self.items.report()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Room, SmartDevice, SmartSocket, SmartThermometer, room};

    #[test]
    fn empty() {
        assert_eq!(Reporter::new().text(), "");
    }

    #[test]
    fn different_objects() {
        let socket = SmartSocket::new(true, 100.0);
        let thermo = SmartThermometer::new(21.0);
        let device = SmartDevice::from(SmartSocket::default());
        let room: Room = room![("t1", SmartThermometer::new(19.5))];

        let reporter = Reporter::new()
            .add(&socket)
            .add(&thermo)
            .add(&device)
            .add(&room);

        assert_eq!(
            reporter.text(),
            "socket, on, 100 W\n\
             thermometer, 21.0 C\n\
             socket, off, 0 W\n\
             t1: thermometer, 19.5 C\n"
        );
    }

    #[test]
    fn report_after_change() {
        let mut socket = SmartSocket::new(false, 100.0);
        assert_eq!(Reporter::new().add(&socket).text(), "socket, off, 0 W\n");
        socket.turn_on().unwrap();
        assert_eq!(Reporter::new().add(&socket).text(), "socket, on, 100 W\n");
    }
}
