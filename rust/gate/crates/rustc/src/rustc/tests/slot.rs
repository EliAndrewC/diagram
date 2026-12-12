//! The machine-wide build slot (feature 451 T284): N compiling cargo calls at once, the next waits; a dead holder frees its slot; a
//! run under a holder takes none; and no slot to take is never a refusal.

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::phases::phases;
use super::runlock::Stepped;
use super::{calls, two_crates, world_with, World};
use crate::checks::scratch;
use crate::rustc::runlock::{Clock, Wall};
use crate::rustc::slot::{
    around, around_small, lock_at, take, take_every, Slots, CEILING, COUNT, DIR, MARK, STEP,
};
use crate::rustc::{cargo, cargo_in, check, stepped, Told};

pub(super) fn quiet(_: &str) {}

/// The wall clock, telling `waiting` at each sleep: a test lets a slot go only once the waiter is in its wait, however long the host
/// took to start it (a fixed pause raced the waiter's thread under three builders' load).
struct Telling(Wall, Mutex<Sender<()>>);

impl Clock for Telling {
    fn now(&self) -> Duration {
        self.0.now()
    }

    fn sleep(&self, d: Duration) {
        let _ = self.1.lock().unwrap().send(());
        self.0.sleep(d);
    }
}

/// `count` quick slots under `dir` whose waiter tells the receiver each time it finds none free.
pub(super) fn telling(dir: &Path, count: usize) -> (Slots, Receiver<()>) {
    let (tell, waiting) = channel();
    let clock = Telling(Wall(Instant::now()), Mutex::new(tell));
    let slots = Slots {
        clock: Box::new(clock),
        ..quick(dir, count)
    };
    (slots, waiting)
}

/// `count` slots under `dir`, looked at every 10 ms of the wall clock.
pub(super) fn quick(dir: &Path, count: usize) -> Slots {
    Slots {
        poll: Duration::from_millis(10),
        ..Slots::at(dir.to_path_buf(), count)
    }
}

#[test]
fn the_call_past_the_count_waits_and_goes_on_when_a_holder_lets_go() {
    let dir = scratch("slot-count");
    let slots = quick(&dir, 2);
    let first = take(&slots, "one\n", &mut quiet);
    let second = take(&slots, "two\n", &mut quiet);
    // two slots, two holders, neither waited
    assert!(first.hold.is_some() && second.hold.is_some());
    assert!(first.waited.is_none() && second.waited.is_none());
    let (patient, waiting) = telling(&dir, 2);
    let (tell, told) = channel();
    std::thread::scope(|s| {
        s.spawn(|| {
            let _ = tell.send(take(&patient, "three\n", &mut quiet));
        });
        // the third waits for as long as both are held
        waiting.recv_timeout(Duration::from_secs(30)).unwrap();
        assert!(told.try_recv().is_err(), "it has looked and not come back");
        drop(first);
        let third = told.recv_timeout(Duration::from_secs(30)).unwrap();
        assert!(third.hold.is_some(), "the freed slot is the third's");
        assert!(third.waited.is_some(), "and it waited for it");
        // and the slot it took is signed with its name
        let signed: Vec<String> = (0..2)
            .map(|i| std::fs::read_to_string(dir.join(format!("slot-{i}"))).unwrap())
            .collect();
        assert!(signed.contains(&"three\n".to_owned()), "{signed:?}");
        assert!(signed.contains(&"two\n".to_owned()), "{signed:?}");
    });
}

#[test]
fn a_killed_holder_s_slot_is_free() {
    let dir = scratch("slot-killed");
    let file = dir.join("slot-0");
    // another process holds the one slot as the gate holds it - the `flock` of its own open file - and is killed outright
    let mut holder = Command::new("sh")
        .args([
            "-c",
            "exec 9>>\"$1\"; flock -n 9 || exit 1; echo held; exec sleep 600",
            "sh",
        ])
        .arg(&file)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(holder.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert_eq!(line, "held\n");
    let stepped = Slots {
        ceiling: Duration::ZERO,
        clock: Box::new(Stepped::default()),
        ..quick(&dir, 1)
    };
    let refused = take(&stepped, "me\n", &mut quiet);
    assert!(refused.hold.is_none(), "the slot is held while it lives");
    holder.kill().unwrap();
    holder.wait().unwrap();
    let taken = take(&quick(&dir, 1), "me\n", &mut quiet);
    assert!(taken.hold.is_some(), "a SIGKILL leaves nothing to clear");
}

#[test]
fn a_run_under_a_holder_takes_no_slot_and_the_cargo_a_holder_starts_carries_its_mark() {
    let dir = scratch("slot-nested");
    let (root, a, _) = two_crates();
    // the fake cargo notes the mark it was started with, and whether the one slot is held around it
    // (a slot just let go may read held for a moment - a child another test's thread is starting holds a copy of the open file until
    // its exec - so the call that should find it free waits for it, as a waiter's next look does; the two that should find it held
    // do not wait)
    let body = "d=\"$(dirname \"$0\")\"\nWAIT=$(cat \"$d/wait\")\necho \"mark=$L7R_BUILD_SLOT_HELD\" >> \"$d/marks\"\nexec 9>>\"$SLOT\"; flock -w \"$WAIT\" 9 && echo free >> \"$d/marks\"\nexit 0";
    let slot = dir.join("slot-0");
    let world =
        world_with(&root, &body.replace("$SLOT", &slot.display().to_string())).map(|w| World {
            slots: quick(&dir, 1),
            ..w
        });
    let wait = world.target.join("wait");
    let body_wait = |secs: &str| std::fs::write(&wait, secs).unwrap();
    body_wait("0");
    assert_eq!(cargo(&world, &["clippy"], &a, &[]).code, 0);
    assert_eq!(cargo(&world, &["test", "--no-run"], &a, &[]).code, 0);
    body_wait("30");
    // `cargo fmt` compiles nothing: no slot (its mark is whatever this test's own process was started with - under a `cargo test`
    // that holds a slot, the holder's)
    assert_eq!(cargo(&world, &["fmt", "--check"], &a, &[]).code, 0);
    let marks = std::fs::read_to_string(world.target.join("marks")).unwrap();
    let marks: Vec<&str> = marks.lines().collect();
    assert_eq!(marks[..2], ["mark=1", "mark=1"], "{marks:?}");
    assert_eq!((marks.len(), marks[3]), (4, "free"), "{marks:?}");
    assert_eq!(calls(&world).len(), 3);
    // a gate run started under the mark has no slots at all: with the one slot held, its take is at once and holds nothing, so a
    // crate's tests that run the checks never wait on the slot their own `cargo test` holds
    let held = take(&world.slots, "outer\n", &mut quiet);
    assert!(held.hold.is_some());
    let env = |k: &str| match k {
        MARK | COUNT => Some("1".to_owned()),
        DIR => Some(dir.display().to_string()),
        _ => None,
    };
    let inner = Slots::of(&env, Path::new("/home/x"));
    assert_eq!(inner.count, 0);
    let nested = take(&inner, "inner\n", &mut quiet);
    assert!(nested.hold.is_none() && nested.waited.is_none());
    // and its own cargo calls run: nothing of the slot is asked
    body_wait("0");
    let under = world.map(|w| World { slots: inner, ..w });
    assert_eq!(cargo_in(&under, &["test"], &a, &[], None).code, 0);
    drop(held);
}

#[test]
fn the_knobs_are_read_from_the_run_s_environment() {
    let home = Path::new("/home/x");
    let plain = Slots::of(&|_| None, home);
    assert_eq!(plain.count, 2, "the default");
    assert_eq!(plain.dir, home.join(".cache/l7r-build-slots"));
    assert_eq!(plain.ceiling, Duration::from_secs(900));
    assert_eq!(plain.notice, Duration::from_secs(60));
    let set = |k: &str| match k {
        COUNT => Some("5".to_owned()),
        DIR => Some("/elsewhere".to_owned()),
        CEILING => Some("7".to_owned()),
        _ => None,
    };
    let knobs = Slots::of(&set, home);
    assert_eq!(
        (knobs.count, knobs.dir.as_path(), knobs.ceiling),
        (5, Path::new("/elsewhere"), Duration::from_secs(7))
    );
    // no number, or nothing, is the default; zero is no slot, and nothing is made or asked
    let blank = |k: &str| (k == COUNT || k == CEILING || k == MARK).then(|| " ".to_owned());
    assert_eq!(Slots::of(&blank, home).count, 2);
    let words = |k: &str| (k == COUNT || k == CEILING).then(|| "many".to_owned());
    let worded = Slots::of(&words, home);
    assert_eq!(
        (worded.count, worded.ceiling),
        (2, Duration::from_secs(900))
    );
    let dir = scratch("slot-zero");
    let zero = |k: &str| match k {
        COUNT => Some("0".to_owned()),
        DIR => Some(dir.join("slots").display().to_string()),
        _ => None,
    };
    let off = take(&Slots::of(&zero, home), "me\n", &mut quiet);
    assert!(off.hold.is_none() && off.waited.is_none());
    assert!(!dir.join("slots").exists());
    assert_eq!(Slots::off().count, 0);
}

#[test]
fn a_wait_is_said_each_minute_and_past_the_ceiling_the_call_runs_without_a_slot() {
    let dir = scratch("slot-wait");
    let who = "t270 (pid 7, make closing-checks): cargo test --no-run";
    let held = take(&quick(&dir, 1), &format!("{who}\n"), &mut quiet);
    assert!(held.hold.is_some());
    // a stepped clock: a look every 30 s, a line each minute, the ceiling at 150 s
    let slots = Slots {
        ceiling: Duration::from_secs(150),
        poll: Duration::from_secs(30),
        clock: Box::new(Stepped::default()),
        ..quick(&dir, 1)
    };
    let mut said = Vec::new();
    let taken = take(&slots, "me\n", &mut |l| said.push(l.to_owned()));
    assert!(taken.hold.is_none());
    assert_eq!(taken.waited, Some(Duration::from_secs(150)));
    let waiting = |s: u64| {
        format!("rust-checks: waiting on a build slot, {s} s so far - 1 compiling cargo call(s) run at once on this machine (L7R_BUILD_SLOTS, feature 451 T284); held by: {who}\n")
    };
    assert_eq!(
        said,
        [
            waiting(60),
            waiting(120),
            format!("rust-checks: waited 150 s on a build slot, the ceiling (L7R_BUILD_SLOT_CEILING seconds) - this cargo call runs without one; held by: {who}\n"),
        ]
    );
}

#[test]
fn no_slots_to_take_is_said_and_the_call_runs() {
    let dir = scratch("slot-broken");
    let mut said = Vec::new();
    // no `flock` program
    let no_flock = Slots {
        flock: "/nonexistent/flock".to_owned(),
        ..quick(&dir, 1)
    };
    let taken = take(&no_flock, "me\n", &mut |l| said.push(l.to_owned()));
    assert!(taken.hold.is_none());
    // a slot directory that cannot be made
    std::fs::write(dir.join("file"), "").unwrap();
    let no_dir = quick(&dir.join("file/slots"), 1);
    let taken = take(&no_dir, "me\n", &mut |l| said.push(l.to_owned()));
    assert!(taken.hold.is_none());
    // a slot file that cannot be opened
    std::fs::create_dir_all(dir.join("dirs/slot-0")).unwrap();
    let no_file = quick(&dir.join("dirs"), 1);
    let taken = take(&no_file, "me\n", &mut |l| said.push(l.to_owned()));
    assert!(taken.hold.is_none() && taken.waited.is_none());
    assert_eq!(said.len(), 3, "{said:?}");
    let whys = [
        "cannot run /nonexistent/flock: ",
        "cannot make ",
        "cannot open ",
    ];
    for (line, why) in said.iter().zip(whys) {
        assert!(
            line.starts_with(&format!("rust-checks: no build slot to take ({why}"))
                && line.ends_with(" - this cargo call runs without one (feature 451 T284)\n"),
            "{line}"
        );
    }
}

#[test]
fn a_call_that_waited_writes_its_wait_as_a_phase_line_and_one_that_did_not_writes_none() {
    let dir = scratch("slot-phase");
    let (root, _, _) = two_crates();
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: quick(&dir, 1),
        ..w
    });
    let args = [
        "test".to_owned(),
        "--no-run".to_owned(),
        "--quiet".to_owned(),
    ];
    let mut env = BTreeMap::new();
    let held = around(&world, &args, &mut env);
    assert!(held.is_some());
    assert_eq!(env.get(MARK).map(String::as_str), Some("1"));
    assert_eq!(phases(&root).len(), 0, "no wait, no line");
    let signed = std::fs::read_to_string(dir.join("slot-0")).unwrap();
    let tree = root.file_name().unwrap().to_string_lossy().into_owned();
    let pid = std::process::id();
    assert_eq!(
        signed,
        format!("{tree} (pid {pid}, make static): cargo test --no-run\n")
    );
    // the slot held, a second call waits to its ceiling (none here) and runs without: its wait is one `slot-wait` line, code 1
    let waiter = world.map(|w| World {
        slots: Slots {
            ceiling: Duration::ZERO,
            ..quick(&dir, 1)
        },
        ..w
    });
    let mut env = BTreeMap::new();
    assert!(around(&waiter, &args, &mut env).is_none());
    assert!(env.is_empty(), "no slot, no mark");
    let lines = phases(&root);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["src"], "rust");
    assert_eq!(lines[0]["step"], STEP);
    assert_eq!(lines[0]["code"], 1);
    assert_eq!(lines[0]["make"], "static");
    assert_eq!(lines[0]["crates"], serde_json::json!([]));
    // a wait that ends with the slot is code 0
    drop(held);
    // (taken by a taker that waits: a slot just let go may read held for a moment, as the nested test says)
    let again = take(&quick(&dir, 1), "holder\n", &mut quiet).hold;
    assert!(again.is_some());
    let (slots, waiting) = telling(&dir, 1);
    let patient = waiter.map(|w| World { slots, ..w });
    let (tell, told) = channel();
    std::thread::scope(|s| {
        s.spawn(|| {
            let mut env = BTreeMap::new();
            let got = around(&patient, &args, &mut env);
            let _ = tell.send(got.is_some());
        });
        waiting.recv_timeout(Duration::from_secs(30)).unwrap();
        assert!(told.try_recv().is_err());
        drop(again);
        assert!(told.recv_timeout(Duration::from_secs(30)).unwrap());
    });
    let lines = phases(&root);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[1]["code"], 0);
}

/// Feature 451 T426: a wait on a SCRATCH slot directory - `L7R_BUILD_SLOT_DIR` set away from the home's default, as a measurement
/// script sets it to hold slots on purpose - writes its `slot-wait` and `slot-small` lines marked `scratch`, so the readers leave
/// them out of the waiting; the default directory, named or not, marks none.
#[test]
fn a_wait_on_a_scratch_slot_directory_is_marked_and_one_on_the_default_is_not() {
    let (root, a, _) = two_crates();
    let home = scratch("slot-scratch-home");
    let args = ["test".to_owned(), "--no-run".to_owned()];
    let marks = |dir: &Path| {
        let shown = dir.display().to_string();
        let env = |k: &str| match k {
            DIR => Some(shown.clone()),
            CEILING => Some("0".to_owned()),
            COUNT => Some("1".to_owned()),
            _ => None,
        };
        let world = world_with(&root, "exit 0").map(|w| World {
            slots: Slots::of(&env, &home),
            small: Slots::small(&env, &home),
            ..w
        });
        let before = phases(&root).len();
        // every slot of both sets held, so each call waits to its ceiling (none) and runs without
        let wide = take(&quick(dir, 1), "holder\n", &mut quiet).hold;
        let lane = take(
            &Slots {
                stem: "small",
                ..quick(dir, 1)
            },
            "holder\n",
            &mut quiet,
        )
        .hold;
        assert!(wide.is_some() && lane.is_some());
        let mut env = BTreeMap::new();
        assert!(around(&world, &args, &mut env).is_none());
        assert!(around_small(&world, &a, &args, &mut env).is_none());
        phases(&root)[before..]
            .iter()
            .map(|l| format!("{} {}", l["step"].as_str().unwrap(), l["scratch"]))
            .collect::<Vec<_>>()
    };
    let away = scratch("slot-scratch-dir");
    assert_eq!(
        marks(&away),
        ["slot-wait true", "slot-wait true", "slot-small true"]
    );
    let default = home.join(".cache/l7r-build-slots");
    assert_eq!(
        marks(&default),
        ["slot-wait null", "slot-wait null", "slot-small null"]
    );
}

/// A fake cargo that notes, per call, whether the one slot `$SLOT` was free around it: the build (`--no-run`) and the doctests
/// (`--doc`) look at once, the run waits up to 5 s for it (a slot just let go may read held for a moment, the module's words).
const SLOT_SEEN: &str = "d=\"$(dirname \"$0\")\"\nexec 9>>\"$SLOT\"\ncase \" $* \" in\n  *' --no-run '*) w=build; f=-n;;\n  *' --doc '*) w=doc; f=-n;;\n  *) w=run; f='-w 5';;\nesac\nif flock $f 9; then echo \"$w free\" >> \"$d/slots\"; else echo \"$w held\" >> \"$d/slots\"; fi\n[ \"$w\" = run ] && [ -f \"$d/failrun\" ] && exit 101\nexit 0";

/// A crate's test RUN holds no build slot (461 T252): of 789.0 wide-slot minutes held 2026-11-30 04:43Z-11:43Z, 133.0 were `test`
/// steps' (461 T249; 461 T259, 979c462f30), whose binaries compile nothing. The build is asked under the slot, the run without it; a crate with doctests
/// has them, which rustdoc compiles, asked apart under the slot - and, as cargo does, not after a red run.
#[test]
fn a_test_run_holds_no_build_slot_while_its_binaries_run() {
    let dir = scratch("slot-tested");
    let (root, a, b) = two_crates();
    std::fs::write(
        root.join("rust/b/src/lib.rs"),
        "//! x\n\n/// ```\n/// assert!(true);\n/// ```\npub fn f() {}\n",
    )
    .unwrap();
    let slot = dir.join("slot-0");
    let world = world_with(
        &root,
        &SLOT_SEEN.replace("$SLOT", &slot.display().to_string()),
    )
    .map(|w| World {
        slots: quick(&dir, 1),
        ..w
    });
    let seen = || {
        let got = std::fs::read_to_string(world.target.join("slots")).unwrap_or_default();
        let _ = std::fs::remove_file(world.target.join("slots"));
        got.lines().map(str::to_owned).collect::<Vec<_>>()
    };
    let wide = (false, &Told::wide());
    let done = stepped(&world, "test", &a, false, wide, None);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(seen(), ["build held", "run free"]);
    // the doctests' crate: its binaries' run names them alone (`--tests`), its doctests asked after, under the slot
    let done = stepped(&world, "test", &b, false, wide, None);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(seen(), ["build held", "run free", "doc held"]);
    let words = calls(&world);
    assert!(
        words.iter().any(|c| c.starts_with("test --tests --quiet")),
        "{words:?}"
    );
    assert!(
        words.iter().any(|c| c.starts_with("test --doc --quiet")),
        "{words:?}"
    );
    // a red run asks no doctests, as `cargo test` stops at its first red target
    std::fs::write(world.target.join("failrun"), "").unwrap();
    assert_eq!(stepped(&world, "test", &b, false, wide, None).code, 101);
    assert_eq!(seen(), ["build held", "run free"]);
    // a run no build preceded (`check`'s test) compiles, so it holds the slot as it always did
    std::fs::remove_file(world.target.join("failrun")).unwrap();
    assert_eq!(check(&world, "test", &a, false).code, 0);
    let unbuilt = seen();
    assert_eq!(unbuilt, ["run held"]);
}

/// EVERY SLOT, IN ORDER (feature 470 T48, a workspace coverage build's take): with slot 1 held it takes slot 0 and waits for slot 1
/// holding it - so a one-slot call meanwhile finds none free, and two such takers never hold one each - and holds both once the
/// other holder lets go; past the ceiling it runs with what it holds, said.
#[test]
fn a_take_of_every_slot_waits_for_each_in_order_and_holds_them_all() {
    let dir = scratch("slot-every");
    // the other holder on slot 1, slot 0 never opened: a slot this test binary let go can read held a moment (a fork elsewhere in it
    // holds a copy of the file until it execs), so `take`, which signs the first free slot, put "one" on slot 0 under load and the
    // wide taker waited at slot 0 (468 T73 r146: 4 of 20 crate runs under load red here, 1 of 20 in the test below)
    let first = lock_at(&quick(&dir, 2), 1, "one\n").unwrap().unwrap();
    let (patient, waiting) = telling(&dir, 2);
    let (tell, told) = channel();
    std::thread::scope(|s| {
        s.spawn(|| {
            let _ = tell.send(take_every(&patient, "wide\n", &mut quiet));
        });
        // until it has signed slot 0 (its thread may not have started; a look at a held slot 1 tells the channel)
        while std::fs::read_to_string(dir.join("slot-0")).unwrap_or_default() != "wide\n" {
            waiting.recv_timeout(Duration::from_secs(30)).unwrap();
        }
        waiting.recv_timeout(Duration::from_secs(30)).unwrap();
        assert!(told.try_recv().is_err(), "it waits while one is held");
        // the other slot is the wide taker's already: a one-slot call finds none
        let squeezed = Slots {
            ceiling: Duration::ZERO,
            ..quick(&dir, 2)
        };
        assert!(take(&squeezed, "two\n", &mut quiet).hold.is_none());
        drop(first);
        let every = told.recv_timeout(Duration::from_secs(30)).unwrap();
        assert!(every.hold.is_some() && every.waited.is_some());
        let signed: Vec<String> = (0..2)
            .map(|i| std::fs::read_to_string(dir.join(format!("slot-{i}"))).unwrap())
            .collect();
        assert_eq!(signed, ["wide\n", "wide\n"]);
        assert!(
            take(&squeezed, "three\n", &mut quiet).hold.is_none(),
            "both held"
        );
        drop(every);
    });
    // past the ceiling with one held elsewhere: it runs holding the one it took, said; no slots at all, nothing (slots of their own,
    // as the ones just let go above can read held a moment)
    let dir = scratch("slot-every-ceiling");
    let other = lock_at(&quick(&dir, 2), 1, "other\n").unwrap().unwrap();
    let short = Slots {
        ceiling: Duration::from_secs(1),
        ..quick(&dir, 2)
    };
    let mut said = Vec::new();
    let part = take_every(&short, "wide\n", &mut |l| said.push(l.to_owned()));
    assert!(part.hold.is_some() && part.waited.is_some());
    assert!(
        said.iter().any(|l| l.contains("runs holding 1 of the 2")),
        "{said:?}"
    );
    drop((other, part));
    let none = take_every(&Slots::off(), "wide\n", &mut quiet);
    assert!(none.hold.is_none() && none.waited.is_none());
}

/// EVERY SLOT, ITS WAIT SAID AND A SLOT IT CANNOT ASK (feature 470 T48, 470 T55): waiting on slot 1 it says so each minute, with what
/// it holds, and runs at the ceiling holding slot 0; a slot file that cannot be opened is said and the call runs with what it holds.
#[test]
fn a_take_of_every_slot_says_its_wait_and_runs_with_what_it_holds_where_one_cannot_be_asked() {
    let dir = scratch("slot-every-said");
    // slot 1 held, slot 0 never opened (a slot just let go can read held a moment, the test above)
    let other = lock_at(&quick(&dir, 2), 1, "other\n").unwrap().unwrap();
    // a stepped clock: a look every 30 s, a line each minute, the ceiling at 90 s
    let slots = Slots {
        ceiling: Duration::from_secs(90),
        poll: Duration::from_secs(30),
        clock: Box::new(Stepped::default()),
        ..quick(&dir, 2)
    };
    let mut said = Vec::new();
    let part = take_every(&slots, "wide\n", &mut |l| said.push(l.to_owned()));
    assert!(part.hold.is_some() && part.waited == Some(Duration::from_secs(90)));
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[0], "rust-checks: waiting for every build slot, 60 s so far, 1 of the 2 held - a workspace coverage build holds them all (feature 470 T48); held by: wide; other\n");
    assert!(
        said[1].starts_with("rust-checks: waited 90 s for every build slot"),
        "{said:?}"
    );
    drop((other, part));
    // slot 1 a directory: slot 0 taken, slot 1 cannot be opened
    let broken = scratch("slot-every-broken");
    std::fs::create_dir_all(broken.join("slot-1")).unwrap();
    let mut said = Vec::new();
    let part = take_every(&quick(&broken, 2), "wide\n", &mut |l| {
        said.push(l.to_owned());
    });
    assert!(part.hold.is_some() && part.waited.is_none());
    assert_eq!(said.len(), 1, "{said:?}");
    let line = &said[0];
    assert!(
        line.starts_with("rust-checks: no build slot to take (cannot open ")
            && line.ends_with(" - this cargo call runs holding 1 of the 2 (feature 470 T48)\n"),
        "{line}"
    );
}

/// THE COORDINATOR'S BUILD WAITS AHEAD (477 T358): while a waiter holds the `ahead` file - the coordinator's own tool build, waiting
/// for a wide slot (`scripts/hooks/lib/build-slot.sh`) - no other taker takes a counted wide slot, so the next one freed is its: a
/// check's take waits, the pre-warm finds none spare and takes none, and the small lane is not touched.
#[test]
fn a_build_waiting_ahead_is_given_the_next_counted_wide_slot() {
    let dir = scratch("slot-ahead");
    std::fs::create_dir_all(&dir).unwrap();
    let ahead = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("ahead"))
        .unwrap();
    assert!(matches!(
        crate::rustc::slot::try_lock("flock", &ahead),
        crate::rustc::slot::Try::Got
    ));
    let wide = quick(&dir, 2);
    assert!(
        !crate::rustc::slot::spare(&wide),
        "no slot is spare to a pre-warm"
    );
    assert!(crate::rustc::slot::free_now(&wide, "pre-warm\n").is_none());
    let lane = Slots {
        stem: "small",
        ..quick(&dir, 1)
    };
    assert!(
        take(&lane, "small\n", &mut quiet).hold.is_some(),
        "the lane is not the coordinator's"
    );
    let (patient, waiting) = telling(&dir, 2);
    let (tell, told) = channel();
    std::thread::scope(|s| {
        s.spawn(|| {
            let _ = tell.send(take(&patient, "check\n", &mut quiet));
        });
        waiting.recv_timeout(Duration::from_secs(30)).unwrap();
        assert!(told.try_recv().is_err(), "a check's take waits behind it");
        drop(ahead);
        let got = told.recv_timeout(Duration::from_secs(30)).unwrap();
        assert!(
            got.hold.is_some() && got.waited.is_some(),
            "and takes a slot once it has gone"
        );
    });
    assert!(
        crate::rustc::slot::spare(&wide),
        "with none ahead a free slot is spare again"
    );
}

/// A LOOK AT `ahead` IS NO WAITER (483 T26): every taker looks at `ahead` each poll, and a child another thread or process forks in
/// that instant holds a copy of the look's open file until its exec - so the lock a look takes outlives the look. It is a shared
/// lock, which another look passes; only a waiter's exclusive lock reads as a build waiting ahead. (The look's exclusive lock, so
/// kept, read as a waiter: 2 of 20 under `make under-load` failed the test above, its last look `spare`'s.)
#[test]
fn a_look_at_the_ahead_file_is_no_waiter_however_long_its_lock_is_kept() {
    let dir = scratch("slot-ahead-look");
    std::fs::create_dir_all(&dir).unwrap();
    let open = || {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("ahead"))
            .unwrap()
    };
    let wide = quick(&dir, 2);
    // a look's own file kept open, as a forked child's inherited copy keeps it until its exec
    let kept = open();
    assert!(
        !crate::rustc::slot::ahead::look("flock", &kept),
        "none waits"
    );
    assert!(
        !crate::rustc::slot::ahead::waiting(&wide),
        "a look kept is no waiter"
    );
    assert!(crate::rustc::slot::spare(&wide), "so a slot stays spare");
    // a waiter's lock is still one - on a file no look has opened: a copy of `kept` a child forked meanwhile still holds would keep
    // a waiter's exclusive take out of this one, as a look in flight keeps `build-slot.sh`'s waiter to its next poll
    let fresh = scratch("slot-ahead-waiter");
    std::fs::create_dir_all(&fresh).unwrap();
    let waiter = std::fs::File::create(fresh.join("ahead")).unwrap();
    assert!(matches!(
        crate::rustc::slot::try_lock("flock", &waiter),
        crate::rustc::slot::Try::Got
    ));
    assert!(
        crate::rustc::slot::ahead::waiting(&quick(&fresh, 2)),
        "a waiter is seen"
    );
    drop(kept);
}
