// A runner that starts after a killed one ends the check that one left running before the tier's tree is moved, and a check that
// another live run refuses is asked again, never read as a red. Every process signaled here is one its test started.

use std::os::unix::process::CommandExt as _;
use std::process::{Command, Stdio};
use std::time::Duration;

use karo_os::signal::{send, Target, SIGKILL, SIGTERM};
use serde_json::json;

use super::super::leftover::{ended, ended_by, recorded};
use super::*;

fn record(w: &World) -> PathBuf {
    w.common.join("karo-lane/check-running.json")
}

// Whether the process runs: gone and a zombie are both no.
fn runs(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| !s.contains(") Z "))
}

// One step of the tier over one check, `rust-test`, run by `make`, `tree` called before each bringing of its tree.
fn stepped(
    w: &World,
    tree: &dyn Fn(),
    make: &dyn Fn(&Path, &str, &Path) -> i32,
) -> Result<bool, String> {
    let checks = ["rust-test".to_owned()];
    let brings = |c: &str| {
        tree();
        brought(&w.common, c)
    };
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &brings,
        make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None)
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.unrun_check_is_no_red.
#[test]
fn a_check_left_running_by_a_killed_runner_is_ended_before_the_tree_is_brought() {
    let w = World::new("leftover-ended");
    std::fs::create_dir_all(w.common.join("karo-lane")).unwrap();
    std::fs::write(
        w.root.join("Makefile"),
        "check-tier:\n\t@:\nlong:\n\t@sleep 30 & echo $$! > child; wait\n",
    )
    .unwrap();
    let attempt = w.root.join("attempt.log");
    std::thread::scope(|s| {
        let left = s.spawn(|| recorded(&w.common, &w.root, "long", &attempt));
        let child = || std::fs::read_to_string(w.root.join("child")).unwrap_or_default();
        while !(record(&w).is_file() && child().ends_with('\n')) {
            std::thread::sleep(Duration::from_millis(5));
        }
        let child: u32 = child().trim().parse().unwrap();
        assert!(runs(child));
        let gone = || assert!(!runs(child), "the tree brought under the leftover check");
        // nothing to promote: the step ends the leftover and goes no further
        assert_eq!(stepped(&w, &gone, &|_, _, _| 0), Ok(false));
        assert_ne!(left.join().unwrap(), 0);
    });
    let said = of(&w, "leftover").remove(0);
    assert_eq!(said["target"], "long");
    assert!(said["pids"].as_array().unwrap().len() >= 2, "{said}");
    assert!(!record(&w).exists());
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.unrun_check_is_no_red.
#[test]
fn a_check_is_recorded_while_it_runs_and_not_after() {
    let w = World::new("leftover-record");
    std::fs::create_dir_all(w.common.join("karo-lane")).unwrap();
    std::fs::write(
        w.root.join("Makefile"),
        "check-tier:\n\t@:\nshow:\n\t@until cat .git/karo-lane/check-running.json 2>/dev/null | grep '}'; do sleep 0.01; done\n",
    )
    .unwrap();
    let attempt = w.root.join("attempt.log");
    assert_eq!(recorded(&w.common, &w.root, "show", &attempt), 0);
    let shown = std::fs::read_to_string(&attempt).unwrap();
    assert!(shown.contains("\"target\":\"show\""), "{shown}");
    assert!(!record(&w).exists());
    // nothing recorded, nothing said
    assert_eq!(ended(&w.common), Ok(()));
    assert!(of(&w, "leftover").is_empty());
}

// A sleeper that ignores a TERM, in a group of its own whose leader has ended, standing in `at`; with it, the group.
fn stray(at: &Path) -> (u32, u32) {
    let mut c = Command::new("sh");
    c.args(["-c", "trap '' TERM; sleep 300 >/dev/null 2>&1 & echo $! $$"]);
    let out = c.current_dir(at).process_group(0).stderr(Stdio::null());
    let said = String::from_utf8(out.output().unwrap().stdout).unwrap();
    let (pid, group) = said.trim().split_once(' ').unwrap();
    (pid.parse().unwrap(), group.parse().unwrap())
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.unrun_check_is_no_red.
#[test]
fn what_a_dead_make_left_in_the_runner_s_group_is_ended_where_it_stands_in_the_tree() {
    let w = World::new("leftover-group");
    std::fs::create_dir_all(w.common.join("karo-lane")).unwrap();
    let (pid, group) = stray(&w.root);
    let (apart, elsewhere) = stray(Path::new("/"));
    let recorded = |group: u32| {
        let said = json!({"pid": group, "start": 1, "group": group, "tree": w.root, "target": "rust-changed"});
        std::fs::write(record(&w), said.to_string()).unwrap();
    };
    // a group whose processes stand outside the check's tree is not the check's
    recorded(elsewhere);
    assert_eq!(ended(&w.common), Ok(()));
    let stood = runs(apart);
    send(Target::Process(apart), SIGKILL);
    assert!(stood && !record(&w).exists());
    // one that outlives its signals stops the step, and the record stands for the next start
    recorded(group);
    let no = ended_by(&w.common, &[SIGTERM], Duration::ZERO).unwrap_err();
    assert!(no.contains(&format!("pid {pid}) did not end")), "{no}");
    assert!(runs(pid) && record(&w).exists());
    assert_eq!(
        ended_by(&w.common, &[SIGKILL], Duration::from_secs(60)),
        Ok(())
    );
    assert!(!runs(pid) && !record(&w).exists());
}

// The refusal `rustc/runlock.rs` prints, naming the run `pid`.
fn refusal(attempt: &Path, pid: u32) -> i32 {
    let said = format!(
        "{}`make x` (pid 2) is already running in this tree as pid {pid}, or stop it (`kill {pid}`) and run again.\n",
        karo_gate_rustc_base::RUN_REFUSED
    );
    std::fs::write(attempt, said).unwrap();
    2
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.unrun_check_is_no_red.
#[test]
fn a_check_refused_by_a_live_run_is_asked_again_once_it_has_ended() {
    let w = World::new("leftover-refused");
    let s = w.hand_in("b.txt");
    let holder = Command::new("sleep").arg("0.5").spawn().unwrap();
    let (holder, calls) = (RefCell::new(holder), RefCell::new(0));
    let make = |_: &Path, _: &str, attempt: &Path| {
        let pid = holder.borrow().id();
        *calls.borrow_mut() += 1;
        if *calls.borrow() == 1 {
            return refusal(attempt, pid);
        }
        assert!(!runs(pid), "asked again while its holder runs");
        assert_eq!(std::fs::read_to_string(attempt).unwrap(), "");
        0
    };
    assert_eq!(stepped(&w, &|| {}, &make), Ok(true));
    holder.borrow_mut().wait().unwrap();
    assert_eq!(*calls.borrow(), 2);
    assert_eq!(of(&w, "run").remove(0)["code"], 0);
    assert_eq!(of(&w, "check-refused").len(), 1);
    assert_eq!(w.tip(DEVELOP), s);
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.unrun_check_is_no_red.
#[test]
fn a_refusal_that_names_no_live_run_three_times_is_the_check_s_own_red() {
    let w = World::new("leftover-unheld");
    w.hand_in("b.txt");
    let mut dead = Command::new("true").spawn().unwrap();
    dead.wait().unwrap();
    let calls = RefCell::new(Vec::new());
    let make = |_: &Path, target: &str, attempt: &Path| {
        calls.borrow_mut().push(target.to_owned());
        refusal(attempt, dead.id())
    };
    stepped(&w, &|| {}, &make).unwrap();
    assert_eq!(of(&w, "run").remove(0)["code"], 2);
    assert!(calls.borrow().len() >= 3);
    assert!(of(&w, "check-refused").len() >= 2);
}
