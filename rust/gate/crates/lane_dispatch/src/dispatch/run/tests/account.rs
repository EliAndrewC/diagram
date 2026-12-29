// A run-list dispatch whose account refuses the start (a key account with no secrets file, or every key spent) runs no brief, so
// it takes no tree, and writes its refusal's move, saying why.

use karo_lane::tiers::{set, BUILDER_ACCOUNT};

use super::super::{next, REFUSED};
use super::{repo, run_list, BY, PROGRAM};

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts BUILDER_ACCOUNT_BY_KNOB.account_by_knob.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_not_login.
#[test]
fn a_run_list_pick_on_a_refused_account_briefs_nothing_and_says_why() {
    let (t, common) = repo("t26-account");
    run_list(&common, &["499 T26"], "2026-12-20T20:00:00Z");
    set(t.path(), BUILDER_ACCOUNT, "julie", BY).unwrap();
    let env = |k: &str| (k == PROGRAM).then(|| "/no/such/claude".to_owned());
    let briefed = t.path().join("briefed");
    let brief = format!("touch {}; exit 2", briefed.display());
    let made = next(
        &common,
        &env,
        "2026-12-20T20:01:00Z",
        Some(("499 T26".to_owned(), brief)),
    );
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["move"], REFUSED);
    let said = made[0]["said"].as_str().unwrap();
    assert!(
        said.starts_with("refused: builder-account is julie but its secrets file "),
        "{said}"
    );
    assert!(!briefed.exists());
}
