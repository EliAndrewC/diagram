use super::super::tests::Clone;
use super::*;
use crate::checks::tests::{git, put};

// Would catch a fix that went round the command and is never seen, one that a tool, a hand-in or kept answers account for listed, and a
// checklist changed by hand passed over.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_with_no_answers_listed.
#[test]
fn a_fix_that_went_round_the_command_is_listed_once_a_day() {
    let c = Clone::new("asking-strays");
    assert_eq!(c.pass(1.0, &list).unwrap(), "");
    let commit = |path: &str, said: &str| {
        put(&c.dir, path, said);
        git(&c.dir, &["add", "-A"]);
        git(&c.dir, &["commit", "-qm", said]);
        c.head()
    };
    commit("scripts/a.sh", "a script by hand");
    commit("docs/process/hand-edit-checklist.md", "a checklist by hand");
    commit(".claude/workflows/a.js", "a workflow by hand");
    for n in 0..10 {
        commit("rust/a.rs", &format!("more {n}"));
    }
    commit("specs/a.md", "a filing");
    commit(
        "rust/b.rs",
        "a task\n\nLedger-rows: written by the hand-in (486 T09)",
    );
    commit("rust/c.rs", "eject: revert T1");
    let answered = commit("rust/d.rs", "answered for");
    c.fix(&answered, &json!({"verdict": "CLEAR"}));
    c.fix(&"e".repeat(40), &Value::Null);
    git(&c.dir, &["update-ref", "refs/heads/develop", "HEAD"]);
    assert_eq!(c.pass(2.0, &list).unwrap(), "");
    assert!(c
        .pass(25.0, &list)
        .unwrap()
        .contains("14 hand fix(es) that nobody can judge"));
    let filed = c.filed();
    assert_eq!((filed.len(), &filed[0].mark), (2, &filed[1].mark));
    let note = &filed
        .iter()
        .find(|f| f.note.contains("no answers kept"))
        .unwrap()
        .note;
    assert!(note.contains("no answers kept, 13: ") && note.contains("; and 1 more"),);
    for not in ["a filing", "a task", "eject", "answered for"] {
        assert!(!note.contains(not), "{not}: {note}");
    }
    assert!(filed
        .iter()
        .any(|f| f.note.contains("not on develop, 1: eeeeeeeeee a fix")));
    assert_eq!(c.pass(26.0, &list).unwrap(), "");
    // and each once alone
    assert_eq!(c.pass(49.0, &list).unwrap(), "");
}
