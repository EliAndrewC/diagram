// THE CEILING ONLY PAST A HUNG HOLDER (`slot/hung.rs`): past the ceiling a call keeps waiting while a slot is held by a
// live compile of another process, and runs without one only where no holder is.

use std::sync::mpsc::channel;
use std::time::Duration;

use super::procs::process;
use super::slot::{quick, quiet, telling};
use crate::checks::scratch;
use crate::rustc::slot::hung::{compiling, live, signer};
use crate::rustc::slot::{lock_at, take, take_every, try_lock, Slots};

// A holder's process in a `/proc` of the test's own (`procs.rs`), a pid past any the kernel gives.
const PID: u32 = 5_000_001;

fn signed(pid: u32) -> String {
    format!("other (pid {pid}, make builder-checks): cargo test\n")
}

#[test]
fn a_signature_names_its_pid_and_a_tree_is_live_while_a_compiler_runs_in_it() {
    assert_eq!(signer(&signed(4321)), Some(4321));
    assert_eq!(signer("b2 (pid 77): cargo test --no-run\n"), Some(77));
    assert_eq!(signer("one\n"), None);
    assert_eq!(signer("x (pid none)"), None);
    let proc = scratch("hung-tree");
    // a make, a shell under it and its cargo; and a sleep beside them
    for (pid, comm, parent) in [
        (PID, "make", 1),
        (PID + 1, "sh", PID),
        (PID + 2, "cargo", PID + 1),
        (PID + 3, "sleep", 1),
    ] {
        process(&proc, pid, comm, parent);
    }
    assert!(compiling(&proc, PID) && compiling(&proc, PID + 2));
    assert!(!compiling(&proc, PID + 3), "no compiler in its tree");
    std::fs::remove_dir_all(proc.join((PID + 2).to_string())).unwrap();
    assert!(!compiling(&proc, PID), "its cargo gone");
    assert!(!compiling(&proc, PID + 2), "a pid gone is no compile");
    // a holder in the waiter's own process is never waited on, whatever runs under it
    let mine = scratch("hung-own");
    let held = take(&quick(&mine, 1), &signed(std::process::id()), &mut quiet).hold;
    assert!(held.is_some());
    process(&proc, std::process::id(), "cargo", 1);
    assert!(!live(&[&quick(&mine, 1)], &proc));
}

// Catches a free slot taken for a held one: a slot let go keeps its last signer's words, and that signer may be compiling elsewhere,
// so a call kept from the free slots by a build waiting ahead would wait on it with no end.
#[test]
fn past_the_ceiling_a_free_slot_s_old_signer_is_no_holder_whatever_it_compiles() {
    let dir = scratch("hung-freed");
    let proc = scratch("hung-freed-proc");
    process(&proc, PID, "cargo", 1);
    let slots = Slots {
        ceiling: Duration::ZERO,
        proc: proc.to_path_buf(),
        ..quick(&dir, 1)
    };
    let held = take(&slots, &signed(PID), &mut quiet).hold;
    assert!(live(&[&slots], &proc), "held, its signer compiling");
    drop(held);
    assert_eq!(
        std::fs::read_to_string(dir.join("slot-0")).unwrap(),
        signed(PID)
    );
    let ahead = std::fs::File::create(dir.join("ahead")).unwrap();
    assert_eq!(try_lock(&ahead), Ok(true));
    // asked first, so that a fault here is a red and no endless wait
    assert!(!live(&[&slots], &proc), "free, its signer compiling");
    let taken = take(&slots, "patient\n", &mut quiet);
    assert!(taken.hold.is_none() && taken.waited.is_some());
}

// Catches a slot let go by its file's close alone: a child another thread forks holds a copy of the open file until its exec, and the slot
// then read held through it, its last signer a live holder.
#[test]
fn a_slot_let_go_is_free_at_once_though_a_copy_of_its_open_file_stands() {
    let dir = scratch("hung-copied");
    let proc = scratch("hung-copied-proc");
    process(&proc, PID, "cargo", 1);
    let slots = quick(&dir, 1);
    let held = lock_at(&slots, 0, &signed(PID)).unwrap().unwrap();
    // the forked child's copy
    let copy = held.0.try_clone().unwrap();
    assert!(live(&[&slots], &proc));
    drop(held);
    assert!(!live(&[&slots], &proc), "free, though a copy stands");
    drop(copy);
}

#[test]
fn past_the_ceiling_a_call_waits_while_a_live_compile_holds_and_runs_without_once_it_is_gone() {
    let dir = scratch("hung-wait");
    let proc = scratch("hung-wait-proc");
    let cargo = process(&proc, PID, "cargo", 1);
    let held = take(&quick(&dir, 1), &signed(PID), &mut quiet).hold;
    assert!(held.is_some());
    let (slots, waiting) = telling(&dir, 1);
    let waiter = Slots {
        ceiling: Duration::ZERO,
        proc: proc.to_path_buf(),
        poll: Duration::from_millis(1),
        ..slots
    };
    let (tell, got) = channel();
    let every = Slots {
        ceiling: Duration::ZERO,
        proc: proc.to_path_buf(),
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
        std::fs::remove_dir_all(&cargo).unwrap();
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
