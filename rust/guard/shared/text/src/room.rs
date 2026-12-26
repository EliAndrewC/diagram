// The room a text has for the values put in where it names a variable, so that a variable built from itself does not grow without end:
// `p=$p$p` sixty times over is one short command whose last value no machine holds (S1833). Each reader that puts a value in asks here
// first, and leaves the name written where there is no room.

// The most bytes of values one text takes in: a knob, past any path or message seen.
// PROCESS: GUESS
pub const PUT_IN: usize = 64 << 10;

pub struct Room(usize);

impl Default for Room {
    fn default() -> Self {
        Self(PUT_IN)
    }
}

impl Room {
    // Whether `bytes` more fit, which are then taken.
    pub fn fits(&mut self, bytes: usize) -> bool {
        let left = self.0.checked_sub(bytes);
        self.0 = left.unwrap_or(self.0);
        left.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{Room, PUT_IN};

    // Catches a value put in past the bound, and one too long taking the room of the next.
    #[test]
    fn a_value_is_put_in_only_where_there_is_room() {
        let mut room = Room::default();
        let asked = [1, PUT_IN, PUT_IN - 1, 1, 0];
        assert_eq!(
            asked.map(|b| room.fits(b)),
            [true, false, true, false, true]
        );
    }
}
