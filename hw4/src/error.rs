use std::error::Error;
use std::fmt;
use std::io;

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

#[derive(Debug)]
pub enum DeviceError {
    Io(io::Error),
    BadResponse(String),
    NoData,
}

impl fmt::Display for DeviceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceError::Io(e) => write!(f, "connection error: {}", e),
            DeviceError::BadResponse(r) => write!(f, "bad response from device: '{}'", r),
            DeviceError::NoData => write!(f, "no data from device yet"),
        }
    }
}

impl Error for DeviceError {}

impl From<io::Error> for DeviceError {
    fn from(e: io::Error) -> Self {
        DeviceError::Io(e)
    }
}
