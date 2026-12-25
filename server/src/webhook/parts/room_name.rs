use std::fmt::{Display, Formatter, Result};

pub struct RoomName {
    pub room_number: u64,
    pub has_host: bool,
}

impl Display for RoomName {
    fn fmt(&self, f: &mut Formatter) -> Result {
        let name = if self.has_host { "Personal" } else { "Worldwide" };
        write!(f, "{name} Room #{}", self.room_number)
    }
}
