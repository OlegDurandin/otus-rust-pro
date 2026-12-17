use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum HouseError {
    RoomNotFound(String),
    DeviceNotFound { room: String, device: String },
}

impl fmt::Display for HouseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HouseError::RoomNotFound(room) => write!(f, "room '{}' not found", room),
            HouseError::DeviceNotFound { room, device } => {
                write!(f, "device '{}' not found in room '{}'", device, room)
            }
        }
    }
}

impl Error for HouseError {}
