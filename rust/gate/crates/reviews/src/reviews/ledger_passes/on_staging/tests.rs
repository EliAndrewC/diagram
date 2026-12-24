// A landing's refusal and the session's filing's read `staging`'s rows beside their own; a push that is not the lane's does not.

use serde_json::json;

use super::super::super::tests::{put, sh};
use super::super::cli;
use super::super::tests::{args, pass, world, HEAD};
use super::still_owed;

const L: [&str; 2] = ["--ledger", "docs/records/review-ledger.md"];
const ROW: &str = "| 2026-11-01 | glyph-check | s | PASS | - | nothing | - | nothing | 5 s | 1k in (0k cached) / 0.5k out |\n";

#[test]
fn a_row_filed_onto_staging_answers_a_landing_s_and_a_filing_s_refusal_and_not_a_push_s() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.staging_row_counts.
    let log = [pass(
        "glyph-check",
        "",
        "no agent",
        &json!({"segment": null}),
    )];
    let (_d, env) = world("on-staging", &log);
    let landing = args(&[&L[..], &["--refuse", "--landing", "449-x", "--tasks", "T5"]].concat());
    // no `staging`: the landing refuses on its own ledger
    assert_eq!(cli(&landing, &env).code, 1);
    // the row stands on `staging`, the landing's own ledger still without it
    put(
        &env.cwd,
        "docs/records/review-ledger/2026-11.md",
        &format!("{HEAD}{ROW}"),
    );
    sh(&env.cwd, "git add docs/records/review-ledger && git -c user.email=t@t -c user.name=t commit -qm rows && git update-ref refs/heads/staging HEAD");
    let got = cli(&landing, &env);
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    // the session's filing takes the row there too
    let filing = cli(&args(&[&L[..], &["--refuse", "--filing"]].concat()), &env);
    assert_eq!(filing.code, 0, "{}{}", filing.stdout, filing.stderr);
    // a push that names no landing is refused on what its tree's ledger lacks
    let push = cli(&args(&[&L[..], &["--refuse"]].concat()), &env);
    assert_eq!(push.code, 1);
}

#[test]
fn nothing_owed_reads_nothing() {
    let (_d, env) = world("on-staging-none", &[]);
    assert_eq!(still_owed(Vec::new(), &env.cwd), Ok(Vec::new()));
}
