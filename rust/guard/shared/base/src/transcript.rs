// The session's transcript read a piece at a time: from its end (`backward`), or by what it grew since the last reading (`grown`). What it
// says is `karo_os::transcript`; these two stay here because `karo_records` names neither, and `grown` reads `kept_file` (S164).

pub mod backward;
pub mod grown;
