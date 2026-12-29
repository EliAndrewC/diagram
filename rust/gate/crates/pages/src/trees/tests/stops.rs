// A queue stopped by `make page-session STOP=`: its reason left for the runner and its session ended, over a fake process table, no real
// process signaled.

use std::cell::RefCell;

use karo_maps_shared::page_queue::{mark, stop_asked};

use super::{put, Site};
use crate::stop::{cli, Act};

const SID: &str = "11111111-1111-4111-8111-111111111111";

// A queue running in `pages` as pid 41, its session as pid 42, and its run log's path.
fn queue(tag: &str) -> (Site, String) {
    let s = Site::new(tag);
    assert_eq!(s.take(&[]).0.as_deref(), Ok("pages"));
    let log = s.dir.join("run-1.log").to_string_lossy().into_owned();
    put(
        &s.dir,
        "run-1.log",
        &format!("started x a.md\nended x rc=0\nstarted {SID} b.md\n"),
    );
    mark(&s.tree("pages"), 41, &log).unwrap();
    put(&s.dir, "41/cmdline", &format!("karo-gate\0{log}\0"));
    put(
        &s.dir,
        "42/cmdline",
        &format!("claude\0--session-id\0{SID}\0"),
    );
    (s, log)
}

// Asserts PAGES_TREE_FILED_AT_QUEUE_END.stopped_by_command.
#[test]
fn a_stop_leaves_its_reason_and_ends_the_session_until_the_runner_says_so() {
    let (s, log) = queue("stops-asked");
    let sent = RefCell::new(Vec::new());
    let end = |pid| sent.borrow_mut().push(pid);
    // the runner's own line, once its session has ended
    let nap = |_| put(&s.dir, "run-1.log", "STOPPED by x\n");
    let args = ["pages".to_owned(), " past the\n count ".to_owned()];
    let r = cli(
        &s.world(),
        &args,
        &Act {
            end: &end,
            nap: &nap,
        },
    );
    assert_eq!((r.code, r.stderr.as_str()), (0, ""));
    assert!(
        r.stdout.contains("the queue in pages is stopped"),
        "{}",
        r.stdout
    );
    assert_eq!(*sent.borrow(), [42]);
    let why = stop_asked(&s.tree("pages"), &log);
    assert_eq!(
        why.as_deref(),
        Some("by make page-session STOP=pages: past the count")
    );
}

// Catches a runner gone with no line of its stop reported as stopped, and one that never answers waited on for good.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.stopped_by_command.
#[test]
fn a_stop_the_runner_does_not_answer_is_told_apart() {
    let (s, _) = queue("stops-unanswered");
    let args = ["pages".to_owned(), "a reason".to_owned()];
    let naps = RefCell::new(0);
    let nap = |_| *naps.borrow_mut() += 1;
    let r = cli(
        &s.world(),
        &args,
        &Act {
            end: &|_| (),
            nap: &nap,
        },
    );
    assert_eq!((r.code, *naps.borrow()), (2, 60));
    assert!(
        r.stderr
            .contains("(pid 41) was asked to stop and has not said so"),
        "{}",
        r.stderr
    );
    let r = cli(
        &s.world(),
        &args,
        &Act {
            end: &|_| (),
            nap: &|_| s.ended(41),
        },
    );
    assert_eq!(r.code, 0);
    assert!(
        r.stdout.contains("ended before the stop reached it"),
        "{}",
        r.stdout
    );
}

// Asserts PAGES_TREE_FILED_AT_QUEUE_END.stopped_by_command.
#[test]
fn a_stop_of_no_queue_or_for_no_reason_is_refused() {
    let s = Site::new("stops-refused");
    assert_eq!(s.take(&[]).0.as_deref(), Ok("pages"));
    let said = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let r = cli(&s.world(), &args, &Act::standing());
        assert_eq!(r.code, 2);
        r.stderr
    };
    assert!(said(&["pages"]).contains("REASON="));
    assert!(said(&["b13", "x"]).contains("b13 is no pages tree"));
    assert!(said(&["pages", "x"]).ends_with("no queue runs in pages\n"));
    put(&s.dir, "7/comm", "claude\n");
    std::os::unix::fs::symlink(s.tree("pages"), s.dir.join("7/cwd")).unwrap();
    assert!(said(&["pages", "x"]).contains("started by hand stands in it"));
}
