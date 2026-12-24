// `make stop-pass`: one hold's lines, one reason.

use super::{given, pass};
use crate::guards::escalation_hooks::write_fields;

// A pass is refused for another rule, for a reason of one word, where nothing was held and where it cannot be written; given, it stands
// for the lines the rule last held over and for no others.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn a_pass_is_one_hold_s() {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new("guard-stop-pass");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let no = |rule: &str, why: &str, words: &str| {
        let said = pass(&d, rule, why);
        assert_ne!(said.code, 0);
        assert!(said.stderr.contains(words), "{}", said.stderr);
    };
    no("promise", "done this turn", "RULE= is one of owed, unfiled");
    no("owed", "done", "two words or more");
    no(
        "owed",
        "done this turn",
        "no Stop has been held by the owed",
    );
    write_fields(&d, &[("owed_seen", "k1".to_owned())]);
    let said = pass(&d, "owed", "done this turn");
    assert_eq!(
        (said.code, given(&d, "owed", "k1").as_deref()),
        (0, Some("done this turn"))
    );
    assert_eq!(given(&d, "owed", "k2"), None);
    assert_eq!(given(&d, "unfiled", "k1"), None);
    let rows = d.join(".git/l7r-stop-passes.jsonl");
    std::fs::remove_file(&rows).unwrap();
    std::fs::create_dir(&rows).unwrap();
    no("owed", "done this turn", "could not be written");
}
