// THE CEILING ONLY PAST A HUNG HOLDER (477 T628, `slot/hung.rs`): past the ceiling a call keeps waiting while a slot is held by a
// live compile of another process, and runs without one only where no holder is.

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;

use super::slot::{quick, quiet, telling};
use crate::checks::scratch;
use crate::rustc::slot::hung::{compiling, live, signer};
use crate::rustc::slot::{take, take_every, Slots};

// A process named `cargo` (a script of that name, its shell's `comm`) that runs until killed: it waits in the shell's own `read`
// on a pipe, so it starts no child a kill would leave behind.
fn fake_cargo(dir: &Path) -> Child {
    let exe = dir.join("cargo");
    std::fs::write(&exe, "#!/bin/sh\nread x\n").unwrap();
    Command::new("chmod").arg("+x").arg(&exe).status().unwrap();
    Command::new(&exe).stdin(Stdio::piped()).spawn().unwrap()
}

fn signed(pid: u32) -> String {
    format!("other (pid {pid}, make builder-checks): cargo test\n")
}

#[test]
fn a_signature_names_its_pid_and_a_tree_is_live_while_a_compiler_runs_in_it() {
    assert_eq!(signer(&signed(4321)), Some(4321));
    assert_eq!(
        signer("b2 (pid 77, pre-warm): cargo test --no-run\n"),
        Some(77)
    );
    assert_eq!(signer("one\n"), None);
    assert_eq!(signer("x (pid none)"), None);
    let dir = scratch("hung-tree");
    let proc = Path::new("/proc");
    let mut cargo = fake_cargo(&dir);
    let mut sleep = Command::new("sleep").arg("60").spawn().unwrap();
    // the script's shell is its own `comm` once it runs: looked at until it reads `cargo`
    for _ in 0..200 {
        if compiling(proc, cargo.id()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(compiling(proc, cargo.id()));
    assert!(!compiling(proc, sleep.id()), "no compiler in its tree");
    let _ = (cargo.kill(), sleep.kill(), cargo.wait(), sleep.wait());
    assert!(!compiling(proc, cargo.id()), "a pid gone is no compile");
    // a holder in the waiter's own process is never waited on, whatever runs under it
    let mine = scratch("hung-own");
    let held = take(&quick(&mine, 1), &signed(std::process::id()), &mut quiet).hold;
    assert!(held.is_some());
    assert!(!live(&[&quick(&mine, 1)], proc));
}

#[test]
fn past_the_ceiling_a_call_waits_while_a_live_compile_holds_and_runs_without_once_it_is_gone() {
    let dir = scratch("hung-wait");
    let tools = scratch("hung-wait-tools");
    let mut cargo = fake_cargo(&tools);
    while !compiling(Path::new("/proc"), cargo.id()) {
        std::thread::sleep(Duration::from_millis(10));
    }
    let held = take(&quick(&dir, 1), &signed(cargo.id()), &mut quiet).hold;
    assert!(held.is_some());
    let (slots, waiting) = telling(&dir, 1);
    let waiter = Slots {
        ceiling: Duration::ZERO,
        ..slots
    };
    let (tell, got) = channel();
    let every = Slots {
        ceiling: Duration::ZERO,
        ..quick(&dir, 1)
    };
    std::thread::scope(|s| {
        s.spawn(|| {
            let taken = take(&waiter, "patient\n", &mut quiet);
            let _ = tell.send((taken.hold.is_some(), taken.waited.is_some()));
        });
        // three looks past the ceiling, and still waiting on the live holder
        for _ in 0..3 {
            waiting.recv_timeout(Duration::from_secs(10)).unwrap();
        }
        assert!(
            got.try_recv().is_err(),
            "past the ceiling with a live holder: still waiting"
        );
        let _ = (cargo.kill(), cargo.wait());
        // the holder's compile gone, though its slot is still held: the call runs without one
        assert_eq!(
            got.recv_timeout(Duration::from_secs(10)).unwrap(),
            (false, true)
        );
    });
    // a workspace build's take of every slot, past the ceiling with no live holder, runs with what it holds
    let all = take_every(&every, "every\n", &mut quiet);
    assert!(all.hold.is_none() && all.waited.is_some());
    drop(held);
}
