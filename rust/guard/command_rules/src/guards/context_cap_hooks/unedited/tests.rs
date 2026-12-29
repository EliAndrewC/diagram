// The look at a builder past two thirds of its cap: what counts as its own edit, who is told, and once.

use std::path::Path;

use serde_json::{json, Value};

use super::super::tests::{call, no_tree, none, Fixture, AID};
use super::super::{answer, judge, Said, CONTEXT_CAP_TOKENS};
use super::{edited, notice, notice_at, parted, Look};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const LONG_AGO: &str = "2001-01-01T00:00:00.000Z";
const AHEAD: &str = "2999-01-01T00:00:00.000Z";

fn brief(served: &str, kind: &str, tree: &Path) -> String {
    let tree = tree.display();
    format!("BUILDER-BRIEF {served} KIND={kind} JOBS=1 TREE={tree}\nSTOP POINT ({kind}): x\n")
}

// A fixture whose builder, `tokens` into its context, was briefed to work in its tree at `began`.
fn builder(tag: &str, tokens: u64, began: &str) -> Fixture {
    let f = Fixture::new(tag, &[], None).held();
    dispatched(&f, "standalone S7", tokens, began);
    f
}

fn dispatched(f: &Fixture, served: &str, tokens: u64, began: &str) {
    let text = brief(served, "fix", &f.tree());
    let first = json!({"type": "user", "timestamp": began, "message": {"content": text}});
    f.transcript(AID, &[first, call(tokens)]);
}

fn look(f: &Fixture, tool: &str) -> Option<Look> {
    let input = f.input("builder", tool, json!({"command": "ls"}));
    match judge(&input, Path::new("/"), &none, CONTEXT_CAP_TOKENS, &no_tree) {
        Some(Said::Unedited(l)) => Some(l),
        None => None,
        other => panic!("{other:?}"),
    }
}

fn ask(input: Value) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input,
    };
    answer(&e, &Session::from_input(&e.input), Path::new("/"), &none)
}

// Would catch a notice said again at every call, or one lost to another guard's refusal: the mark is written only when
// the call passes, and after it nothing is said.
#[test]
fn a_builder_far_in_with_no_edit_is_told_once() {
    // Asserts BUILDER_CONTEXT_CAP.unedited_told.
    karo_os::log::quiet();
    let f = builder("unedited-once", 200_001, AHEAD);
    let said = ask(f.bash("builder", "ls"));
    let [Answer::Notice(text), Answer::OnPass(write)] = said.as_slice() else {
        panic!("{said:?}");
    };
    assert_eq!(*text, notice(200_001, CONTEXT_CAP_TOKENS, &f.tree()));
    assert!(text.contains("make task-add F=<feature> KIND=<kind>/<domain> TITLE="));
    assert!(text.contains("200001 tokens") && text.contains("cap of 300000"));
    assert_eq!(ask(f.bash("builder", "ls")).len(), 2);
    (write.apply)(&write.with);
    assert!(ask(f.bash("builder", "ls")).is_empty());
}

// Would catch an edited tree told it holds none, and a builder that has edited looked at again at every call.
#[test]
fn a_builder_that_has_edited_is_marked_and_told_nothing() {
    // Asserts BUILDER_CONTEXT_CAP.unedited_told.
    karo_os::log::quiet();
    let f = builder("unedited-edited", 250_000, LONG_AGO);
    std::fs::write(f.tree().join("new.rs"), "x").unwrap();
    let said = ask(f.bash("builder", "ls"));
    let [Answer::OnPass(write)] = said.as_slice() else {
        panic!("{said:?}");
    };
    (write.apply)(&write.with);
    assert_eq!(look(&f, "Bash"), None);
}

// Would catch an earlier builder's work, left in the tree, taken for this one's.
#[test]
fn an_edit_is_a_change_written_since_the_session_began() {
    // Asserts BUILDER_CONTEXT_CAP.unedited_told.
    let f = builder("unedited-since", 250_000, AHEAD);
    std::fs::write(f.tree().join("new.rs"), "x").unwrap();
    assert!(!edited(&f.tree(), AHEAD));
    assert!(edited(&f.tree(), LONG_AGO));
    assert!(edited(&f.tree(), ""));
    assert_eq!(look(&f, "Bash").unwrap().bare, Some(f.tree()));
}

// The bounds: not at the threshold, not in the call that edits, not where the brief's tree is gone.
#[test]
fn it_looks_only_past_the_threshold_and_not_in_an_edit() {
    // Asserts BUILDER_CONTEXT_CAP.unedited_told.
    assert_eq!(notice_at(CONTEXT_CAP_TOKENS), 200_000);
    assert_eq!(notice_at(150_000), 100_000);
    let f = builder("unedited-bounds", 200_000, AHEAD);
    assert_eq!(look(&f, "Bash"), None);
    dispatched(&f, "standalone S7", CONTEXT_CAP_TOKENS, AHEAD);
    assert!(look(&f, "Read").is_some());
    for tool in ["Edit", "Write", "NotebookEdit"] {
        assert_eq!(look(&f, tool), None, "{tool}");
    }
    dispatched(&f, "main r7", 250_000, AHEAD);
    assert_eq!(look(&f, "Bash"), None);
    let gone = brief("standalone S7", "fix", &f.tree().join("gone"));
    let first = json!({"type": "user", "message": {"content": gone}});
    f.transcript(AID, &[first, call(250_000)]);
    assert_eq!(look(&f, "Bash"), None);
}

// A measurement, a fix-up, a lane repair and a brief with no stop point cannot hand in one part and file the rest.
#[test]
fn only_a_task_that_can_be_parted_is_told() {
    // Asserts BUILDER_CONTEXT_CAP.unedited_told.
    let at = Path::new("/pool/b1");
    assert!(parted(&brief("451 T12", "build-half", at)).is_some());
    assert!(parted(&brief("451 T12", "measurement", at)).is_none());
    assert!(parted(&brief("451 T12", "fixup", at)).is_none());
    assert!(parted(&brief("main r12", "fix", at)).is_none());
    assert!(parted("BUILDER-BRIEF 451 T12 KIND=fix JOBS=1 TREE=/pool/b1\n").is_none());
    assert!(parted("no marker").is_none());
}
