// 470 T134: a runner rebuilding its tools reads so. On 2026-12-05 check-1249 moved develop at 20:23:55Z and the correctness tier's
// runner held the lane's tree "comparing its build with the lane's tree's tool" until its restart at 20:28:33Z, while the segment
// read a bare `promotion: 5 waiting` - nothing named - and the GM asked why nothing ran. Each runner's `rebuild` line opens the
// state and its `rebuilt` line, or its own `start` or `stop`, ends it.

use serde_json::json;

use super::{hand_in, lines, local, segment};
use l7r_gate_core::ci::fixtures::{git, put, repo};

const MOVED: &str = "2026-12-05T20:23:55Z";
const REBUILD: &str = "2026-12-05T20:23:56Z";

// The tier's line `event` with the runner's pid (`tier` `check` where `check`, else the lane runner's, which has none).
fn runner(event: &str, check: bool, extra: &serde_json::Value) -> serde_json::Value {
    let mut v = json!({"utc": REBUILD, "event": event, "pid": 9911});
    if check {
        v["tier"] = json!("check");
    }
    for (k, x) in extra.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    v
}

#[test]
fn a_promotion_whose_runner_rebuilds_its_tools_after_develop_moved_reads_rebuilding_tools_since_its_start(
) {
    let dir = repo("lane-segment-rebuild");
    let root = dir.path();
    let base = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &base]);
    // five hand-ins on staging (497 T89: promotion counts hand-ins)
    super::queued::staged(root);
    let five: Vec<String> = (0..5)
        .map(|k| hand_in(root, &format!("470 T{k}")))
        .collect();
    let s = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/staging", &s]);
    let since = local(REBUILD);
    // check-1249's own lines: green, develop moved, then the runner's rebuild before its next snapshot
    let moved = [
        json!({"utc": "2026-12-05T20:23:31Z", "event": "snapshot", "tier": "check", "id": "check-1249", "snapshot": base, "changes": ["p"]}),
        json!({"utc": MOVED, "event": "run", "tier": "check", "id": "check-1249", "code": 0}),
        json!({"utc": MOVED, "event": "moved", "tier": "check", "id": "check-1249"}),
    ];
    let with = |more: &[serde_json::Value]| -> Vec<serde_json::Value> {
        moved.iter().chain(more).cloned().collect()
    };
    lines(root, &with(&[runner("rebuild", true, &json!({}))]));
    assert_eq!(
        segment(root),
        format!("promotion: 5 queued (rebuilding tools since {since}) · validation queue empty\n")
    );
    // the lane runner's own rebuild (no tier) is validation's, not promotion's
    lines(root, &with(&[runner("rebuild", false, &json!({}))]));
    assert_eq!(
        segment(root),
        format!("promotion: 5 queued · validation queue empty (rebuilding tools since {since})\n")
    );
    // ended: its `rebuilt` line, or its restart (`stop` naming the move, then `start`)
    let rebuilt = runner(
        "rebuilt",
        true,
        &json!({"seconds": 270.0, "moved": true, "ok": true}),
    );
    for end in [
        vec![rebuilt],
        vec![runner(
            "stop",
            true,
            &json!({"why": "the lane's tree's tool moved"}),
        )],
        vec![runner("start", true, &json!({"why": "make lane-start"}))],
    ] {
        let mut more = vec![runner("rebuild", true, &json!({}))];
        more.extend(end);
        lines(root, &with(&more));
        assert_eq!(
            segment(root),
            "promotion: 5 queued · validation queue empty\n"
        );
    }
    // an arbiter's `stop` of a snapshot (no pid) ends no rebuild
    let arbiter =
        json!({"event": "stop", "tier": "check", "batch": "check-1249", "why": "arbiter"});
    lines(root, &with(&[runner("rebuild", true, &json!({})), arbiter]));
    assert!(segment(root).starts_with(&format!(
        "promotion: 5 queued (rebuilding tools since {since}) · "
    )));
    // a torn line after it (a write cut short) is skipped, not read as its end
    let mut text = std::fs::read_to_string(root.join(".git/l7r-lane/lane.jsonl")).unwrap();
    text.push_str("{\"event\":\"rebuilt\",\"tier\":\"che\n");
    put(root, ".git/l7r-lane/lane.jsonl", &text);
    assert!(segment(root).starts_with(&format!(
        "promotion: 5 queued (rebuilding tools since {since}) · "
    )));
    // a snapshot under way whose runner rebuilds: its state, then the rebuild
    git(root, &["update-ref", "refs/heads/develop", &base]);
    lines(
        root,
        &[
            json!({"utc": MOVED, "event": "snapshot", "tier": "check", "id": "check-1250", "snapshot": s, "changes": five}),
            runner("rebuild", true, &json!({})),
        ],
    );
    assert!(segment(root).starts_with(&format!(
        "5 promoting since {} (checking; rebuilding tools since {since}) · ",
        local(MOVED)
    )));
}

#[test]
fn a_validation_whose_runner_rebuilds_reads_it_beside_its_waiting_count_or_its_open_batch_s_state()
{
    let dir = repo("lane-segment-rebuild-lane");
    let root = dir.path();
    let a = super::hand_in(root, "463 T9");
    git(root, &["update-ref", "refs/heads/develop", &a]);
    git(root, &["update-ref", "refs/heads/staging", &a]);
    let since = local(REBUILD);
    lines(root, &[runner("rebuild", false, &json!({}))]);
    assert!(segment(root).ends_with(&format!(
        " · validation: 1 queued (rebuilding tools since {since})\n"
    )));
    // a batch open while its runner rebuilds (a resume's): its state, then the rebuild
    let formed = json!({"utc": MOVED, "event": "batch", "batch": "lane-9", "changes": [a]});
    lines(
        root,
        &[formed.clone(), runner("rebuild", false, &json!({}))],
    );
    assert!(segment(root).ends_with(&format!(
        " · 1 validating since {} (gate; rebuilding tools since {since})\n",
        local(MOVED)
    )));
    // the build ended: as before
    let rebuilt = runner(
        "rebuilt",
        false,
        &json!({"seconds": 4.0, "moved": false, "ok": true}),
    );
    lines(
        root,
        &[formed, runner("rebuild", false, &json!({})), rebuilt],
    );
    assert!(segment(root).ends_with(&format!(" · 1 validating since {} (gate)\n", local(MOVED))));
    // a held lane with a rebuild still open (a runner killed in it) says both
    put(
        root,
        ".git/l7r-lane/hold.json",
        r#"{"utc": "2026-12-05T00:00:00Z", "reason": "a hand landing", "who": "x"}"#,
    );
    lines(root, &[runner("rebuild", false, &json!({}))]);
    assert!(segment(root).ends_with(&format!(
        " · {}, 1 queued (rebuilding tools since {since})\n",
        super::held_off()
    )));
}

// 494 T60: a taking of main in conflict is no stuck promotion, so the rebuild beside it is said, a snapshot under way or none.
#[test]
fn a_conflict_beside_a_rebuild_leaves_promotion_its_own_words() {
    let dir = repo("lane-segment-rebuild-conflict");
    let root = dir.path();
    let conflict = json!({"event": "take-main", "main": "m", "conflict": ["a.rs"], "repair": "r4"});
    let snapshot = json!({"utc": MOVED, "event": "snapshot", "tier": "check", "id": "check-1250", "changes": ["p"]});
    let rebuild = runner("rebuild", true, &json!({}));
    let waiting = "main change waiting on r4 (queued) · ";
    lines(root, &[conflict.clone(), rebuild.clone()]);
    let said = segment(root);
    assert!(said.starts_with("promotion queue empty (rebuilding tools since "));
    assert!(said.contains(&format!(") · {waiting}")), "{said}");
    lines(root, &[conflict, snapshot, rebuild]);
    let said = segment(root);
    let at = local(MOVED);
    assert!(said.starts_with(&format!(
        "filings promoting since {at} (checking; rebuilding tools since "
    )));
    assert!(said.contains(&format!(") · {waiting}")), "{said}");
    assert!(!said.contains("stuck"), "{said}");
}
