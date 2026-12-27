// The hand-in's Phase lines, which say what a builder held in the foreground by `make builder-done` was waiting on. Each step writes
// one line whose `src` is `hand-in` - never `land`, which the readers count as a landing - and each check of the first pass writes one
// `pass:<name>` line.

use std::path::Path;
use std::time::SystemTime;

use l7r_gate_core::ci::fixtures::{git, put};
use serde_json::Value;

use super::super::lane_started;
use super::{
    at_hand_in, commit, handed, handed_in, landed, nothing_done, pool, pushed, with_origin, Asked,
};
use super::{clear, tool};

// Every Phase line in the clone's event logs, in the order written.
fn lines(root: &Path) -> Vec<Value> {
    let mut logs: Vec<_> = std::fs::read_dir(root.join(".git/l7r-events"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    logs.sort();
    logs.iter()
        .flat_map(|p| {
            std::fs::read_to_string(p)
                .unwrap_or_default()
                .lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .collect::<Vec<_>>()
        })
        .filter(|v| v["ev"] == "Phase")
        .collect()
}

// The hand-in's steps written, each with its code.
pub(super) fn steps(root: &Path) -> Vec<(String, i64)> {
    steps_of(root, None)
}

// [`steps`] of `task`'s hand-ins alone, where one is named: the steps and the first pass's checks, without the parts of a step
// ([`parts`]).
pub(super) fn steps_of(root: &Path, task: Option<&str>) -> Vec<(String, i64)> {
    every(root, task)
        .into_iter()
        .filter(|(s, _)| s.starts_with("pass:") || !s.contains(':'))
        .collect()
}

// The parts `step` wrote of itself (`<step>:<part>`), each by its part's name, in the order written.
fn parts(root: &Path, step: &str) -> Vec<String> {
    let head = format!("{step}:");
    every(root, None)
        .into_iter()
        .filter_map(|(s, _)| s.strip_prefix(&head).map(str::to_owned))
        .collect()
}

fn every(root: &Path, task: Option<&str>) -> Vec<(String, i64)> {
    lines(root)
        .iter()
        .filter(|l| l["src"] == "hand-in" && task.is_none_or(|t| l["task"] == t))
        .map(|l| {
            (
                l["step"].as_str().unwrap_or_default().to_owned(),
                l["code"].as_i64().unwrap_or(-99),
            )
        })
        .collect()
}

pub(super) fn named(list: &[(&str, i64)]) -> Vec<(String, i64)> {
    list.iter().map(|(s, c)| ((*s).to_owned(), *c)).collect()
}

#[test]
fn a_hand_in_writes_a_phase_line_for_each_step_and_none_a_reader_counts_as_a_landing() {
    let (dir, root, tree) = pool("hand-in-phases");
    with_origin(&dir, &root);
    pushed(&root, "main's", &[("rust/main.rs", "fn main_s() {}\n")]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    landed(&handed(&tree, "origin", &clear));
    assert_eq!(
        steps(&root),
        named(&[
            ("found", 0),
            ("ready", 0),
            ("fetch", 0),
            ("apply", 0),
            ("settle", 0),
            ("write", 0),
            ("first-pass", 0),
            ("tick", 0),
            ("commit", 0),
            ("keep", 0),
            ("end", 0)
        ])
    );
    // apply and keep each say their parts, so that a long one says which part ran long
    assert_eq!(
        parts(&root, "apply"),
        ["sweep", "scratch", "detach", "pick"]
    );
    let keep = ["claims", "refs", "log", "release", "marks", "next", "list"];
    assert_eq!(parts(&root, "keep"), keep);
    // and what the hand-in writes before its checks, which no line said while it took 41% of the hand-ins' time (S166)
    assert_eq!(parts(&root, "write"), ["own", "rows", "lists"]);
    // the tick says its parts too: its staging, its index and its tree's root. 9001 has no spec directory to tick in here; the closing
    // report's ask and each task's tick are in `own_tick`'s tests
    assert_eq!(parts(&root, "tick"), ["stage", "index", "root"]);
    let all = lines(&root);
    assert!(all.iter().all(|l| l["src"] != "land"));
    let part = all.iter().find(|l| l["step"] == "keep:next").unwrap();
    assert_eq!(
        (part["task"].as_str(), part["code"].as_i64()),
        (Some("T01"), Some(0))
    );
    let end = all.last().unwrap();
    let got = (end["task"].as_str(), end["feature"].as_str());
    assert_eq!(got, (Some("T01"), Some("9001")));
    assert!(end["t0"].is_string() && end["t1"].is_string() && end["make"].is_string());
    assert_eq!(end["clone"].as_str(), Some(&*tree.to_string_lossy()));
}

#[test]
fn a_refused_first_pass_and_a_conflict_are_said_by_their_steps_codes() {
    let (_dir, root, tree) = pool("hand-in-phases-red");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let owed = |_: &Asked| vec!["the plan review is owed".to_owned()];
    nothing_done(&root, &handed(&tree, "clone", &owed), 2, "first pass");
    // the clone's base: no fetch; the pass refused, so no commit and no keep
    assert_eq!(
        steps(&root),
        named(&[
            ("found", 0),
            ("ready", 0),
            ("apply", 0),
            ("settle", 0),
            ("write", 0),
            ("first-pass", 1),
            ("end", 2)
        ])
    );
    let (_dir, root, tree) = pool("hand-in-phases-conflict");
    commit(&root, "the clone's", &[("rust/lib.rs", "fn clone() {}\n")]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    nothing_done(&root, &handed(&tree, "clone", &clear), 2, "STOPPED");
    assert_eq!(
        steps(&root),
        named(&[
            ("found", 0),
            ("ready", 0),
            ("apply", 1),
            ("settle", 2),
            ("end", 2)
        ])
    );
}

#[test]
fn a_resume_and_the_refusals_before_any_apply_are_said_by_their_own_lines() {
    // a resume's reading of its stop, and the asks before the scratch commit, have lines too, so that no time goes unaccounted for
    let (_dir, root, tree) = pool("hand-in-phases-resume");
    commit(&root, "the clone's", &[("rust/lib.rs", "fn clone() {}\n")]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    nothing_done(&root, &handed(&tree, "clone", &clear), 2, "STOPPED");
    let first = steps(&root).len();
    nothing_done(&root, &handed(&tree, "clone", &clear), 2, "STOPPED");
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    landed(&handed(&tree, "clone", &clear));
    assert_eq!(
        steps(&root)[first..],
        named(&[
            ("found", 0),
            ("ready", 0),
            ("resume", 1),
            ("settle", 2),
            ("end", 2),
            ("found", 0),
            ("ready", 0),
            ("resume", 0),
            ("settle", 0),
            ("write", 0),
            ("first-pass", 0),
            ("tick", 0),
            ("commit", 0),
            ("keep", 0),
            ("end", 0)
        ])
    );
    // a scratch ref this tree did not leave: the resume's refusal, its line code 2
    let (_dir, root, tree) = pool("hand-in-phases-resume-refused");
    git(&tree, &["update-ref", "refs/l7r/hand-in/9001-T01", "HEAD"]);
    nothing_done(
        &root,
        &handed(&tree, "clone", &clear),
        2,
        "this tree did not leave it",
    );
    assert_eq!(
        steps(&root),
        named(&[("found", 0), ("ready", 0), ("resume", 2), ("end", 2)])
    );
    // the refusals asked before any base: the `ready` line's code is 2
    let (_dir, root, tree) = pool("hand-in-phases-unready");
    nothing_done(&root, &handed(&tree, "clone", &clear), 2, "nothing");
    assert_eq!(
        steps(&root),
        named(&[("found", 0), ("ready", 2), ("end", 2)])
    );
}

#[test]
fn each_check_of_a_hand_in_s_first_pass_writes_its_line_by_name_and_a_refusing_gate_its_code() {
    let (fx, tree) = at_hand_in("hand-in-phases-pass");
    let base = l7r_gate_core::ci::fixtures::git(&fx.root, &["rev-parse", "HEAD"]);
    let line = format!("{} {base}", tool("gates/plan-gate.sh"));
    fx.answer(&line, "rc", "1");
    fx.answer(&line, "out", "T1's plan review is owed\n");
    let said = handed_in(&fx, &tree);
    assert_eq!(said.code, 2, "{}", said.stderr);
    let got: Vec<(String, i64)> = steps(&fx.root)
        .into_iter()
        .filter(|(s, _)| s.starts_with("pass:") || s == "first-pass")
        .collect();
    assert_eq!(
        got,
        named(&[
            ("pass:history", 0),
            ("pass:task-rows", 0),
            ("pass:records:rows", 0),
            ("pass:records:carries", 0),
            ("pass:records:known", 0),
            ("pass:records", 0),
            ("pass:coverage-exempt", 0),
            ("pass:ledger", 0),
            ("pass:others", 0),
            ("pass:claims-gate.sh", 0),
            ("pass:review-gate.sh", 0),
            ("pass:plan-gate.sh", 1),
            ("pass:entry-gate.sh", 0),
            ("pass:push-checks", 0),
            ("first-pass", 1)
        ])
    );
    // filed with the hand-in's task under its feature's spec directory, as the hand-in's own steps are
    let all = lines(&fx.root);
    let pass = all.iter().find(|l| l["step"] == "pass:history").unwrap();
    let got = (pass["task"].as_str(), pass["feature"].as_str());
    assert_eq!(got, (Some("T1"), Some("449-x")));
    let found = all.iter().find(|l| l["step"] == "found").unwrap();
    assert_eq!(found["feature"].as_str(), Some("449-x"));
}

// A landing's own first pass files its checks under `land`, never as a hand-in's: a reader of the hand-ins counts none of them.
#[test]
fn a_landing_s_own_first_pass_writes_no_hand_in_line() {
    let (fx, _tree) = at_hand_in("hand-in-phases-landing");
    let d = fx.root.join("specs/open/features/449-x");
    let _ = fx.land.cheap_refusals(
        &d,
        &["T1".to_owned()],
        "449 T1: the work",
        &super::super::Pass::Landing,
        None,
    );
    let all = lines(&fx.root);
    assert!(all.iter().any(|l| l["step"] == "pass:history"), "{all:?}");
    assert!(all.iter().all(|l| l["src"] == "land"), "{all:?}");
}

#[test]
fn the_lane_s_start_is_a_line_of_a_hand_in_that_started_it_and_of_nothing_else() {
    let (_dir, root, tree) = pool("hand-in-phases-lane");
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let began = SystemTime::now();
    // a hand-in that did not start it, a landing's arguments, and too few words
    lane_started(&words(&["--hand-in", "T01", "9001"]), &tree, began, false);
    lane_started(&words(&["9001", "T01", "x"]), &tree, began, true);
    lane_started(&words(&["--hand-in"]), &tree, began, true);
    assert_eq!(steps(&root), Vec::new());
    lane_started(
        &words(&["--hand-in", "T01,T02 T03", "9001"]),
        &tree,
        began,
        true,
    );
    assert_eq!(steps(&root), named(&[("lane-start", 0)]));
    let line = &lines(&root)[0];
    let got = (line["task"].as_str(), line["feature"].as_str());
    assert_eq!(got, (Some("T01"), Some("9001")));
}
