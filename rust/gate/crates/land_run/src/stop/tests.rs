// A stopped landing stops its runs: the landings of a tree found, the TERM sent, and the handler's work in a child of the test.

use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use l7r_gate_core::ci::fixtures::{put, scratch};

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
        &["/t/l7r-gate", "land", "449", "T1"],
        &root,
    );
    entry(&proc, "11", &["sh", "-c", "l7r-gate land 449 T1"], &root);
    entry(&proc, "12", &["/t/l7r-gate", "land", "449"], &other);
    entry(&proc, "13", &["/t/l7r-gate", "stamp"], &root);
    // 499 T38: the lane program's step that runs a landing is one; the land program's own process, which asked it, is not
    entry(
        &proc,
        "999999998",
        &["/t/l7r-gate-lane", "lane-step", "land-held", "/r"],
        &root,
    );
    entry(&proc, "16", &["/t/l7r-gate-land", "land", "449"], &root);
    entry(
        &proc,
        "17",
        &["/t/l7r-gate-lane", "lane-step", "moot", "/r"],
        &root,
    );
    entry(
        &proc,
        &std::process::id().to_string(),
        &["/t/l7r-gate", "land"],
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
    // pid 999999999 is no process here: os.kill raised, and a stop that fails lifts no hold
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
        &["/t/l7r-gate", "land"],
        &root,
    );
    let mut said = Vec::new();
    // the stopped landing's hold is lifted once it has ended (461 T186): its fake `/proc` entry holds no `stat`, so it reads ended
    let lifted = Lifts::default();
    assert_eq!(
        stop(&root, &proc, &mut |l| said.push(l.to_owned()), &lifted),
        Ok(0)
    );
    assert_eq!(said, vec![format!("land-stop: stopped {}", child.id())]);
    assert_eq!(lifted.0.get(), 1);
    // The sleep ends by the TERM in milliseconds; the wait is bounded at 5 s (a GUESS cap) and the sleep then killed, so a TERM
    // that missed (one the test was started ignoring: `SIG_IGN` passes through exec) is red in seconds, not green after the
    // sleep's 30 s (451 T469).
    let ended = (0..200).find_map(|_| {
        std::thread::sleep(Duration::from_millis(25));
        child.try_wait().unwrap()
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

// The handler's work, in a child of this test started in its own process group (its own group is what the handler stops last): the
// child holds a sleeper's group, catches TERM and says so; TERM to it ends the sleeper and the child exits 143.
#[test]
fn term_stops_every_held_group_and_exits_143() {
    if let Ok(note) = std::env::var("L7R_LAND_TERM_CHILD") {
        #[expect(
            clippy::zombie_processes,
            reason = "the handler under test stops the sleeper and exits; nothing is left to wait"
        )]
        let sleeper =
            std::os::unix::process::CommandExt::process_group(Command::new("sleep").arg("30"), 0)
                .spawn()
                .unwrap();
        hold(sleeper.id());
        catch_term();
        // an in-process call's first scratch directory, after the catch (the replaced-handler fault the differential found)
        let _scratch = l7r_base::tempdir::TempDir::new("land-stop-scratch");
        std::fs::write(&note, format!("{}\n", sleeper.id())).unwrap();
        std::thread::sleep(Duration::from_secs(30));
        return;
    }
    let dir = scratch("stop-handler");
    let note = dir.join("note");
    let mut child = std::os::unix::process::CommandExt::process_group(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "stop::tests::term_stops_every_held_group_and_exits_143",
            ])
            .env("L7R_LAND_TERM_CHILD", &note)
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
        0,
    )
    .spawn()
    .unwrap();
    let sleeper: u32 = (0..400)
        .find_map(|_| {
            std::thread::sleep(Duration::from_millis(25));
            std::fs::read_to_string(&note)
                .ok()
                .filter(|t| t.ends_with('\n'))
        })
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert!(Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap()
        .success());
    let ended = (0..400).find_map(|_| {
        std::thread::sleep(Duration::from_millis(25));
        child.try_wait().unwrap()
    });
    let _ = child.kill();
    assert_eq!(ended.and_then(|s| s.code()), Some(143));
    let gone = (0..400).any(|_| {
        std::thread::sleep(Duration::from_millis(25));
        ended_or_zombie(sleeper)
    });
    assert!(gone);
}

// A member of a held group the first TERM missed is ended with the landing (477 T266, as `stop_cohort`'s 477 T241): the held shell's
// trap starts its member after the TERM, as a TERM landing between a fork and its exec leaves one, and the handler's TERMs reach it.
// Run in a child of the test in its own group, as [`term_stops_every_held_group_and_exits_143`] is: the handler TERMs its own group.
#[test]
fn a_held_member_the_first_term_missed_is_ended_with_the_landing() {
    if let Ok(dir) = std::env::var("L7R_LAND_MISSED_CHILD") {
        let dir = Path::new(&dir);
        let script = format!(
            "trap 'sleep 30 & echo $! > {}; exit 143' TERM; : > {}; while {}; do sleep 0.05; done",
            dir.join("member").display(),
            dir.join("ready").display(),
            l7r_base::poll::stands(dir)
        );
        #[expect(
            clippy::zombie_processes,
            reason = "the handler under test stops the shell and exits; nothing is left to wait"
        )]
        let shell = std::os::unix::process::CommandExt::process_group(
            Command::new("sh").args(["-c", &script]),
            0,
        )
        .spawn()
        .unwrap();
        assert!((0..2000).any(|_| {
            std::thread::sleep(Duration::from_millis(5));
            dir.join("ready").exists()
        }));
        hold(shell.id());
        catch_term();
        std::fs::write(dir.join("held"), "").unwrap();
        std::thread::sleep(Duration::from_secs(30));
        return;
    }
    let dir = scratch("stop-missed");
    let mut child = std::os::unix::process::CommandExt::process_group(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "stop::tests::a_held_member_the_first_term_missed_is_ended_with_the_landing",
            ])
            .env("L7R_LAND_MISSED_CHILD", &dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
        0,
    )
    .spawn()
    .unwrap();
    assert!((0..400).any(|_| {
        std::thread::sleep(Duration::from_millis(25));
        dir.join("held").exists()
    }));
    assert!(l7r_base::signal::send(
        l7r_base::signal::Target::Process(child.id()),
        l7r_base::signal::SIGTERM
    ));
    let ended = (0..400).find_map(|_| {
        std::thread::sleep(Duration::from_millis(25));
        child.try_wait().unwrap()
    });
    let _ = child.kill();
    assert_eq!(ended.and_then(|s| s.code()), Some(143));
    let member: u32 = std::fs::read_to_string(dir.join("member"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let gone = (0..400).any(|_| {
        std::thread::sleep(Duration::from_millis(5));
        ended_or_zombie(member)
    });
    // the test's own member, never left running whatever the outcome
    l7r_base::signal::send(
        l7r_base::signal::Target::Process(member),
        l7r_base::signal::SIGKILL,
    );
    assert!(gone);
}

// A stopped landing still running past the wait keeps its hold (461 T186): its `/proc` entry's state is running, never zombie.
// Asserts LANE_HOLD_RELEASED.hand_landing_holds.
#[test]
fn a_landing_not_ended_in_the_wait_keeps_its_hold() {
    let dir = scratch("stop-slow");
    let root = dir.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let mut child = Command::new("sleep").arg("30").spawn().unwrap();
    let proc = dir.join("proc");
    let pid = child.id().to_string();
    entry(&proc, &pid, &["/t/l7r-gate", "land"], &root);
    put(
        &proc,
        &format!("{pid}/stat"),
        &format!("{pid} (l7r-gate) S 1"),
    );
    assert!(ended(&proc, 1, Duration::ZERO));
    let mut said = Vec::new();
    let waited = stop_within(
        &root,
        &proc,
        &mut |l| said.push(l.to_owned()),
        &|| unreachable!(),
        Duration::from_millis(60),
    );
    let _ = child.kill();
    let _ = child.wait();
    assert_eq!(waited, Ok(0));
    assert_eq!(said[1], format!("land-stop: {pid} has not ended yet - the hold it placed stands; make lane-release lifts it"));
    put(
        &proc,
        &format!("{pid}/stat"),
        &format!("{pid} (l7r-gate) Z 1"),
    );
    assert!(ended(&proc, child.id().try_into().unwrap(), Duration::ZERO));
}
