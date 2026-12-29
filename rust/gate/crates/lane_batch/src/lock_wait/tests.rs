// A lane step's wait on a lock: real `flock` processes under this test's own, waiting on a lock another process holds; what
// each look says of them, and `make lane`'s line of what the log holds.

use std::process::{Child, Command, Stdio};

use karo_gate_core::ci::fixtures::scratch;

use super::*;
use crate::dispatch::builder::descendants;

const PROC: &str = "/proc";

// `flock <words>` started under this process.
fn flock(words: &[&str], stdin: Stdio) -> Child {
    Command::new("flock")
        .args(words)
        .stdin(stdin)
        .stdout(Stdio::null())
        .spawn()
        .unwrap()
}

fn ended(mut c: Child) {
    let _ = c.kill();
    let _ = c.wait();
}

// The lock `file` held by a `flock` of its own, its command under it: a `cat` that ends as its input is let go, which `wait` does.
fn held(file: &str) -> Child {
    let c = flock(&["-x", file, "cat"], Stdio::piped());
    assert!(crate::locks::within(20.0, || holds(
        c.id(),
        Path::new(file)
    )));
    c
}

// Whether a look reads one of this process's children as waiting for `lock`.
fn waiting(lock: &Path) -> bool {
    descendants(Path::new(PROC), std::process::id())
        .into_iter()
        .any(|p| {
            let words = words(Path::new(PROC), p);
            asked(Path::new(PROC), p, &words).as_deref() == Some(lock) && !holds(p, lock)
        })
}

// The lines of a look that name `lock`: the crate's other tests start children of the same process.
fn lines(waits: &mut Waits, lock: &Path, now: f64) -> Vec<(&'static str, Value)> {
    let mut found = look(waits, Path::new(PROC), std::process::id(), now);
    found.retain(|(_, v)| v["lock"] == json!(lock));
    found
}

#[test]
fn a_wait_past_two_minutes_names_the_lock_and_its_holder_once_and_its_end_is_said() {
    let dir = scratch("lane-lock-wait");
    let lock = dir.path().join("lock");
    let name = lock.to_str().unwrap();
    let mut by = held(name);
    // as the shell asks it, and as the gate does: the lock's file on a descriptor
    let shell = flock(&["-E", "75", "-w", "30", name, "true"], Stdio::null());
    assert!(crate::locks::within(20.0, || waiting(&lock)));
    let mut waits = Waits::default();
    assert_eq!(lines(&mut waits, &lock, 0.0), []);
    assert_eq!(lines(&mut waits, &lock, 119.0), []);
    ended(shell);
    let own = flock(&["-x", "0"], std::fs::File::open(&lock).unwrap().into());
    assert!(crate::locks::within(20.0, || waiting(&lock)));

    let said = lines(&mut waits, &lock, 125.0);
    let who = format!("flock -x {name} cat");
    let want = json!({"lock": lock, "holder": by.id(), "who": &who[..who.len().min(WORDS)], "seconds": 125.0});
    assert_eq!(said, [("lock-wait", want)]);
    assert_eq!(lines(&mut waits, &lock, 130.0), []);

    // unseen for a look it is the same wait; past three it is over, its whole length said
    ended(own);
    assert_eq!(lines(&mut waits, &lock, 145.0), []);
    let over = json!({"lock": lock, "seconds": 130.0});
    assert_eq!(lines(&mut waits, &lock, 146.0), [("lock-waited", over)]);
    assert_eq!(lines(&mut waits, &lock, 147.0), []);
    assert!(by.wait().is_ok());
}

// It would catch a builder's wait for its own tree's guard build said as the runner's: the same `flock`, under an agent and under none.
#[test]
fn a_wait_under_an_agent_is_not_the_runner_s() {
    use std::os::unix::process::CommandExt as _;
    let dir = scratch("lane-lock-agent");
    let lock = dir.path().join("lock");
    let name = lock.to_str().unwrap();
    for (program, said) in [("/usr/bin/claude", 0), ("bash", 1)] {
        let by = held(name);
        let mut shell = Command::new("bash")
            .arg0(program)
            .args(["-c", "flock -w 30 \"$0\" true; true", name])
            .stdin(Stdio::null())
            .spawn()
            .unwrap();
        assert!(crate::locks::within(20.0, || waiting(&lock)));
        let mut waits = Waits::default();
        assert_eq!(lines(&mut waits, &lock, 0.0), []);
        // the wait is last seen at this look, so 120 s of it are reached here
        assert_eq!(lines(&mut waits, &lock, 125.0).len(), said, "{program}");
        // the lock let go, the wait under the shell ends, and the shell with it
        ended(by);
        assert!(shell.wait().is_ok());
    }
}

#[test]
fn a_wait_whose_holder_is_gone_names_none_and_a_short_one_ends_unsaid() {
    let dir = scratch("lane-lock-wait-none");
    let lock = dir.path().join("lock");
    std::fs::write(&lock, "").unwrap();
    let after = |seen: f64| {
        let wait = Wait {
            since: 0.0,
            seen,
            said: false,
        };
        Waits(BTreeMap::from([(lock.clone(), wait)]))
    };
    let said = lines(&mut after(130.0), &lock, 131.0);
    let want = json!({"lock": lock, "holder": null, "who": null, "seconds": 130.0});
    assert_eq!(said, [("lock-wait", want)]);
    let mut short = after(60.0);
    assert_eq!(lines(&mut short, &lock, 200.0), []);
    assert!(!short.0.contains_key(&lock));
}

// What is no wait: another program, a `flock` with no file named or an option left without its value.
#[test]
fn a_command_that_names_no_lock_file_asks_for_none() {
    let read = |line: &str| {
        let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
        asked(Path::new("/no/proc"), 7, &words)
    };
    for line in [
        "cargo build",
        "/",
        "flock",
        "flock -n",
        "flock -w",
        "flock -x 0",
    ] {
        assert_eq!(read(line), None, "{line}");
    }
    assert_eq!(
        read("/usr/bin/flock -n -w 5 /a/lock true"),
        Some(PathBuf::from("/a/lock"))
    );
    assert_eq!(asked(Path::new(PROC), 7, &[]), None);
    assert_eq!(holder(Path::new("/no/proc"), Path::new("/a/lock")), None);
}

#[test]
fn a_runner_watches_while_its_directory_stands_and_a_test_s_harness_never_begins() {
    let dir = scratch("lane-lock-watch");
    assert!(watch(None, dir.path(), None).is_none());
    let gone = dir.path().join("gone");
    let ended = watch(Some(Path::new("/gate")), &gone, None).unwrap();
    assert!(ended.join().is_ok());

    let common = dir.path().join("git");
    std::fs::create_dir_all(&common).unwrap();
    let at = common.clone();
    let looking = std::thread::spawn(move || looks(&at, Some("check"), Duration::from_millis(5)));
    std::thread::sleep(Duration::from_millis(20));
    std::fs::remove_dir_all(&common).unwrap();
    assert!(looking.join().is_ok());
}

#[test]
fn make_lane_says_each_standing_wait_of_a_live_runner() {
    let dir = scratch("lane-lock-line");
    let (common, proc) = (dir.path().join("git"), Path::new(PROC));
    let line = |lane: &[Value]| status_line(lane, proc);
    let waits = json!({"lock": "/t/lock", "holder": 41, "who": "bash refresh", "seconds": 125.0});
    say(&common, Some("check"), "lock-wait", waits);
    let lane = log::read(&common).to_vec();
    let (me, utc) = (std::process::id(), lane[0]["utc"].as_str().unwrap());
    let want = format!("lane: promotion's runner (pid {me}) waits on /t/lock, 125.0 s at {utc}, held by pid 41: bash refresh\n");
    assert_eq!(line(&lane), want);

    // over, or its runner started again or gone: nothing
    let then = |l: Value| [lane.clone(), vec![l]].concat();
    let over = json!({"event": "lock-waited", "pid": me, "lock": "/t/lock"});
    assert_eq!(line(&then(over)), "");
    assert_eq!(line(&then(json!({"event": "start", "pid": me}))), "");
    assert_eq!(status_line(&lane, dir.path()), "");
    // another runner's end, another line and one of no runner leave it
    for other in [
        json!({"event": "stop", "pid": 1}),
        json!({"event": "run", "pid": me}),
        json!({"event": "gate"}),
    ] {
        assert_eq!(line(&then(other)), want);
    }
    let none = json!({"event": "lock-wait", "pid": me, "lock": "/t/lock", "holder": null, "seconds": 121.0, "utc": "T"});
    let want = format!("lane: validation's runner (pid {me}) waits on /t/lock, 121.0 s at T, whose holder was not found\n");
    assert_eq!(line(&[none]), want);
}
