// A stopped landing stops its runs: the landings of a tree found, the TERM sent, and the handler's work in a child of the test.

use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use karo_gate_core::ci::fixtures::{put, scratch};

use crate::HandHold as _;

use super::{
    catch_term, ended, hold, kill_group, landing_pids, release, stop, stop_within, stopped,
};

// A hold that counts the stopped landings' lifts it is asked, and nothing else.
#[derive(Default)]
struct Lifts(std::cell::Cell<u32>);

impl crate::HandHold for Lifts {
    fn place(&self, _: &str) {}
    fn lift(&self) {}
    fn lift_stopped(&self) {
        self.0.set(self.0.get() + 1);
    }
}

// The stopped landings' hold answers no moot: the default's refusal, its own copy reached.
#[test]
fn the_stopped_landing_s_hold_refuses_a_moot() {
    let said = crate::HandHold::moot(&Lifts::default(), "r9", "x");
    assert_eq!(said.code, 2, "{}", said.stderr);
}

// A `stop` that prints nothing a test reads.
fn quiet(_: &str) {}

// The process is gone, or a zombie no one has reaped yet: either way, stopped.
fn ended_or_zombie(pid: u32) -> bool {
    !std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .unwrap_or_default()
        .contains(" S ")
}

// A fake `/proc` entry: its command line and its working directory.
fn entry(proc: &Path, pid: &str, cmdline: &[&str], cwd: &Path) {
    let d = proc.join(pid);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("cmdline"), cmdline.join("\0") + "\0").unwrap();
    std::os::unix::fs::symlink(cwd, d.join("cwd")).unwrap();
}

#[test]
fn the_tree_s_landings_are_the_land_processes_working_in_it() {
    quiet("unused");
    let dir = scratch("stop-pids");
    let (proc, root, other) = (dir.join("proc"), dir.join("root"), dir.join("other"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    entry(
        &proc,
        "999999999",
        &["/t/karo-gate", "land", "449", "T1"],
        &root,
    );
    entry(&proc, "11", &["sh", "-c", "karo-gate land 449 T1"], &root);
    entry(&proc, "12", &["/t/karo-gate", "land", "449"], &other);
    entry(&proc, "13", &["/t/karo-gate", "stamp"], &root);
    // the lane program's step that runs a landing is one; the land program's own process, which asked it, is not
    entry(
        &proc,
        "999999998",
        &["/t/karo-gate-lane", "lane-step", "land-held", "/r"],
        &root,
    );
    entry(&proc, "16", &["/t/karo-gate-land", "land", "449"], &root);
    entry(
        &proc,
        "17",
        &["/t/karo-gate-lane", "lane-step", "moot", "/r"],
        &root,
    );
    entry(
        &proc,
        &std::process::id().to_string(),
        &["/t/karo-gate", "land"],
        &root,
    );
    put(&proc, "self/cmdline", "x");
    std::fs::create_dir_all(proc.join("14")).unwrap();
    put(&proc, "+15/cmdline", "x");
    assert_eq!(landing_pids(&root, &proc), vec![999_999_998, 999_999_999]);
    assert!(landing_pids(&root, &dir.join("none")).is_empty());
    let mut said = Vec::new();
    // with no landing stopped, no hold is lifted
    let lifted = Lifts::default();
    assert_eq!(
        stop(
            &root,
            &dir.join("none"),
            &mut |l| said.push(l.to_owned()),
            &lifted
        ),
        Ok(0)
    );
    // a landing's own place and lift are no stopped landing's lift
    lifted.place("x");
    lifted.lift();
    assert_eq!(lifted.0.get(), 0);
    assert_eq!(
        said,
        vec![format!(
            "land-stop: no landing running in {}",
            root.display()
        )]
    );
    // pid 999999999 is no process here: the stop fails, and a stop that fails lifts no hold
    let none = Lifts::default();
    assert!(stop(&root, &proc, &mut quiet, &none).is_err());
    assert_eq!(none.0.get(), 0);
}

#[test]
fn a_running_landing_is_sent_term() {
    let dir = scratch("stop-term");
    let root = dir.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let mut child = Command::new("sleep").arg("30").spawn().unwrap();
    let proc = dir.join("proc");
    entry(
        &proc,
        &child.id().to_string(),
        &["/t/karo-gate", "land"],
        &root,
    );
    let mut said = Vec::new();
    // the stopped landing's hold is lifted once it has ended: its fake `/proc` entry holds no `stat`, so it reads ended
    let lifted = Lifts::default();
    assert_eq!(
        stop(&root, &proc, &mut |l| said.push(l.to_owned()), &lifted),
        Ok(0)
    );
    assert_eq!(said, vec![format!("land-stop: stopped {}", child.id())]);
    assert_eq!(lifted.0.get(), 1);
    // The sleep ends by the TERM in milliseconds; the wait is bounded at 10 s ([`soon`]) and the sleep then killed, so a TERM
    // that missed (one the test was started ignoring: `SIG_IGN` passes through exec) is red in seconds, not green after the sleep's
    // 30 s.
    let mut ended = None;
    soon(|| {
        ended = child.try_wait().unwrap();
        ended.is_some()
    });
    let _ = child.kill();
    let _ = child.wait();
    assert_eq!(ended.and_then(|s| s.signal()), Some(15));
    assert!(!kill_group(u32::MAX));
    hold(1);
    release(1);
    // an INT stops nothing of the landing's own
    stopped(2);
}

// The handler's work, in a child of this test started in its own process group (the handler sends TERM to its own group too): the
// child holds two groups, catches TERM and says so; TERM to it ends both and the child exits 143. One group is a sleeper's. The other's
// shell starts its member from its trap, after the TERM, as a TERM landing between a fork and its exec leaves one: the handler's later
// TERMs reach that member, so it is ended with the landing.
#[test]
fn term_stops_every_held_group_and_a_member_the_first_term_missed() {
    if let Ok(dir) = std::env::var("KARO_LAND_TERM_CHILD") {
        held_groups(Path::new(&dir));
        return;
    }
    let dir = scratch("stop-term-groups");
    let mut child = std::os::unix::process::CommandExt::process_group(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "stop::tests::term_stops_every_held_group_and_a_member_the_first_term_missed",
            ])
            .env("KARO_LAND_TERM_CHILD", &dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
        0,
    )
    .spawn()
    .unwrap();
    assert!(soon(|| dir.join("held").exists()));
    assert!(karo_os::signal::send(
        karo_os::signal::Target::Process(child.id()),
        karo_os::signal::SIGTERM
    ));
    let mut ended = None;
    soon(|| {
        ended = child.try_wait().unwrap();
        ended.is_some()
    });
    let _ = child.kill();
    assert_eq!(ended.and_then(|s| s.code()), Some(143));
    for note in ["sleeper", "member"] {
        let text = std::fs::read_to_string(dir.join(note)).unwrap();
        let pid: u32 = text.trim().parse().unwrap();
        let gone = soon(|| ended_or_zombie(pid));
        // the test's own process, never left running whatever the outcome
        let target = karo_os::signal::Target::Process(pid);
        karo_os::signal::send(target, karo_os::signal::SIGKILL);
        assert!(gone, "{note}");
    }
}

// Whether `is` comes true within 10 s (a GUESS cap), asked every 2 ms.
fn soon(mut is: impl FnMut() -> bool) -> bool {
    (0..5000).any(|_| {
        std::thread::sleep(Duration::from_millis(2));
        is()
    })
}

// The child's part: its two groups held, TERM caught, and `held` written under `dir`, where each group's member notes its pid.
fn held_groups(dir: &Path) {
    use std::os::unix::process::CommandExt as _;
    let mut sleeper = Command::new("sleep")
        .arg("30")
        .process_group(0)
        .spawn()
        .unwrap();
    std::fs::write(dir.join("sleeper"), sleeper.id().to_string()).unwrap();
    let script = format!(
        "trap 'sleep 30 & echo $! > {}; exit 143' TERM; : > {}; while {}; do sleep 0.01; done",
        dir.join("member").display(),
        dir.join("ready").display(),
        karo_base::poll::stands(dir)
    );
    let mut shell = Command::new("sh");
    let mut shell = shell
        .args(["-c", &script])
        .process_group(0)
        .spawn()
        .unwrap();
    assert!(soon(|| dir.join("ready").exists()));
    hold(sleeper.id());
    hold(shell.id());
    catch_term();
    // each waited for, as a landing waits for the runs it holds: a group whose leader is an unwaited zombie never empties
    std::thread::spawn(move || sleeper.wait());
    std::thread::spawn(move || shell.wait());
    std::fs::write(dir.join("held"), "").unwrap();
    std::thread::sleep(Duration::from_secs(30));
}

// A stopped landing still running past the wait keeps its hold: its `/proc` entry's state is running, never zombie.
// Asserts LANE_HOLD_RELEASED.hand_landing_holds.
#[test]
fn a_landing_not_ended_in_the_wait_keeps_its_hold() {
    let dir = scratch("stop-slow");
    let root = dir.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let mut child = Command::new("sleep").arg("30").spawn().unwrap();
    let proc = dir.join("proc");
    let pid = child.id().to_string();
    entry(&proc, &pid, &["/t/karo-gate", "land"], &root);
    put(
        &proc,
        &format!("{pid}/stat"),
        &format!("{pid} (karo-gate) S 1"),
    );
    assert!(ended(&proc, 1, Duration::ZERO));
    let mut said = Vec::new();
    let waited = stop_within(
        &root,
        &proc,
        &mut |l| said.push(l.to_owned()),
        &|| unreachable!(),
        Duration::from_millis(1),
    );
    let _ = child.kill();
    let _ = child.wait();
    assert_eq!(waited, Ok(0));
    assert_eq!(said[1], format!("land-stop: {pid} has not ended yet - the hold it placed stands; make lane-release lifts it"));
    put(
        &proc,
        &format!("{pid}/stat"),
        &format!("{pid} (karo-gate) Z 1"),
    );
    assert!(ended(&proc, child.id().try_into().unwrap(), Duration::ZERO));
}
