// Whether two files are one program, asked by a process that lives past its build: the lane's runner (`lane_batch`'s `built.rs`) and the
// coordinator's watchdog (`lane_watch`'s `watchdog/restart.rs`).

use std::path::Path;

// The file this process runs, by the kernel's link: it opens even once the path it was started from is gone.
pub const RUNNING: &str = "/proc/self/exe";

// Whether the files `a` and `b` hold the same program: one inode, else one size and the same bytes. A file that cannot be read is
// not the same.
#[must_use]
pub fn same_program(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let (Ok(x), Ok(y)) = (std::fs::metadata(a), std::fs::metadata(b)) else {
        return false;
    };
    (x.dev(), x.ino()) == (y.dev(), y.ino())
        || (x.len() == y.len() && same_bytes(a, b).unwrap_or(false))
}

// Whether two files of one size hold the same bytes, read a piece at a time: a build is 75 MB.
fn same_bytes(a: &Path, b: &Path) -> std::io::Result<bool> {
    use std::io::Read as _;
    let (mut a, mut b) = (std::fs::File::open(a)?, std::fs::File::open(b)?);
    let (mut x, mut y) = (vec![0; 1 << 16], vec![0; 1 << 16]);
    loop {
        let n = a.read(&mut x)?;
        if n == 0 {
            return Ok(true);
        }
        b.read_exact(&mut y[..n])?;
        if x[..n] != y[..n] {
            return Ok(false);
        }
    }
}

#[cfg(test)]
mod tests;
