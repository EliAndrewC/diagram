// A pre-warm's cargo that nothing reads or bounds (470 T84). On 2026-12-01 a pre-warm's cargo test build of `rust/guard` (pid
// 2879791, `diagram-backlog-t270`) sat in a futex wait from 17:24:46Z, no rustc under it and no cargo lock held, its stdout a pipe
// to the pre-warm's reader thread; the pre-warm was ended after 5h36m, but cargo is a process group of its own, so it ran on,
// orphaned, for 31 h more, and no record was written under `alive/`. So cargo's JSON goes to a file read after it ends, and each
// pre-warm first records and kills a marked build whose pre-warm is gone once it is older than the hung bound.

use std::path::Path;
use std::process::{Child, Command};
use std::time::Duration;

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

// A fake cargo that writes a build's JSON and leaves `piped` beside itself where a build's stdout is a pipe (its `--version`, which
// a key reads, is read through one, as it should be).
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
        .filter(|n| Path::new(n).extension().is_some_and(|x| x == "json"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn a_json_file_that_cannot_be_made_leaves_cargo_s_stdout_null_and_the_build_uncounted() {
    let (root, _) = fixture();
    let from = super::prewarm::handed_out(&root);
    let dir = scratch("prewarm-json-blocked");
    let world = lane_world(&root, PIPE_TELLING_CARGO, &dir);
    // a directory where this pre-warm's JSON file would go
    let json = world
        .target
        .join(format!("prewarm-{}.json", std::process::id()));
    std::fs::create_dir_all(&json).unwrap();
    let none = scratch("prewarm-json-blocked-proc");
    let said = run(
        &world,
        &since(&from),
        &knobs(Duration::from_secs(60), &none),
    );
    assert_eq!(said.code, 0, "{}", said.stdout);
    assert!(!world.target.join("piped").exists());
    let counted: Vec<serde_json::Value> = phases(&root)
        .iter()
        .filter(|l| l["step"] == STEP)
        .map(|l| l["compiled"].clone())
        .collect();
    assert!(
        !counted.is_empty() && counted.iter().all(|c| *c != 1),
        "{counted:?}"
    );
}

// `sleep 30` in a process group of its own, marked as the pre-warm `by`'s build.
fn marked(by: u32) -> Child {
    use std::os::unix::process::CommandExt as _;
    Command::new("sleep")
        .arg("30")
        .env(BY, by.to_string())
        .process_group(0)
        .spawn()
        .unwrap()
}

// A `/proc` that shows `pids` alone (and the machine's own tables), so a test never sweeps a real build.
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

// Did `child` end by a kill, within 10 s? (`poll::until`: every line covered whatever the timing, 477 T679)
fn killed(child: &mut Child) -> bool {
    let mut ended = None;
    let _ = l7r_shared::poll::until(Duration::from_secs(10), Duration::from_millis(10), || {
        ended = child.try_wait().unwrap();
        ended.is_some()
    });
    ended.is_some_and(|status| status.code().is_none())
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

// A `/proc` entry of `pid` under `dir`, written (not the kernel's): its environment `env` and a stat line naming `ppid` and a start
// at boot, so it is as old as the machine.
fn entry(dir: &Path, pid: u32, env: &[(&str, &str)], parent: u32) {
    let at = dir.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    let environ: String = env.iter().map(|(k, v)| format!("{k}={v}\0")).collect();
    std::fs::write(at.join("environ"), environ).unwrap();
    std::fs::write(
        at.join("stat"),
        format!("{pid} (sleep) S {parent}{}\n", " 0".repeat(18)),
    )
    .unwrap();
}

#[test]
fn a_sweep_skips_an_unmarked_or_unreadable_entry_reads_each_build_s_own_target_and_says_when_no_record_could_be_written(
) {
    let (root, from) = super::prewarm::moved_tree("b");
    let world = world_with(&root, "exit 0");
    // the records' directory cannot be made: a file stands where it goes
    let records = crate::rustc::alive::dir(&world);
    std::fs::create_dir_all(records.parent().unwrap()).unwrap();
    std::fs::write(&records, "").unwrap();
    let strays = scratch("prewarm-strays-written");
    proc_of(&strays, &[]);
    // the pre-warm each names, gone, and a parent no marked build is
    let (gone, parent) = (u32::MAX - 1, u32::MAX - 5);
    let by = gone.to_string();
    // unmarked, and marked with a stat no one can read: both passed over (no such pid runs, and none is killed)
    entry(&strays, u32::MAX - 2, &[("X", "1")], gone);
    std::fs::create_dir_all(strays.join((u32::MAX - 3).to_string())).unwrap();
    std::fs::write(
        strays.join((u32::MAX - 3).to_string()).join("environ"),
        format!("{BY}={by}\0"),
    )
    .unwrap();
    // two real builds stranded, one naming its own target directory and one the world's
    let mut own = marked(gone);
    let mut plain = marked(gone);
    let target = scratch("prewarm-strays-target");
    let target_s = target.to_string_lossy().into_owned();
    entry(
        &strays,
        own.id(),
        &[(BY, &by), ("CARGO_TARGET_DIR", &target_s)],
        parent,
    );
    entry(&strays, plain.id(), &[(BY, &by)], parent);
    let said = run(
        &world,
        &since(&from),
        &knobs(Duration::from_millis(50), &strays),
    );
    let (own_killed, plain_killed) = (killed(&mut own), killed(&mut plain));
    for child in [&mut own, &mut plain] {
        let _ = child.kill();
        let _ = child.wait();
    }
    // the sweep's own lines alone: the 50 ms bound holds the fake cargo's builds too, and under load one of them runs past it
    // and is killed as hung, its line ending "none written" as well (470 T91: 5 of 12 parallel runs red on that third line)
    let stranded = said
        .stdout
        .lines()
        .filter(|l| l.starts_with("prewarm: a stranded pre-warm build, pid "))
        .filter(|l| l.ends_with("read before the kill: none written"))
        .count();
    assert_eq!(stranded, 2, "{}", said.stdout);
    assert!(!said.stdout.contains(&format!("pid {} (", u32::MAX - 2)));
    assert!(!said.stdout.contains(&format!("pid {} (", u32::MAX - 3)));
    assert!(own_killed, "the build with its own target was not killed");
    assert!(
        plain_killed,
        "the build on the world's target was not killed"
    );
}
