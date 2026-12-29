// Every verb the program names reaches its arm, a word it does not know refused by its crate; another area's verb has none.

use super::{arm, cli, dispatch, VERBS};

#[test]
fn every_verb_named_reaches_its_command_and_no_other() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    for verb in VERBS {
        assert!(arm(verb).is_some(), "{verb}");
        let r = cli(&[(*verb).to_owned(), "--no-such-word".to_owned()]);
        assert_ne!(r.code, 0, "{verb}: {}", r.stderr);
    }
    for other in ["lane", "land", "plan", "x"] {
        assert!(arm(other).is_none(), "{other}");
    }
    assert!(dispatch(&[]).is_none());
    assert_eq!(
        cli(&["lane".to_owned()]).stderr,
        format!("{}: no subcommand lane\n", super::NAME)
    );
}
