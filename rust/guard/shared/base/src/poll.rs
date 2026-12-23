// A test's wait for a thing that another process or thread does. A poll loop written out in a test leaves its sleep unreached where
// the thing is already done at the first look, so whether that line is covered hangs on timing. The loop here has tests of its own
// that reach every line, and each caller is one line, covered whatever the timing.

use std::path::Path;
use std::time::{Duration, Instant};

// Whether `done` answered true within `bound`: a look first, then a sleep of `every` before each look again; a zero bound looks
// once.
pub fn until(bound: Duration, every: Duration, mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + bound;
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(every);
    }
}

// The shell condition a test's stand-in loops under beside its own (`until [ -e gate ] || ! {it}; do ...`): true while the test's
// directory `dir` stands and this process, the test's, lives. Without it a stand-in in a session of its own outlives a test that is
// killed or panics, and loops for a gate that is never laid.
#[must_use]
pub fn stands(dir: &Path) -> String {
    stands_by(dir, std::process::id())
}

fn stands_by(dir: &Path, pid: u32) -> String {
    format!("{{ [ -d '{}' ] && [ -d /proc/{pid} ]; }}", dir.display())
}

// Whether a process other than this one is at work whose command line names `text`: what a test asks of its own directory's path, to
// know that nothing it started outlived it.
#[must_use]
pub fn named(text: &str) -> bool {
    let own = std::process::id().to_string();
    let procs = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    procs
        .filter(|p| p.file_name().to_string_lossy() != own)
        .filter_map(|p| std::fs::read(p.path().join("cmdline")).ok())
        .any(|line| String::from_utf8_lossy(&line).contains(text))
}

#[cfg(test)]
mod tests;
