// A test's wait for a thing another process or thread does (477 T679). WHY: tests' own poll loops (`while !done && now < deadline
// { sleep }`) left their sleep unreached when the thing was already done at the first look, a coverage red by timing alone - 4
// sites in lanes 481, 513 and 527 (477 T672, `docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md`).
// This one wait's own tests reach every line, so each caller is one line, covered whatever the timing.

use std::path::Path;
use std::time::{Duration, Instant};

// Whether `done` answered true within `bound`: a look first, then a sleep of `every` before each look again; a zero bound looks
// once. RED FIRST (477 T679): its three tests failed 3 of 3 on a stand-in answering false.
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
// directory `dir` stands and this process, the test's, lives. WHY (501 T41): a stand-in in a session of its own outlives a test that
// is killed or panics, and the gate it waits for is then never laid - ten such processes ran 10.5 h on 2026-12-21.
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
