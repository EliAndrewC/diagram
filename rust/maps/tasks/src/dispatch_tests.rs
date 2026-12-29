// Which verb answers a command line.

use karo_gate_core::ci::fixtures::put;

use crate::tests::{held_repo, root_of};
use crate::{answer, dispatch};

// Catches a listed verb that no arm answers, whose program would then print its usage at every task's start.
#[test]
fn each_listed_verb_has_its_arm_and_any_other_the_usage() {
    let dir = held_repo("tasks-dispatch");
    let root = root_of(&dir);
    put(&root, "scripts/a.py", "x\n");
    let said = |words: &[&str], input: &str| {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        answer(&words, &root, &mut input.as_bytes(), &|_| None)
    };
    let usage = said(&["tasks"], "");
    assert_eq!(usage.code, 2);
    assert!(usage.stderr.starts_with("usage: karo-maps-tasks tasks "));
    for verb in ["may-start", "started", "unstarted", "all-wait", "briefed"] {
        let r = said(
            &["tasks", verb],
            "{\"feature\": \"9001-x\", \"tasks\": [{\"id\": \"T01\", \"text\": \"a\"}]}",
        );
        assert_eq!((r.code, r.stdout.as_str()), (0, ""), "{verb}: {}", r.stderr);
        for broken in ["{", "{\"feature\": \"9001-x\"}", "{\"tasks\": []}"] {
            let r = said(&["tasks", verb], broken);
            assert_eq!(r.code, 1, "{verb} {broken}");
            assert!(r.stderr.contains("the input"), "{}", r.stderr);
        }
    }
    let asked = "{\"words\": \"rendering\", \"asked\": true}";
    assert!(said(&["tasks", "filed"], asked)
        .stdout
        .contains("\"field\""));
    let asked = "{\"task\": \"T1\", \"text\": \"\", \"lines\": []}";
    assert!(said(&["tasks", "boxes"], asked).stdout.contains("\"held\""));
    let bad = answer(
        &["tasks".to_owned(), "started".to_owned()],
        &root,
        &mut [0xff_u8].as_slice(),
        &|_| None,
    );
    assert!(bad.stderr.contains("cannot be read"), "{}", bad.stderr);
    assert!(said(&["tasks", "phase-read"], "")
        .stderr
        .starts_with("usage: phase_sources.py"));
    assert_eq!(dispatch(&[]).map(|r| r.code), Some(2));
}
