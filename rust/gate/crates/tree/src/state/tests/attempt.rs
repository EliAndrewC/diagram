// The green of a gate that kept checks unrun, and the runs that may read it.

use super::super::{answer, read, GREEN};
use super::repo;

// A green that kept crate checks unrun is read by its own attempt alone, renewed no wider than it stands, and replaced by a whole one,
// which it never replaces. Read as whole, it would have the next gate skip the checks it left.
// Asserts PUSH_NEEDS_GREEN_GATE.stamped_on_green.
#[test]
fn an_attempts_green_is_reused_by_no_other_run() {
    let (_dir, dir) = repo("attempt");
    let at = |attempt: Option<&str>, args: &[&str]| {
        let words: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        answer(&words, &dir, attempt.map(str::to_owned))
    };
    let own = ["write", GREEN, "done", "--this-attempt"];
    let unnamed = at(None, &own);
    assert_eq!(unnamed.code, 1);
    assert!(unnamed
        .stderr
        .contains("KARO_LANE_ATTEMPT names no attempt"));
    assert!(read(&dir).unwrap().is_none());

    let two = Some("lane-1-2");
    assert_eq!(at(two, &own).code, 0);
    let codes = || [two, Some("lane-1-3"), None].map(|a| at(a, &["verified-done"]).code);
    assert_eq!(codes(), [0, 1, 1]);
    assert!(at(None, &["verified-done"])
        .stdout
        .contains("for lane attempt lane-1-2 alone"));
    assert_eq!(at(two, &["kept-for"]).stdout, "--this-attempt\n");
    assert_eq!(at(two, &["write", GREEN, "done", "reused"]).code, 0);
    assert_eq!(codes(), [0, 1, 1]);

    assert_eq!(at(None, &["write", GREEN, "done"]).code, 0);
    assert_eq!(at(two, &own).code, 0);
    assert_eq!(codes(), [0, 0, 0]);
    assert_eq!(at(two, &["kept-for"]).stdout, "");
}
