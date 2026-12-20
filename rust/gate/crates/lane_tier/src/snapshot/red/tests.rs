// A span's revert applied at a prefix (feature 464 T42, the night's coverage debt): the revert's own diff where it applies, else the
// ejected commit reverted, else the error naming both.

use l7r_gate_core::ci::fixtures::{commit, git};

use super::bisect::apply_revert;
use super::events;

// `f.txt` written `x` by `e`, then `y`, then `z`; each of `r1` (made at `y`) and `r2` (made at `z`) its deletion, the revert's
// stand-in: (the tree, e, the commit at y, r1, r2).
fn chain(tag: &str) -> (l7r_base::tempdir::TempDir, String, String, String, String) {
    let dir = l7r_base::tempdir::TempDir::new(tag);
    let root = dir.join("r");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let at = |rel: &str, text: &str| {
        commit(&root, rel, text);
        git(&root, &["rev-parse", "HEAD"])
    };
    at("a.txt", "a\n");
    let e = at("f.txt", "x\n");
    let y = at("f.txt", "y\n");
    let gone = |at: &str| {
        git(&root, &["checkout", "-q", "--detach", at]);
        git(&root, &["rm", "-q", "f.txt"]);
        git(&root, &["commit", "-qm", "revert"]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let r1 = gone(&y);
    git(&root, &["checkout", "-q", "--detach", &y]);
    let z = at("f.txt", "z\n");
    let r2 = gone(&z);
    (dir, e, y, r1, r2)
}

#[test]
fn a_revert_whose_diff_stops_falls_back_to_the_ejected_commit_s_revert_and_else_names_both() {
    let (dir, e, y, r1, r2) = chain("check-apply-revert");
    let root = dir.join("r");
    // at e: r1 deletes a `y` the tree does not hold, so e itself is reverted
    git(&root, &["checkout", "-q", "--detach", &e]);
    assert_eq!(apply_revert(&root, &e, &r1), Ok(()));
    assert!(!root.join("f.txt").exists());
    git(&root, &["reset", "-q", "--hard"]);
    // at y: neither r2 (made at z) nor e's revert (of x) applies
    git(&root, &["checkout", "-q", "--detach", &y]);
    let said = apply_revert(&root, &e, &r2).unwrap_err();
    assert!(said.starts_with("neither the revert "), "{said}");
    assert!(said.contains(&e[..10]), "{said}");
}

// 470 T43: the event logs are read a line at a time and only the red Phase lines inside the span kept - every line of the clone's
// 246 MB of logs parsed and held at once took the tier's runner to 1.6 GiB resident until its next exec (2026-12-02).
#[test]
fn only_the_red_phase_lines_inside_the_span_are_kept_from_the_event_logs() {
    let dir = l7r_base::tempdir::TempDir::new("check-red-events");
    let logs = dir.join("l7r-events");
    std::fs::create_dir_all(&logs).unwrap();
    let phase = |code: i32, t0: &str, t1: &str| {
        format!(
            r#"{{"ev":"Phase","step":"test","code":{code},"t0":"{t0}","t1":"{t1}","clone":"/c"}}"#
        )
    };
    let a = [
        phase(2, "T10", "T20"),
        phase(0, "T10", "T20"),
        phase(2, "T01", "T20"),
        phase(2, "T10", "T99"),
        phase(2, "T10", ""),
        r#"{"ev":"Tool","code":2,"t0":"T10","t1":"T20"}"#.to_owned(),
        r#"{"ev":"Phase","code":2,"t0":"T1"#.to_owned(),
    ];
    std::fs::write(logs.join("a.jsonl"), a.join("\n")).unwrap();
    std::fs::write(logs.join("b.jsonl"), phase(1, "T15", "T15")).unwrap();
    std::fs::write(logs.join("c.txt"), phase(2, "T10", "T20")).unwrap();
    let got = events(&dir, ("T05", "T50"));
    let codes: Vec<_> = got
        .iter()
        .map(|e| (e["code"].clone(), e["t0"].clone()))
        .collect();
    assert_eq!(codes, [(2.into(), "T10".into()), (1.into(), "T15".into())]);
    assert!(events(&dir.join("none"), ("T05", "T50")).is_empty());
}
