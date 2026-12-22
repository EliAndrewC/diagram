// THE NEXT DISPATCH'S WORDS (`super::super::step`; 451 T313, T395, 461 T178, 470 T17) on what the policy offers and the done task's
// own feature's queue as read. Which work is offered - an owed repair first, performance work of any queue, what is in flight or
// built passed over - is the policy's own tests' (`l7r_queue`'s `policy/tests.rs`).

use super::super::{step, Own, Pick, Said, LISTED};

fn pick() -> Pick {
    Pick {
        command: "make builder-brief T=T05 F=9002 KIND=fix".to_owned(),
        what: "9002 T05".to_owned(),
        why: "class perf first".to_owned(),
        clause: LISTED,
        tail: String::new(),
    }
}

// [`step`] of feature 9001 where the policy's pick is `pick`, the other unlisted work and the asides after it.
fn said(pick: Option<Pick>, own: &Own) -> String {
    let s = Said {
        more: "     more\n".to_owned(),
        pick,
        rest: "     rest\n".to_owned(),
        refused: None,
        over: Vec::new(),
    };
    step(s, ("9001-x", "9001"), own)
}

const PICKED: &str = "make builder-brief T=T05 F=9002 KIND=fix   (9002 T05: the scheduling policy's pick - class perf first)\n     more\n     rest\n";

// Catches a pick not named alone where the feature's queue was read or was never written (470 T17: no error of its missing file).
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_pick_is_named_alone_whether_or_not_the_feature_has_a_queue() {
    assert_eq!(said(Some(pick()), &Own::Queue("empty")), PICKED);
    assert_eq!(said(Some(pick()), &Own::Unqueued), PICKED);
}

// Catches a step 1 with no work to hand out that says nothing of why, or prints a file's error.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn with_no_pick_the_reason_is_said() {
    let empty = "the queue is empty: each entry is landed, built or in flight";
    let queued = format!("no next dispatch: {empty} (make queue F=9001)\n     rest\n");
    assert_eq!(said(None, &Own::Queue(empty)), queued);
    let unqueued = "no next dispatch: the scheduling policy ranks no work free to hand out, and feature 9001 has no queue.txt (make builder-next F=9001 names what each feature waits on)\n     rest\n";
    assert_eq!(said(None, &Own::Unqueued), unqueued);
}

// Catches a queue that could not be read left unsaid, its error printed past its first line, or the pick after it lost or unpadded.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_queue_that_cannot_be_read_is_said_and_the_pick_still_named_under_it() {
    let own = Own::Unread("no feature 9001 in this tree (/c)\nthe rest of it".to_owned());
    let unread = "no next dispatch named: no feature 9001 in this tree (/c) - make queue-add T=<task(s)> KIND=<kind> F=9001-x starts the queue\n";
    assert_eq!(said(None, &own), format!("{unread}     rest\n"));
    let both = format!("{unread}     {PICKED}");
    assert_eq!(said(Some(pick()), &own), both);
}

// 477 T134: catches a pick named while every take is refused for the clone's own commits.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_refused_clone_is_said_in_place_of_any_pick() {
    let s = Said {
        more: String::new(),
        pick: Some(pick()),
        rest: String::new(),
        refused: Some("file them".to_owned()),
        over: Vec::new(),
    };
    let said = step(s, ("9001", "9001"), &Own::Unqueued);
    assert_eq!(said, "no next dispatch: file them\n");
}

// The queue's command lines, reached from their own crate (the `task` crate's dispatch test reaches them only through its `cli`):
// catches one asked outside any repository answering with a file's error or as done.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn a_queue_command_line_outside_any_repository_is_refused_under_its_verb() {
    let said = super::super::cli("queue-add", &[], std::path::Path::new("/"));
    assert_eq!(said.code, 2);
    assert!(said.stderr.starts_with("queue-add: "), "{}", said.stderr);
}
