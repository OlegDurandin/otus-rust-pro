use crate::Room;

#[derive(Debug)]
pub struct SmartHouse {
    name: String,
    rooms: Vec<Room>,
}

impl SmartHouse {
    pub fn new(name: &str, rooms: Vec<Room>) -> Self {
        Self {
            name: name.to_string(),
            rooms,
        }
    }

    pub fn room(&self, idx: usize) -> &Room {
        if idx >= self.rooms.len() {
            panic!("house {}: no room with index {}", self.name, idx);
        }
        &self.rooms[idx]
    }

    pub fn room_mut(&mut self, idx: usize) -> &mut Room {
        if idx >= self.rooms.len() {
            panic!("house {}: no room with index {}", self.name, idx);
        }
        &mut self.rooms[idx]
    }

    pub fn print_report(&self) {
        println!("House {}", self.name);
        for room in &self.rooms {
            room.print_report();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn house() -> SmartHouse {
        SmartHouse::new(
            "home",
            vec![Room::new("kitchen", vec![]), Room::new("bedroom", vec![])],
        )
    }

    #[test]
    fn get_room() {
        let mut h = house();
        assert_eq!(h.room(0).name(), "kitchen");
        assert_eq!(h.room_mut(1).name(), "bedroom");
    }

    #[test]
    #[should_panic]
    fn bad_index() {
        house().room(5);
    }

    #[test]
    #[should_panic]
    fn bad_index_mut() {
        house().room_mut(2);
    }
}
