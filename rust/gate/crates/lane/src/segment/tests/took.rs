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
        (
            reply(
                json!({"utc": "2026-12-05T17:56:27Z", "event": "finding", "id": "f258", "batch": b, "commit": head, "class": "prose"}),
            ),
            None,
        ),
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
fn a_reply_is_red_as_the_runner_reads_its_review() {
    use crate::segment::reply_red;
    let b = "lane-9";
    let finding = |id: &str, class: &str, commit: &str| json!({"event": "finding", "batch": b, "id": id, "class": class, "commit": commit});
    let reviewed = |v: &str| json!({"event": "reviewed", "batch": b, "verdict": v});
    let fixed = |ids: serde_json::Value, commit: &str| json!({"event": "fixed", "batch": b, "ids": ids, "commit": commit});
    let red =
        |fates: &[serde_json::Value], replies: &[serde_json::Value]| reply_red(b, fates, replies);
    // no reply yet, a clear one: nothing open
    assert!(!red(&[], &[]));
    assert!(!red(&[], &[finding("f1", "redo", "c1")]));
    assert!(!red(&[], &[reviewed("CLEAR")]));
    // a finding no line answers is red; another batch's reply is none of this one's
    assert!(red(
        &[],
        &[finding("f1", "redo", "c1"), reviewed("FINDINGS")]
    ));
    assert!(!red(
        &[],
        &[
            json!({"event": "finding", "batch": "lane-8", "id": "f1", "class": "redo", "commit": "c1"}),
            reviewed("FINDINGS")
        ]
    ));
    // answered by its fix-up check; red again once that fix-up is voided; a finding filed on the fix-up's commit red (464 T28)
    let answered = [
        finding("f1", "redo", "c1"),
        reviewed("FINDINGS"),
        fixed(json!(["f1"]), "fx"),
    ];
    assert!(!red(&[], &answered));
    let mut voided = answered.to_vec();
    voided.push(json!({"event": "voided", "batch": b, "commit": "fx"}));
    assert!(red(&[], &voided));
    let mut on_fixup = answered.to_vec();
    on_fixup.push(finding("f2", "redo", "fx"));
    assert!(red(&[], &on_fixup));
    // 468 T217: an edge finding carried - marked while its record runs, then deferred to its task - holds nothing
    let edge = json!({"event": "finding", "batch": b, "id": "f1", "class": "edge", "commit": "c1", "carrying": true});
    assert!(!red(&[], &[edge.clone(), reviewed("FINDINGS")]));
    let deferred = json!({"event": "deferred", "batch": b, "id": "f1", "task": "468 T1"});
    let mut plain = edge;
    plain.as_object_mut().unwrap().remove("carrying");
    assert!(!red(&[], &[plain, reviewed("FINDINGS"), deferred]));
    // a finding on a change the lane's log ejected is answered by the ejection, as `review::reply_units` reads it (468 T234): the
    // batch's own ejection, another batch's of the same hash, a `landed` line's - and red again once a later `landed` line lands it
    let c = "c1c1c1c1c1";
    let on_c1 = [finding("f1", "redo", c), reviewed("FINDINGS")];
    let eject = |batch: &str| json!({"event": "eject", "batch": batch, "change": c});
    let landed = |key: &str| json!({"event": "landed", "batch": "lane-7", key: [c]});
    assert!(!red(&[eject(b)], &on_c1));
    assert!(!red(&[eject("lane-8")], &on_c1));
    assert!(!red(&[landed("ejected")], &on_c1));
    assert!(red(&[eject("lane-8"), landed("landed")], &on_c1));
    assert!(red(
        &[json!({"event": "eject", "batch": b, "change": "d2d2d2d2d2"})],
        &on_c1
    ));
}

/// 468 T234 (review f276): a change batch lane-8 ejected, carried again under the same hash into lane-9, whose review files a finding
/// on it, the gate beside that review green. The runner answers the finding by the ejection anywhere in the lane's log
/// (`review::unejected`, `lane_log::ejected`) and takes that gate and pushes; the segment read only lane-9's own lines and said
/// `fix-up`.
#[test]
fn a_finding_on_a_change_another_batch_ejected_owes_no_fix_up_beside_an_unread_gate() {
    let c = "5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a";
    let dir = repo("lane-segment-ejected-elsewhere");
    let root = dir.path();
    lines(
        root,
        &[
            json!({"utc": "2026-12-05T18:00:00Z", "event": "batch", "batch": "lane-8", "mode": "snapshot", "changes": [c]}),
            json!({"utc": "2026-12-05T18:05:00Z", "event": "eject", "batch": "lane-8", "change": c}),
            json!({"utc": "2026-12-05T18:06:00Z", "event": "landed", "batch": "lane-8", "runs": 1, "landed": [], "ejected": [c]}),
            json!({"utc": "2026-12-05T18:28:59Z", "event": "batch", "batch": "lane-9", "mode": "snapshot", "changes": [c]}),
            json!({"utc": "2026-12-05T18:29:09Z", "event": "owed", "batch": "lane-9", "line": "waits", "review": "/r/lane-9.md"}),
            json!({"utc": "2026-12-05T18:39:06Z", "event": "beside", "batch": "lane-9", "n": 1, "head": c, "done": 0, "minutes": 9.9}),
        ],
    );
    let found = [
        json!({"utc": "2026-12-05T18:31:21Z", "event": "finding", "id": "f1", "batch": "lane-9", "commit": c, "class": "redo"}),
        json!({"utc": "2026-12-05T18:31:21Z", "event": "reviewed", "batch": "lane-9", "changes": [c], "findings": ["f1"], "verdict": "FINDINGS"}),
    ];
    let text: String = found.iter().map(|l| l.to_string() + "\n").collect();
    put(root, ".git/l7r-lane/findings.jsonl", &text);
    let since = local("2026-12-05T18:28:59Z");
    assert_eq!(
        segment(root),
        format!("promotion queue empty · 1 validating since {since} (pushing)\n")
    );
}

/// 468 T217 (review f264): lane-213's opening lines (2026-12-05) and its review's reply as recorded - one `edge` finding, carried
/// and deferred to a filed task (468 T165) - with a gate beside it that ended `done` (lane-213's own ended red in a lint, its fix-up
/// owed for that). The runner reads red by `tier_review::state`, where the deferred finding holds nothing, so it takes that gate and
/// pushes on a green one (splits on a red one); the segment read `fix-up` from the `FINDINGS` verdict alone.
fn lane_213(done: i64) -> Vec<serde_json::Value> {
    let b = "lane-213";
    let (c1, c2) = (
        "c65894ca7a093e4db0f4bb2e859fcaea07b09bff",
        "920331aba5acbf754b7bfe4ef3ee5fcb342f3421",
    );
    vec![
        json!({"utc": "2026-12-05T18:28:59Z", "event": "batch", "batch": b, "mode": "snapshot", "changes": [c1, c2]}),
        json!({"utc": "2026-12-05T18:29:09Z", "event": "owed", "batch": b, "line": "waits", "review": "/r/lane-213.md"}),
        json!({"utc": "2026-12-05T18:29:09Z", "event": "move", "move": "dispatch", "batch": b, "pid": 1}),
        reply(
            json!({"utc": "2026-12-05T18:31:21Z", "event": "finding", "id": "f259", "batch": b, "commit": c2, "class": "edge", "carrying": true}),
        ),
        reply(
            json!({"utc": "2026-12-05T18:31:21Z", "event": "reviewed", "batch": b, "changes": [c1, c2], "findings": ["f259"], "verdict": "FINDINGS"}),
        ),
        reply(
            json!({"utc": "2026-12-05T18:31:21Z", "event": "deferred", "batch": b, "id": "f259", "task": "468 T204"}),
        ),
        json!({"utc": "2026-12-05T18:39:06Z", "event": "beside", "batch": b, "n": 1, "head": "2023307fa5df361d9e2e98124516006348588c72", "done": done, "minutes": 9.9}),
    ]
}

#[test]
fn an_edge_only_reply_carried_to_a_task_owes_no_fix_up_beside_an_unread_gate() {
    for (done, end) in [(0, "pushing"), (2, "splitting")] {
        let dir = repo("lane-segment-lane-213");
        let root = dir.path();
        let (mut lane, mut found) = (Vec::new(), String::new());
        for line in lane_213(done) {
            if line[REPLY] == true {
                let mut l = line.clone();
                l.as_object_mut().unwrap().remove(REPLY);
                found.push_str(&l.to_string());
                found.push('\n');
            } else {
                lane.push(line);
            }
        }
        put(root, ".git/l7r-lane/findings.jsonl", &found);
        lines(root, &lane);
        let since = local("2026-12-05T18:28:59Z");
        assert_eq!(
            segment(root),
            format!("promotion queue empty · 2 validating since {since} ({end})\n")
        );
    }
}

/// 470 T138 (finding f266): a `run` line written since 468 T215 took the gate beside it only where it says `took`; one written before
/// it is read as before - taken where it follows the unread `beside` of its attempt.
#[test]
fn a_run_line_since_t215_took_the_beside_only_where_it_says_so() {
    use crate::segment::gate_runs;
    let beside =
        |utc: &str| json!({"utc": utc, "event": "beside", "batch": "lane-9", "n": 1, "done": 0});
    let run = |utc: &str| json!({"utc": utc, "event": "run", "batch": "lane-9", "n": 1, "code": 0});
    let (old, new) = ("2026-12-05T17:57:18Z", "2026-12-06T01:00:00Z");
    // since T215: no `took`, a gate of its own; `took`, none
    assert_eq!(gate_runs(&[beside(new), run(new)]).0, 2);
    let mut took = run(new);
    took["took"] = json!(1);
    assert_eq!(gate_runs(&[beside(new), took]).0, 1);
    // before it, and a line with no time: inferred from the unread beside
    assert_eq!(gate_runs(&[beside(old), run(old)]).0, 1);
    let mut bare = run(old);
    bare.as_object_mut().unwrap().remove("utc");
    assert_eq!(gate_runs(&[beside(old), bare]).0, 1);
}
