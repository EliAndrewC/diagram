// RED FIRST, 477 T604: `make queue-add WAITS=` on an entry already open amends that line's waits in place, adding to what it waits
// on, never a second line; with no WAITS= it is refused as before, the refusal naming the amendment. WHY: 485 T136-T140 stood READY
// for an hour on 2026-12-16 though the session had asked them to wait on T130-T135 - `make queue-add` refused a task already queued,
// and only a guard-escaped plain edit of queue.txt set their waits.

use super::ask;
use crate::builder_tree::tests::layout_world;

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn waits_on_an_entry_already_queued_amend_its_line_in_place() {
    let (_dir, root) = layout_world("queue-add-amend");
    let at = root.join("specs/9001-x/queue.txt");
    let first = ask(
        "queue-add",
        &["T01", "9001", "fix", "", "", "", "docs/g.md"],
        &root,
    );
    assert_eq!(first.code, 0, "{}", first.stderr);
    let lines = std::fs::read_to_string(&at).unwrap().lines().count();
    let waits = |w: &str| {
        ask(
            "queue-add",
            &["T01", "9001", "fix", "", "", "", "", w],
            &root,
        )
    };
    let amended = waits("T02 T03");
    assert_eq!(amended.code, 0, "{}", amended.stderr);
    assert_eq!(
        amended.stdout,
        "queue-add: specs/9001-x/queue.txt line 6 amended: T01 fix crates=- files=docs/g.md waits=T02,T03\n"
    );
    let text = std::fs::read_to_string(&at).unwrap();
    assert_eq!(text.lines().count(), lines, "{text}");
    assert!(
        text.ends_with("\nT01 fix crates=- files=docs/g.md waits=T02,T03\n"),
        "{text}"
    );
    // a second amendment adds to the waits, a wait already there named once
    let again = waits("T03,alone");
    assert_eq!(again.code, 0, "{}", again.stderr);
    let text = std::fs::read_to_string(&at).unwrap();
    assert!(
        text.ends_with("\nT01 fix crates=- files=docs/g.md waits=T02,T03,alone\n"),
        "{text}"
    );
    // a wait on a task with no box is still refused, the line left as it is
    let unboxed = waits("T99");
    assert_eq!(unboxed.code, 2);
    assert!(
        unboxed.stderr.contains("waits=T99: T99 has no box"),
        "{}",
        unboxed.stderr
    );
    assert_eq!(std::fs::read_to_string(&at).unwrap(), text);
    // a bundle overlapping the entry is no amendment of it: refused as before
    let bundle = ask(
        "queue-add",
        &["T01,T02", "9001", "fix", "", "", "", "", "T03"],
        &root,
    );
    assert_eq!(bundle.code, 2, "{}", bundle.stdout);
    assert!(
        bundle
            .stderr
            .contains("T01,T02 fix overlaps T01 fix, already queued"),
        "{}",
        bundle.stderr
    );
    assert_eq!(std::fs::read_to_string(&at).unwrap(), text);
}
