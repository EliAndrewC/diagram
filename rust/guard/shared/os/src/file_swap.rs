// A file's text replaced without waiting for the disk.
//
// Two ordinary ways of replacing a file make ext4 write the new text to the disk before the call returns: a rename over a file that is there,
// and a close after a truncate (its `auto_da_alloc`). On a busy disk that takes seconds, and a hook that holds a lock meanwhile makes every
// other tree's hook wait behind it. Measured on this project's disk on 2026-12-25, the ways by turns: a rename of 10.5 MB took a median of
// 159 ms and at the most 4.8 s, the exchange 42 and 105 ms; 60 bytes written after a truncate took at the most 2.5 s, and in place 7 ms
// (`docs/process/STOP_HOOKS_TIME_BUDGET/history.md`).
//
// What it gives up: if the whole machine stops within about half a minute of the write, the file can be found empty, where a rename would
// have left the old text or the new. So it is for state that is read leniently and made again, never for a record kept for good.

use std::ffi::CString;
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

extern "C" {
    fn renameat2(
        from_dir: i32,
        from: *const std::ffi::c_char,
        to_dir: i32,
        to: *const std::ffi::c_char,
        flags: u32,
    ) -> i32;
}
// `AT_FDCWD`: a relative path is read from the working directory.
// PROCESS: NONE
const HERE: i32 = -100;
// `RENAME_EXCHANGE`: each name takes the other's file, in one step.
// PROCESS: NONE
const EXCHANGE: u32 = 2;

// The files at `a` and `b` exchanged, both of which must be there.
fn exchanged(a: &Path, b: &Path) -> std::io::Result<()> {
    let a = CString::new(a.as_os_str().as_bytes())?;
    let b = CString::new(b.as_os_str().as_bytes())?;
    // SAFETY: both names are NUL-terminated and outlive the call, which writes to neither
    if unsafe { renameat2(HERE, a.as_ptr(), HERE, b.as_ptr(), EXCHANGE) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

// `path` made to hold `bytes`, in one step: a reader that takes no lock sees the old text or the new, never a part of one. The new text goes
// to a file beside it, which is exchanged with `path` and then holds the old text and is removed. Where there is nothing at `path` to
// exchange with, or the file system knows no exchange, the file is renamed into place.
//
// # Errors
//
// The file cannot be written or put in place; `path` is then as it was.
pub fn put(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    // PROCESS: NONE - two files one process writes at once never share a name
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let new = path.with_extension(format!(
        "{}.{}.tmp",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    let placed = std::fs::write(&new, bytes).and_then(|()| {
        // an exchange would take a directory for a file, where a rename refuses it
        if path.is_file() && exchanged(&new, path).is_ok() {
            return Ok(());
        }
        std::fs::rename(&new, path)
    });
    // the old text after an exchange, a part of the new one after a failure, nothing after a rename
    let _ = std::fs::remove_file(&new);
    placed
}

// The first line of `path` made `line`, written over what stands there with no truncate, for a small state that only its own session
// writes and that is read by its first line alone. The line is filled with spaces to `width`, so one no longer than `width` always covers the
// one before it whole.
//
// # Errors
//
// The file cannot be opened or written.
pub fn first_line(path: &Path, line: &str, width: usize) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    file.write_all(format!("{line:<width$}\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::{first_line, put};

    // Catches a swap that loses or mixes the texts, leaves its second file behind, fails where the file is new, or takes a failure for a write.
    #[test]
    fn a_file_is_put_whole_whether_or_not_one_stood_there_and_nothing_is_left_beside_it() {
        let dir = crate::tempdir::TempDir::new("file-swap");
        let path = dir.path().join("state.json");
        for text in ["first", "a longer second", "3"] {
            put(&path, text.as_bytes()).unwrap();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        }
        assert!(put(&dir.path().join("none/x"), b"x").is_err());
        assert!(put(&path.join("x"), b"x").is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "3");
        // a directory is not a file's text, and is left where it is
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).unwrap();
        assert!(put(&sub, b"x").is_err() && sub.is_dir());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    // Catches a shorter line that leaves the end of the longer one before it readable, and a file cut to nothing on its way.
    #[test]
    fn a_first_line_covers_a_longer_one_before_it() {
        let dir = crate::tempdir::TempDir::new("first-line");
        let path = dir.path().join("w");
        first_line(&path, "1766699999999 12 6 101010", 40).unwrap();
        first_line(&path, "5 1 3 1", 40).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().next().unwrap().trim_end(), "5 1 3 1");
        assert_eq!(text.len(), 41);
        assert!(first_line(&dir.path().join("no/w"), "x", 4).is_err());
    }
}
