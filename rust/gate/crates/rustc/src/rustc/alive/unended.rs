// THE TESTS STILL RUNNING, BY THEIR FULL NAMES (497 T10, its plan review): libtest names a test's thread after the test, but the
// kernel cuts the name to 15 bytes (`flow::tests::la`, which begins a dozen of the lane crate's tests), and libtest's per-test times
// name only the tests that ended - a test that never ends was named in full nowhere. So each process under the run whose program is
// the run's own or a test binary of cargo's (`deps/`) is asked for its list of tests: that program, read from `/proc/<pid>/exe`, run
// from the process's own directory with its own words but those that shape its output (`--list --format terse`). A test is still
// running where a running thread's cut name begins its name and the run's output so far (libtest's pretty lines, which both test paths
// ask for) has not reported it ended. A test not yet started whose name a running thread's begins is counted too: a run past its bound
// with tests still queued names them beside the one it waits on. Label: the algorithmically easier route.

use std::path::Path;
use std::process::{Command, Stdio};

// The words of a test program's run that shape its output and filter none of its tests, each with how many words after it go with
// it; a `--word=value` form is dropped whole.
// PROCESS: NONE (libtest's own words, read from its `--help`)
const NOT_FILTERS: [(&str, usize); 9] = [
    ("-Z", 1),
    ("--report-time", 0),
    ("-q", 0),
    ("--quiet", 0),
    ("--format", 1),
    ("--test-threads", 1),
    ("--nocapture", 0),
    ("--show-output", 0),
    ("--color", 1),
];

// The full names of the tests of `pids` still running, as `said` (the run's output so far) leaves them, read from `proc`; `program`
// the run's own program.
pub(super) fn unended(proc: &Path, pids: &[u32], program: &str, said: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for pid in pids {
        let at = proc.join(pid.to_string());
        let cut = cut_names(&at, *pid);
        let exe = std::fs::read_link(at.join("exe")).unwrap_or_default();
        let ours = exe == Path::new(program) || exe.parent().is_some_and(|d| d.ends_with("deps"));
        if cut.is_empty() || !ours {
            continue;
        }
        for name in listed(&at, &exe) {
            let begun = cut.iter().any(|c| name.starts_with(c.as_str()));
            if begun && !ended(said, &name) && !found.contains(&name) {
                found.push(name);
            }
        }
    }
    found
}

// The names of a process's threads but its first, as the kernel keeps them.
fn cut_names(at: &Path, pid: u32) -> Vec<String> {
    super::entries(&at.join("task"))
        .into_iter()
        .filter(|t| *t != pid)
        .filter_map(|t| {
            let name =
                std::fs::read_to_string(at.join("task").join(t.to_string()).join("comm")).ok()?;
            Some(name.trim_end().to_owned()).filter(|n| !n.is_empty())
        })
        .collect()
}

// Whether libtest's pretty output `said` reports `name` ended: its line `test <name> ... <result>`. A run of one test thread prints
// `test <name> ... ` as the test starts, its result only at its end.
fn ended(said: &str, name: &str) -> bool {
    let head = format!("test {name} ... ");
    said.lines()
        .any(|l| l.strip_prefix(&head).is_some_and(|r| !r.trim().is_empty()))
}

// The tests `exe` lists with the words of the process at `at`, from its directory; none where it cannot be run.
fn listed(at: &Path, exe: &Path) -> Vec<String> {
    let cmdline = std::fs::read_to_string(at.join("cmdline")).unwrap_or_default();
    let mut words = Vec::new();
    let mut skip = 0;
    for w in cmdline.split('\0').skip(1).filter(|w| !w.is_empty()) {
        if skip > 0 {
            skip -= 1;
        } else if let Some((_, n)) = NOT_FILTERS.iter().find(|(f, _)| *f == w) {
            skip = *n;
        } else if !NOT_FILTERS
            .iter()
            .any(|(f, _)| w.starts_with(&format!("{f}=")))
        {
            words.push(w.to_owned());
        }
    }
    let mut command = Command::new(exe);
    if let Ok(cwd) = std::fs::read_link(at.join("cwd")) {
        command.current_dir(cwd);
    }
    let out = command
        .args(&words)
        .args(["--list", "--format", "terse"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.strip_suffix(": test").map(str::to_owned))
        .collect()
}
