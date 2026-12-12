//! RED FIRST (477 T396; r461, 2026-12-12): a red alone batch of develop's own commits files an integrate repair held under `main`,
//! and its brief's STOP POINT named `make plan-delta F=main` - refused by the plan steps, which read a feature's plan ("no single
//! specs/main* directory with a plan.md"). r461's builder put its section into 477's plan by hand, the feature of 477 T389, the one
//! commit the batch's review read. The brief names that feature and task, the plan steps' own form.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{common_of, env, run, words, world};

/// The STOP POINT line of a brief's block.
fn stop(out: &str) -> &str {
    out.lines()
        .find(|l| l.starts_with("STOP POINT ("))
        .unwrap_or_default()
}

/// r461's shape over the fixture: develop's own commit `subject` touching `path`, an alone batch over it whose review read it, red
/// on `unit`, and the repair entry it filed under `main`; the brief asked by `REPAIR=r1` alone, at review-tier `builder`.
fn briefed(tag: &str, subject: &str, path: &str, unit: &str) -> (String, String) {
    let (dir, root) = world(tag);
    put(
        &root,
        l7r_shared::switches::FILE,
        &serde_json::json!({"review-tier": {"state": "builder"}}).to_string(),
    );
    put(&root, path, "fn main() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", subject]);
    let sha = git(&root, &["rev-parse", "HEAD"]);
    // a `main` repair's tree stands at `staging`'s tip
    git(&root, &["update-ref", "refs/heads/staging", &sha]);
    let common = common_of(&root);
    put(
        &common,
        "l7r-lane/lane.jsonl",
        &format!("{{\"utc\":\"2026-12-12T13:06:05Z\",\"event\":\"batch\",\"batch\":\"lane-421\",\"mode\":\"snapshot\",\"snapshot\":\"{sha}\",\"changes\":[],\"alone\":true,\"engine\":[\"{path}\"],\"review_only\":[\"{sha}\"]}}\n"),
    );
    put(
        &common,
        "l7r-lane/repairs.jsonl",
        &format!("{{\"utc\":\"2026-12-12T13:14:15Z\",\"repair\":\"r1\",\"feature\":\"464-develop-to-main-tier\",\"tasks\":[],\"kind\":\"integrate\",\"ejected\":[],\"batch\":\"lane-421\",\"why\":\"red\",\"units\":[\"{unit}\"],\"attempt\":\"/l/lane-421-1.log\"}}\n"),
    );
    let r = run(
        &words(&["", "", "", "", "", "", "", "", "", "r1"]),
        &root,
        &env(&dir),
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    drop(dir);
    (stop(&r.stdout).to_owned(), r.stdout)
}

#[test]
fn an_alone_repair_names_the_feature_its_reds_trace_to() {
    let (stop, out) = briefed(
        "brief-traced",
        "9001 T05: develop's own change",
        "rust/gate/crates/x/src/lib.rs",
        "rust/gate/crates/x lint",
    );
    assert!(!stop.contains("F=main"), "{stop}");
    assert!(stop.contains("`### T05 repair r1 (<why>)` and its `### T05 Approach (checklist part A)` in specs/9001-x's open plan, `make decide F=9001 T=T05`, the plan review (`make plan-delta F=9001`)"), "{stop}");
    // the hand-in stays the entry's, under `main`
    assert!(out.contains("`make builder-done T=r1 F=main MSG="), "{out}");
    assert!(out.len() <= 2_000, "{}", out.len());
}

#[test]
fn an_alone_repair_no_commit_traces_names_how_to_find_its_feature() {
    let (stop, _) = briefed(
        "brief-untraced",
        "the lane's own words",
        "rust/gate/crates/x/src/lib.rs",
        "rust/gate/crates/x lint",
    );
    assert!(!stop.contains("F=main"), "{stop}");
    assert!(stop.contains("the open plan of the feature whose task's commit the reds trace to (`git log -1 --format=%s -- <path>` names it): `### T<n> repair r1 (<why>)`"), "{stop}");
}

#[test]
fn a_commit_off_the_red_crates_still_traces_where_none_is_on_them() {
    let (stop, _) = briefed(
        "brief-traced-off",
        "9002 T01: a feature no specs directory holds",
        "docs/x.md",
        "rust/gate/crates/x lint",
    );
    assert!(stop.contains("in specs/9002's open plan, `make decide F=9002 T=T01`, the plan review (`make plan-delta F=9002`)"), "{stop}");
}
