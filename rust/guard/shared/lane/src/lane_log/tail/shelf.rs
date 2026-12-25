// The rows of one log, shared between the runner's threads and added to while they are read. A reader holds its rows for as long as a
// sweep's git calls take, and the log grows meanwhile; a plain shared list is copied whole by an append that meets a holder, over 100 MB
// each time. Here the rows stand in one allocation with room to spare: an append writes past the last row, and each reader keeps the
// length it was given.

use std::cell::UnsafeCell;
use std::ptr::NonNull;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

// The rows a new shelf has room for past those it is made with, at least; a longer one an eighth of its length. GUESS: a day of the lane's
// lines and more, 72 bytes each.
// PROCESS: GUESS
const ROOM: usize = 1024;

// The allocation. Its rows are only ever added to, under `adding`, and never moved: no push passes the capacity it was made with.
#[derive(Default)]
struct Shelf {
    rows: UnsafeCell<Vec<Value>>,
    adding: Mutex<()>,
}

// SAFETY: `rows` is touched only by [`Shelf::add`], which holds `adding`, and by an owner of the whole shelf; a reader reads the rows below
// its own length through the pointer it was given, which `add` neither moves nor writes
unsafe impl Sync for Shelf {}

impl Shelf {
    // `more` added after the first `len` rows; given back where the shelf holds others there already, or has no room.
    fn add(&self, len: usize, more: Vec<Value>) -> Result<(), Vec<Value>> {
        let _adding = self.adding.lock().unwrap_or_else(PoisonError::into_inner);
        // SAFETY: the lock makes this the one reference to the list itself; the readers hold pointers to rows below `len`
        let rows = unsafe { &mut *self.rows.get() };
        if rows.len() != len || rows.capacity() - len < more.len() {
            return Err(more);
        }
        rows.extend(more);
        Ok(())
    }
}

// A reading of a shelf: its first `len` rows. A clone shares them.
#[derive(Clone)]
pub(super) struct Shelved {
    shelf: Arc<Shelf>,
    at: NonNull<Value>,
    len: usize,
}

// SAFETY: a reading only reads its rows, which are never written again and live as long as its shelf
unsafe impl Send for Shelved {}
// SAFETY: as for `Send`
unsafe impl Sync for Shelved {}

impl From<Vec<Value>> for Shelved {
    fn from(mut rows: Vec<Value>) -> Self {
        let len = rows.len();
        // the pointer is taken from the list as one to write by, so that a later push through the list leaves it good
        let at = NonNull::new(rows.as_mut_ptr()).unwrap_or(NonNull::dangling());
        let shelf = Arc::new(Shelf {
            rows: UnsafeCell::new(rows),
            adding: Mutex::default(),
        });
        Self { shelf, at, len }
    }
}

impl std::ops::Deref for Shelved {
    type Target = [Value];
    fn deref(&self) -> &[Value] {
        // SAFETY: the shelf is held, and its first `len` rows were written before this reading was made and are never moved or written since
        unsafe { std::slice::from_raw_parts(self.at.as_ptr(), self.len) }
    }
}

impl Shelved {
    // This reading with `more` after it, on the same shelf where there is room. Else on a new one, its rows moved where no other reading
    // holds them, and copied where one does.
    pub(super) fn with(self, more: Vec<Value>) -> Self {
        let len = self.len + more.len();
        let Err(more) = self.shelf.add(self.len, more) else {
            return Self { len, ..self };
        };
        let room = ROOM.max(len / 8);
        let mut rows = match Arc::try_unwrap(self.shelf) {
            Ok(own) => own.rows.into_inner(),
            Err(shelf) => {
                let held = Self { shelf, ..self };
                let mut rows = Vec::with_capacity(len + room);
                rows.extend_from_slice(&held);
                rows
            }
        };
        rows.truncate(self.len);
        rows.reserve_exact(more.len() + room);
        rows.extend(more);
        rows.into()
    }

    // Whether another reading holds the same shelf.
    #[cfg(test)]
    pub(super) fn beside(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.shelf, &other.shelf)
    }
}

#[cfg(test)]
mod tests;
