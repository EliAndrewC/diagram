//! A RED ALONE BATCH'S REPAIR (465 T03, lane-48's f83): a batch of develop's own commits with no hand-in (the lane's
//! `snapshot/alone.rs`, 464 T163) files ONE `integrate` entry `why` `review`, `red` or `push` with no `eject` line - nothing is
//! ejected - so rule 1 never offered it and the tip waited, held, for a builder nobody was told to send.

use std::path::{Path, PathBuf};

use super::super::*;
use super::{git, put, sha};
use crate::tempdir::TempDir;

const WHO: [&str; 4] = ["-c", "user.name=t", "-c", "user.email=t@t"];

/// A clone whose `origin/main` stands at `base`, and develop's tip `d` a commit ahead of it.
fn clone(tag: &str) -> (TempDir, PathBuf, String, String) {
    let dir = TempDir::new(&format!("builder-queue-repairs-alone-{tag}"));
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "trunk"]);
    let commit = |m: &str| {
        git(
            &clone,
            &[&WHO[..], &["commit", "-q", "--allow-empty", "-m", m]].concat(),
        );
        sha(&clone, "HEAD")
    };
    let base = commit("base");
    git(&clone, &["update-ref", "refs/remotes/origin/main", &base]);
    let d = commit("engine code on develop");
    (dir, clone.join(".git"), base, d)
}

fn ids(rs: &[Repair]) -> Vec<&str> {
    rs.iter().map(|r| r.id.as_str()).collect()
}

/// The lane's log of an alone batch `id` over `d` that ended with nothing landed.
fn ended(common: &Path, id: &str, d: &str, alone: bool) {
    let batch = format!(
        r#"{{"utc": "2026-12-01T01:00:00Z", "event": "batch", "batch": "{id}", "mode": "snapshot", "snapshot": "{d}", "changes": [], "alone": {alone}}}"#
    );
    let landed = format!(
        r#"{{"utc": "2026-12-01T01:10:00Z", "event": "landed", "batch": "{id}", "landed": [], "alone": {alone}}}"#
    );
    put(
        &common.join("l7r-lane/lane.jsonl"),
        &format!("{batch}\n{landed}\n"),
    );
}

fn entry(id: &str, batch: &str, why: &str, units: &str, attempt: &str) -> String {
    format!(
        r#"{{"utc": "2026-12-01T01:10:00Z", "repair": "{id}", "feature": "464-develop-to-main-tier", "tasks": [], "kind": "integrate", "ejected": [], "batch": "{batch}", "why": "{why}", "units": [{units}], "attempt": "{attempt}"}}"#
    )
}

/// RED FIRST (f83): a red gate's entry is offered - held as a `why` `main` entry is, its id its task and `main` its feature - until a
/// done line answers it, or `origin/main` holds the snapshot it was formed over (landed by another route).
#[test]
fn a_red_alone_batch_s_repair_is_offered_until_answered_or_main_holds_its_snapshot() {
    let (_dir, common, base, d) = clone("red");
    let clone = common.parent().unwrap();
    ended(&common, "lane-48", &d, true);
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!(
            "{}\n",
            entry(
                "r5",
                "lane-48",
                "red",
                r#""rust/gate/crates/lane test""#,
                "/a/lane-48-1.log"
            )
        ),
    );
    let o = offer(&common, &[]);
    assert_eq!(ids(&o.ready), ["r5"], "{:?}", o.passed);
    let r = &o.ready[0];
    assert!(r.alone());
    assert_eq!(
        (r.key.as_str(), r.tasks.clone(), r.snapshot.as_str()),
        ("main", vec!["r5".to_owned()], d.as_str())
    );
    assert_eq!(
        r.command(),
        "make builder-brief T=r5 F=main KIND=fix CRATE=\"rust/gate/crates/lane\" REPAIR=r5"
    );
    assert_eq!(r.read(), "the gate's output /a/lane-48-1.log");
    // its tree held: in flight
    let held = vec![crate::builder_pool::Tree {
        tree: common.join("x"),
        feature: "main".to_owned(),
        tasks: vec!["r5".to_owned()],
        since: String::new(),
    }];
    assert!(offer(&common, &held).ready.is_empty());
    // main holds the snapshot (another batch landed it): closed
    git(clone, &["update-ref", "refs/remotes/origin/main", &d]);
    assert!(open(&common).is_empty());
    git(clone, &["update-ref", "refs/remotes/origin/main", &base]);
    assert_eq!(ids(&open(&common)), ["r5"]);
    // answered: closed
    put(
        &common.join("builder-pool.log"),
        r#"{"utc": "2026-12-01T02:00:00Z", "event": "done", "detail": "main r5", "commit": "fff", "repair_of": "r5"}
"#,
    );
    assert!(open(&common).is_empty());
}

/// A red review's entry reads its findings where the tier review's log holds them, and names no crate; a refused push's reads the
/// push's output. An entry of a batch that did not form alone (T19's push failed twice) is not this rule's: rule 1 keeps it closed
/// with no `eject` line.
#[test]
fn a_red_review_s_and_a_push_s_entries_are_read_as_theirs_and_only_an_alone_batch_s_are_this_rule_s(
) {
    let (_dir, common, _base, d) = clone("review");
    ended(&common, "lane-48", &d, true);
    let units = r#""review f83 edge", "review f84 edge""#;
    let lines = [
        entry(
            "r5",
            "lane-48",
            "review",
            units,
            "/c/l7r-lane/tier-review.jsonl",
        ),
        entry(
            "r6",
            "lane-48",
            "push",
            r#""! [rejected]""#,
            "git push of the candidate: ! [rejected]",
        ),
        entry("r7", "lane-49", "push", r#""! [rejected]""#, "/a/push.log"),
    ];
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!("{}\n", lines.join("\n")),
    );
    let all = open(&common);
    assert_eq!(ids(&all), ["r5", "r6"]);
    assert_eq!(
        all[0].read(),
        "the tier review's findings in /c/l7r-lane/tier-review.jsonl: review f83 edge; review f84 edge"
    );
    assert!(all[0].crates().is_empty());
    assert_eq!(
        all[1].read(),
        "the push's output git push of the candidate: ! [rejected]"
    );
    // a batch that is no alone one: its entry is not offered by this rule
    ended(&common, "lane-48", &d, false);
    assert!(open(&common).is_empty());
}
