// flock(2) itself, asked of an open file with no program started for it. The lock is the open file's, as the one `flock(1)` takes on a
// descriptor handed to it is, so a shell's takers and these see each other's.
//
// The module's one use of `unsafe`: `flock(2)` from the C library std already links, `File::try_lock` being newer than this toolchain.

use std::fs::File;
use std::os::unix::io::AsRawFd as _;

extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
}
// A shared lock, which other shared ones pass.
// PROCESS: NONE
pub const LOCK_SH: i32 = 1;
// A lock held alone.
// PROCESS: NONE
pub const LOCK_EX: i32 = 2;
// Not waited for.
// PROCESS: NONE
pub const LOCK_NB: i32 = 4;
// The lock let go, for every copy of the open file.
// PROCESS: NONE
pub const LOCK_UN: i32 = 8;

// Whether `file` was given `op`: false where another holds the lock and `op` does not wait for it.
//
// # Errors
//
// The file cannot be locked at all, which is never read as the lock held.
pub fn asked(file: &File, op: i32) -> std::io::Result<bool> {
    // SAFETY: flock(2) on a descriptor this process holds open touches no memory
    if unsafe { flock(file.as_raw_fd(), op) } == 0 {
        return Ok(true);
    }
    let e = std::io::Error::last_os_error();
    if e.kind() == std::io::ErrorKind::WouldBlock {
        Ok(false)
    } else {
        Err(e)
    }
}

#[cfg(test)]
mod tests {
    use super::{asked, LOCK_EX, LOCK_NB, LOCK_SH, LOCK_UN};
    use std::fs::File;

    // Catches a lock the shell's `flock(1)` would not see, a held lock read as an error, and an error read as a held lock.
    #[test]
    fn a_lock_is_seen_by_flock_1_and_a_file_that_cannot_be_locked_is_an_error() {
        let dir = crate::tempdir::TempDir::new("os-lock");
        let path = dir.path().join("lock");
        let mine = File::create(&path).unwrap();
        let other = File::open(&path).unwrap();
        assert!(asked(&mine, LOCK_EX | LOCK_NB).unwrap());
        assert!(!asked(&other, LOCK_SH | LOCK_NB).unwrap());
        let shell = || {
            let mut cmd = std::process::Command::new("flock");
            cmd.arg("-n").arg(&path).arg("true");
            cmd.status().unwrap().success()
        };
        assert!(!shell());
        assert!(asked(&mine, LOCK_UN).unwrap());
        assert!(shell());
        assert!(asked(&other, LOCK_SH | LOCK_NB).unwrap());
        // no operation flock(2) knows
        assert!(asked(&mine, 0).is_err());
    }
}
