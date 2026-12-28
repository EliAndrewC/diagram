// The gate's shared core: what every other gate crate reads - the reply a subcommand gives, a file's content id, the difference
// of two texts, the records the gate's shell writes (`logs`), and small readers several tools share. The `testkit` feature
// carries the test helpers the other crates' tests build on.

pub mod blobs;
pub mod build;
pub mod change_kind;
pub mod checks;
pub mod checks_door;
pub mod codeid;
pub mod cohort;
pub mod delta_base;
pub mod difflib;
pub mod logs;
pub mod make_files;
pub mod measure;
pub mod own_tool;
pub mod page_queue;
pub mod pending_message;
pub mod plan;
pub mod program;
pub mod quoted;
pub mod record;
pub mod regresses;
pub mod scatter;
pub mod split_doc;
pub mod via_make;
pub mod word_origin;
// A child's start made again where it failed for a passing reason; the landing's and the lane's git calls, this crate's own git
// readers and the tests' start through it. Why, and how many tries: `rust/guard/shared/os/src/spawn.rs` and
// `docs/process/audits/spawn-tries.md`.
pub use l7r_os::spawn;
// A feature's directory, by the one lookup; it lives in `l7r_records` so that the guard's callers ask it too.
pub use l7r_records::features::spec_dir;

// Whether this process had given its freed memory back by the time a child it waits on looked: 64 MB allocated and freed below
// a live block, then `wait` runs the shell script it is given by the path under test and returns what it printed, this
// process's own `RssAnon` line read by the child.
//
// The figure is the whole process's, and so is what `l7r_os::arena::settle`, which gives the memory back, holds its next trim
// to, so tests running beside this one would move both: the test is run again alone, in a child marked [`ALONE`], and is
// measured there.
//
// # Panics
//
// Where `wait` returns no such line, or this test binary cannot be run.
#[cfg(any(test, feature = "testkit"))]
pub fn given_back(wait: impl FnOnce(&str) -> String) -> bool {
    let thread = std::thread::current();
    let test = thread.name().unwrap_or("main");
    // the mark: a run made here never makes another. libtest can give the child's test a thread of its own name too, so without
    // the mark the test would start itself without end
    if test != "main" && std::env::var_os(ALONE).is_none() {
        return alone(test);
    }
    let kb = |said: &str| -> usize {
        let line = said.lines().find(|l| l.starts_with("RssAnon")).unwrap();
        line.split_whitespace().nth(1).unwrap().parse().unwrap()
    };
    let held: Vec<Vec<u8>> = (0..65_536).map(|_| vec![1; 1000]).collect();
    let pin = std::hint::black_box(vec![1_u8; 1000]);
    let before = kb(&std::fs::read_to_string("/proc/self/status").unwrap());
    drop(held);
    let after = kb(&wait("grep RssAnon /proc/$PPID/status"));
    drop(pin);
    after + 32 * 1024 < before
}

// Set in the run [`alone`] makes, so that no copy makes another: libtest names a test's thread after it even on one thread, so the
// thread's name alone does not tell a copy.
#[cfg(any(test, feature = "testkit"))]
const ALONE: &str = "L7R_TEST_ALONE";

// Whether `test`, a test's full name, passes in a run of this test binary that holds it alone; a name it holds no test of is false.
//
// # Panics
//
// In such a run itself: a child starts no child.
#[cfg(any(test, feature = "testkit"))]
fn alone(test: &str) -> bool {
    assert!(std::env::var_os(ALONE).is_none(), "a run alone starts none");
    let mut run = std::process::Command::new(std::env::current_exe().unwrap());
    run.args(["--exact", test, "--test-threads=1"]);
    let ran = spawn::output(run.env(ALONE, "1")).unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    // shown by libtest where the test is red: why its run alone was, a kill of it from outside included
    println!(
        "{test} alone: {}\n{said}{}",
        ran.status,
        String::from_utf8_lossy(&ran.stderr)
    );
    ran.status.success() && said.contains("ok. 1 passed")
}

#[cfg(any(test, feature = "testkit"))]
pub mod lane_steps;

// The fixtures the gate crates' tests share: a repository, and the main checkout's layout.
#[cfg(any(test, feature = "testkit"))]
pub mod ci {
    pub mod fixtures;
    pub mod layout_world;
}

// What a subcommand answered: the text for stdout and for stderr, and the exit code.
#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

// Write an executable a test will run, the file written by a child process.
//
// A thread that forks in another test copies every open descriptor until its child execs, so a
// script this process has just written can still be open for writing in that child and running
// it fails with "Text file busy". `install` holds the only descriptor that writes the file, and
// it has exited by the time this returns.
//
// # Panics
//
// Where the draft cannot be written, installed or removed.
#[cfg(any(test, feature = "testkit"))]
pub fn write_executable(path: &std::path::Path, text: &str) {
    let draft = path.with_extension("draft");
    std::fs::write(&draft, text).unwrap();
    let done = std::process::Command::new("install")
        .args(["-m", "755"])
        .arg(&draft)
        .arg(path)
        .status();
    assert!(done.unwrap().success());
    std::fs::remove_file(&draft).unwrap();
}

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod kit_tests;

#[cfg(test)]
mod tests {
    #[test]
    fn an_executable_is_written_whole() {
        let dir = crate::checks::scratch("core-exec");
        let path = dir.join("run.sh");
        super::write_executable(&path, "#!/bin/sh\necho ok\n");
        let out = std::process::Command::new(&path).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), "ok\n");
    }
}
