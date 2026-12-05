//! 468 T214: lane-211's own lines (2026-12-05) read in turn. Its gate ran twice - beside its review (17:54:53-17:56:47Z) and again
//! after its fix-up (beside n 2, the stamp taken in 0.1 minutes) - and each landing attempt TOOK the gate beside it: attempt 1 read
//! beside n 1's output (`review::gated`, its 2.2 minutes that gate's 1.9 and its own first pass), attempt 2 ran the push checks alone
//! on beside n 2's stamp. It read `gate run #2` while its first landing ran and `gate run #4` while its second did.

use serde_json::json;

use super::{lines, local, reply, segment, REPLY};
use l7r_gate_core::ci::fixtures::{put, repo};

/// lane-211's lines in the order written, each with the reading after it - `None` where none is asked.
fn lane_211() -> Vec<(serde_json::Value, Option<&'static str>)> {
    let b = "lane-211";
    let (head, fix) = (
        "68925bcf7801cfe7f4e282558f0e70b80e54da28",
        "baa9ca41996ea2ff31cf4e4dc322eaee5aa2ca82",
    );
    let dispatch =
        |utc: &str| json!({"utc": utc, "event": "move", "move": "dispatch", "batch": b, "pid": 1});
    vec![
        (
            json!({"utc": "2026-12-05T17:54:51Z", "event": "batch", "batch": b, "mode": "snapshot", "changes": [head]}),
            Some("gate"),
        ),
        (
            json!({"utc": "2026-12-05T17:54:53Z", "event": "owed", "batch": b, "line": "waits", "review": "/r/lane-211.md"}),
            None,
        ),
        (dispatch("2026-12-05T17:54:53Z"), Some("gate + review")),
        // the review's reply recorded red while the gate beside it ran
        (
            reply(
                json!({"utc": "2026-12-05T17:56:27Z", "event": "reviewed", "batch": b, "findings": ["f258"], "verdict": "FINDINGS"}),
            ),
            Some("gate"),
        ),
        // the gate beside it green: the landing reads it, gating nothing, and owes the fix-up its review's red asks
        (
            json!({"utc": "2026-12-05T17:56:47Z", "event": "beside", "batch": b, "n": 1, "head": head, "done": 0, "minutes": 1.9}),
            Some("fix-up"),
        ),
        (
            json!({"utc": "2026-12-05T17:56:56Z", "event": "taken", "batch": b, "why": "review"}),
            Some("fix-up"),
        ),
        (
            json!({"utc": "2026-12-05T17:57:18Z", "event": "run", "batch": b, "n": 1, "set": ["68925bcf78"], "code": 0, "minutes": 2.2, "red": ["review f258 prose"], "gate": "done", "first_pass": 2}),
            None,
        ),
        (
            json!({"utc": "2026-12-05T17:57:18Z", "event": "fixup", "batch": b, "n": 1, "repair": "r252"}),
            Some("fix-up"),
        ),
        (
            json!({"utc": "2026-12-05T17:57:58Z", "event": "taken", "batch": b, "why": "fixup"}),
            None,
        ),
        // the re-run after the fix-up: the gate's second run
        (
            json!({"utc": "2026-12-05T17:57:58Z", "event": "fixed", "batch": b, "commit": fix, "code": 0}),
            Some("rechecking run #2"),
        ),
        (
            json!({"utc": "2026-12-05T17:57:59Z", "event": "owed", "batch": b, "line": "waits", "review": "/r/lane-211-fixup.md", "fixup": fix}),
            Some("rechecking run #2 + fix-up check"),
        ),
        (
            json!({"utc": "2026-12-05T17:58:05Z", "event": "beside", "batch": b, "n": 2, "head": fix, "done": 0, "minutes": 0.1}),
            Some("fix-up check"),
        ),
        // the check's reply recorded clear: the landing that takes the second gate comes next, no third run
        (
            reply(
                json!({"utc": "2026-12-05T17:58:30Z", "event": "fixed", "batch": b, "ids": ["f258"], "open": [], "findings": [], "commit": fix, "checked": true}),
            ),
            Some("pushing run #2"),
        ),
        (
            json!({"utc": "2026-12-05T17:58:32Z", "event": "taken", "batch": b, "why": "review"}),
            Some("pushing run #2"),
        ),
        (
            json!({"utc": "2026-12-05T17:59:10Z", "event": "run", "batch": b, "n": 2, "set": ["68925bcf78"], "code": 0, "minutes": 0.6, "red": []}),
            Some("pushing run #2"),
        ),
        (
            json!({"utc": "2026-12-05T17:59:10Z", "event": "push", "batch": b, "set": ["68925bcf78"], "code": 0}),
            Some("pushing run #2"),
        ),
        (
            json!({"utc": "2026-12-05T17:59:11Z", "event": "landed", "batch": b, "runs": 2}),
            Some(""),
        ),
    ]
}

#[test]
fn lane_211_reads_each_landing_that_took_the_gate_beside_it_as_no_gate_run() {
    let dir = repo("lane-segment-lane-211");
    let root = dir.path();
    let since = local("2026-12-05T17:54:51Z");
    let (mut lane, mut found) = (Vec::new(), String::new());
    let (mut got, mut want) = (Vec::new(), Vec::new());
    for (line, reads) in lane_211() {
        if line[REPLY] == true {
            let mut l = line.clone();
            l.as_object_mut().unwrap().remove(REPLY);
            found.push_str(&l.to_string());
            found.push('\n');
            put(root, ".git/l7r-lane/findings.jsonl", &found);
        } else {
            lane.push(line.clone());
        }
        lines(root, &lane);
        let Some(state) = reads else { continue };
        want.push(if state.is_empty() {
            format!(
                "{}: promotion queue empty · validation queue empty\n",
                line["utc"]
            )
        } else {
            format!(
                "{}: promotion queue empty · 1 validating since {since} ({state})\n",
                line["utc"]
            )
        });
        got.push(format!("{}: {}", line["utc"], segment(root)));
    }
    assert_eq!(got, want);
}

#[test]
fn a_reply_is_red_by_the_batchs_last_reply_line_alone() {
    use crate::segment::reply_red;
    let finding = json!({"event": "finding", "id": "f1"});
    let reviewed = |v: &str| json!({"event": "reviewed", "verdict": v});
    let fixed = |open: serde_json::Value, filed: serde_json::Value| json!({"event": "fixed", "open": open, "findings": filed});
    assert!(!reply_red(&[]));
    assert!(!reply_red(&[finding.clone()]));
    assert!(reply_red(&[reviewed("FINDINGS"), finding.clone()]));
    assert!(!reply_red(&[reviewed("CLEAR")]));
    assert!(!reply_red(&[
        reviewed("FINDINGS"),
        fixed(json!([]), json!([]))
    ]));
    assert!(reply_red(&[fixed(json!(["f1"]), json!([]))]));
    // a finding filed on the fix-up's own commit stays red (464 T28)
    assert!(reply_red(&[fixed(json!([]), json!(["f2"]))]));
    assert!(reply_red(&[reviewed("CLEAR"), json!({"event": "voided"})]));
}
