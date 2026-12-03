//! A pre-warm's cargo that nothing reads or bounds (470 T84). On 2026-12-01 a pre-warm's cargo test build of `rust/guard` (pid
//! 2879791, `diagram-backlog-t270`) sat in a futex wait from 17:24:46Z, no rustc under it and no cargo lock held, its stdout a pipe
//! to the pre-warm's reader thread; the pre-warm was ended after 5h36m, but cargo is a process group of its own, so it ran on,
//! orphaned, for 31 h more, and no record was written under `alive/`. So cargo's JSON goes to a file read after it ends, and each
//! pre-warm first records and kills a marked build whose pre-warm is gone once it is older than the hung bound.

use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use super::alone::{fixture, lane_world};
use super::phases::phases;
use super::world_with;
use crate::checks::scratch;
use crate::rustc::prewarm::{run, Knobs, BY, STEP};

fn knobs(hung: Duration, strays: &Path) -> Knobs {
    Knobs {
        poll: Duration::from_millis(10),
        ceiling: Duration::from_secs(60),
        proc_root: "/proc".into(),
        lock_s: 30.0,
        hung,
        strays: strays.to_path_buf(),
    }
}

fn since(commit: &str) -> Vec<String> {
    vec!["--since".to_owned(), commit.to_owned()]
}

/// A fake cargo that writes a build's JSON and leaves `piped` beside itself where a build's stdout is a pipe (its `--version`, which
/// a key reads, is read through one, as it should be).
const PIPE_TELLING_CARGO: &str = r#"case "$*" in
  *message-format=json*)
    [ -p /dev/stdout ] && : > "$(dirname "$0")/piped"
    echo '{"reason":"compiler-artifact","package_id":"a 0.1","fresh":false}'
    echo '{"reason":"build-finished","success":true}';;
esac
exit 0"#;

#[test]
fn cargo_s_json_goes_to_a_file_read_after_it_ends_never_a_pipe() {
    let (root, _) = fixture();
    let from = super::prewarm::handed_out(&root);
    let dir = scratch("prewarm-json-file");
    let world = lane_world(&root, PIPE_TELLING_CARGO, &dir);
    let none = scratch("prewarm-json-file-proc");
    let said = run(
        &world,
        &since(&from),
        &knobs(Duration::from_secs(60), &none),
    );
    assert_eq!(said.code, 0, "{}", said.stdout);
    assert!(
        !world.target.join("piped").exists(),
        "cargo's stdout was a pipe"
    );
    // still counted from the JSON, and the file it was read from is gone
    let counted: Vec<serde_json::Value> = phases(&root)
        .iter()
        .filter(|l| l["step"] == STEP)
        .map(|l| l["compiled"].clone())
        .collect();
    assert_eq!(counted, [1, 1, 1].map(serde_json::Value::from));
    let left: Vec<String> = std::fs::read_dir(&world.target)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".json"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

/// `sleep 30` in a process group of its own, marked as the pre-warm `by`'s build.
fn marked(by: u32) -> Child {
    use std::os::unix::process::CommandExt as _;
    Command::new("sleep")
        .arg("30")
        .env(BY, by.to_string())
        .process_group(0)
        .spawn()
        .unwrap()
}

/// A `/proc` that shows `pids` alone (and the machine's own tables), so a test never sweeps a real build.
fn proc_of(dir: &Path, pids: &[u32]) {
    for name in ["uptime", "loadavg", "locks"] {
        std::os::unix::fs::symlink(Path::new("/proc").join(name), dir.join(name)).unwrap();
    }
    for pid in pids {
        std::os::unix::fs::symlink(
            Path::new("/proc").join(pid.to_string()),
            dir.join(pid.to_string()),
        )
        .unwrap();
    }
}

/// Did `child` end by a kill, within 10 s?
fn killed(child: &mut Child) -> bool {
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(10) {
        if let Some(status) = child.try_wait().unwrap() {
            return status.code().is_none();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

#[test]
fn a_marked_build_whose_pre_warm_is_gone_is_recorded_and_killed_past_the_hung_bound_and_one_still_owned_is_left(
) {
    let (root, from) = super::prewarm::moved_tree("a");
    let world = world_with(&root, "exit 0");
    // a pre-warm gone: a pid that ran and ended
    let mut gone = Command::new("true").spawn().unwrap();
    let dead = gone.id();
    gone.wait().unwrap();
    let mut stranded = marked(dead);
    // one whose pre-warm is alive: this test process is its parent, and the pid it names
    let mut owned = marked(std::process::id());
    let strays = scratch("prewarm-strays");
    proc_of(&strays, &[stranded.id(), owned.id()]);
    std::thread::sleep(Duration::from_millis(100));
    // inside the bound: nothing is touched
    let first = run(
        &world,
        &since(&from),
        &knobs(Duration::from_secs(600), &strays),
    );
    assert!(!first.stdout.contains("stranded"), "{}", first.stdout);
    assert!(stranded.try_wait().unwrap().is_none());
    // past it: the stranded one is read into `alive/` and killed, the owned one left
    let second = run(
        &world,
        &since(&from),
        &knobs(Duration::from_millis(50), &strays),
    );
    let head = format!("prewarm: a stranded pre-warm build, pid {} (its pre-warm, pid {dead}, gone), ran past 0 s (L7R_PREWARM_HUNG) and was killed; read before the kill: ", stranded.id());
    let at = second
        .stdout
        .find(&head)
        .unwrap_or_else(|| panic!("{}", second.stdout))
        + head.len();
    let path = second.stdout[at..].lines().next().unwrap();
    let record = std::fs::read_to_string(path).unwrap_or_else(|_| panic!("no record at {path}"));
    assert!(
        record.starts_with(&format!(
            "=== prewarm: a stranded build, its pre-warm (pid {dead}) gone: pid {}",
            stranded.id()
        )),
        "{record}"
    );
    assert!(
        record.contains(" wchan ") && record.contains("=== cargo's locks"),
        "{record}"
    );
    assert!(killed(&mut stranded), "the stranded build was not killed");
    assert!(
        owned.try_wait().unwrap().is_none(),
        "a build its pre-warm still owns was killed"
    );
    let _ = owned.kill();
    let _ = owned.wait();
}
