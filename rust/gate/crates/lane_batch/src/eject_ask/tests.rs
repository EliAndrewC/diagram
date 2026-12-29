// `make lane-eject` on a snapshot batch stopped open on a first-pass row that names no change of it, and the round arbiter's ruling
// recorded uncommitted in the coordinator's tree, which names the batch and the task to eject. Asked, it writes one `eject-asked`
// line naming the change whole, its ruling and units, and nothing else. Each refusal writes nothing. The world is the lane's and
// the pool's logs and the rulings' tree alone, with no repository: the trees whose rulings are read are given to [`eject_on`].

use std::path::PathBuf;

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::Reply;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{eject, eject_on, EVENT};
use crate::log;

const REASON: &str = "the round arbiter ruled ask:lane-292-record-gate: eject 454 T17";

// A real ruling of the round arbiter, whole (from `F477/arbiter.jsonl`), because its words are what a
// simpler reading got wrong: its `asked` names all three changes of the batch, and its `what` says to eject one alone, not to eject
// another, and to re-run with the two left.
const RULED: &str = r#"{"trigger": "ask:lane-292-record-gate", "kind": "ask", "unit": "", "asked": "Batch lane-292 (477 T141 d8ac70084e, 454 T15 7dbec48831, 454 T17 d52ccaa535) was refused at attempt 1 and the runner stopped, the batch open, nothing ejected (/karo/.git/karo-lane/attempts/lane-292-1.log). (1) RECORD GATE: record-owed owes 4 translation-check units (0018#wuhurec-wanchun-5 and others). They are older debt that 454 T15's fix to translation-owed now surfaces: pairs whose note changed after their check answered. None is a page this batch edits, so the runner reads the row as naming no change of the batch. (2) make quick's check-process-idents: 454 T17 added two settings with no PROCESS: tag, rust/gate/crates/archive/src/client.rs:25 WHOLE and store.rs:19 POST_BUFFER. My decision: eject 454 T17 to a fix-up repair to tag the two settings. For (1), run the 4 owed translation-checks through a page session, which answers them at develop's content, then let the batch re-run, so T15 is not ejected for surfacing real debt. The alternative is to end the batch (lane-end) and re-batch after the answers land. Which route does the process take, and should the lane runner itself handle a T15-style refusal?", "ruling": "continue", "why": "Both refusals are real and cheap to settle, and neither is a loop: 454 T17's two untagged settings are its own defect, and the 4 translation-check units are true debt (notes changed after their checks answered) that 454 T15's fixed check now sees, which is the fix working, not a regression of T15. Waiving them with RECORD_CHECKS_OK would discard real debt, and ending the batch to re-batch costs a full cycle for the same answers. The runner stopping open on a refusal naming no change of the batch happened once at an unmeasured cost, so no tooling fix clears the bar; if it recurs, time it and ask again.", "what": "Take the proposed route. (1) Eject 454 T17 to a fix-up repair that tags rust/gate/crates/archive/src/client.rs:25 WHOLE and store.rs:19 POST_BUFFER with a PROCESS: line (an ident if one stands, else PROCESS: GUESS or PROCESS: NONE), then re-hand it in. (2) Run the 4 owed translation-check units (0018#wuhurec-wanchun-5 and the other three) through a page session, which answers them at develop's content, and land those answers. (3) Re-run batch lane-292 with 477 T141 and 454 T15 only. Do not eject T15, and do not use RECORD_CHECKS_OK. The REVIEWER_CALIBRATION owed line is a separate notice and does not hold this batch.", "utc": "2026-12-07T22:50:39Z"}"#;

struct Shape {
    dir: TempDir,
    common: PathBuf,
    coordinator: PathBuf,
    a: String,
    b: String,
    c: String,
}

// The ruling's batch: 454 T15 (`a`), 454 T17 (`b`) and 477 T141 (`c`) in snapshot batch lane-292, stopped open, the ruling
// recorded; `mode` is its batch line's mode.
fn lane292(tag: &str, mode: &str) -> Shape {
    let dir = TempDir::new(tag);
    let common = dir.path().join(".git");
    let (a, b, c) = ("a".repeat(40), "b".repeat(40), "c".repeat(40));
    let coordinator = dir.path().join("coordinator");
    std::fs::create_dir_all(&common).unwrap();
    let done = |sha: &str, task: &str| json!({"event": "done", "handed_in": true, "detail": task, "commit": sha, "base": "staged", "utc": "2026-12-07T22:00:00Z"});
    std::fs::write(
        common.join(karo_text::names::POOL_LOG),
        format!(
            "{}\n{}\n{}\n",
            done(&a, "454 T15"),
            done(&b, "454 T17"),
            done(&c, "477 T141")
        ),
    )
    .unwrap();
    let lines = [
        json!({"utc": "2026-12-07T22:46:02Z", "event": "batch", "batch": "lane-292", "mode": mode, "snapshot": c, "changes": [a, b, c]}),
        json!({"utc": "2026-12-07T22:49:27Z", "event": "run", "batch": "lane-292", "n": 1, "code": 2, "minutes": 1.1}),
        json!({"utc": "2026-12-07T22:49:27Z", "event": "owed", "batch": "lane-292", "stopped": true, "line": "lane: batch lane-292: make land's first pass refused at attempt 1, a row naming no change of the batch"}),
    ];
    let text: String = lines
        .iter()
        .fold(String::new(), |t, l| t + &l.to_string() + "\n");
    put(dir.path(), ".git/karo-lane/lane.jsonl", &text);
    let ruled: Value = serde_json::from_str(RULED).unwrap();
    let other = json!({"trigger": "ask:lane-13-t25", "kind": "ask", "asked": "Batch lane-13 stopped", "ruling": "continue", "what": "End it and eject nothing."});
    put(
        &coordinator,
        "specs/open/features/477-x/arbiter.jsonl",
        &format!("{other}\n{ruled}\n"),
    );
    Shape {
        dir,
        common,
        coordinator,
        a,
        b,
        c,
    }
}

impl Shape {
    fn lane(&self) -> Vec<Value> {
        log::read(&self.common).to_vec()
    }

    fn eject(&self, batch: &str, change: &str, reason: &str) -> Reply {
        let opt = |s: &str| (!s.is_empty()).then(|| s.to_owned());
        let (batch, change, reason) = (opt(batch), opt(change), opt(reason));
        let roots = || vec![self.dir.path().to_path_buf(), self.coordinator.clone()];
        eject_on(
            &self.common,
            &roots,
            (batch.as_deref(), change.as_deref(), reason.as_deref()),
        )
    }

    // `eject` refused with `code`, its stderr holding `said`, and nothing written.
    fn refused(&self, (batch, change, reason): (&str, &str, &str), code: i32, said: &str) {
        let before = self.lane();
        let r = self.eject(batch, change, reason);
        assert_eq!(r.code, code, "{r:?}");
        assert!(r.stderr.contains(said), "{r:?}");
        assert_eq!(self.lane(), before);
    }
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.hand_eject_on_ruling_alone.
#[test]
fn a_change_of_an_open_snapshot_batch_is_asked_ejected_on_the_ruling_naming_the_batch_and_its_task()
{
    let s = lane292("lane-eject-asked", "snapshot");
    let before = s.lane().len();
    let r = s.eject("lane-292", &s.b[..10], REASON);
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.contains("454 T17"), "{r:?}");
    assert!(r.stdout.contains("make lane-start"), "{r:?}");
    // it says what the runner does with the change: held out of the candidate, never a revert
    let does = "holds it out of the candidate, with what is built on it, before its next run, reverting nothing";
    assert!(r.stdout.contains(does), "{r:?}");
    let lane = s.lane();
    assert_eq!(lane.len(), before + 1);
    let asked = &lane[before];
    assert_eq!(asked["event"], EVENT);
    assert_eq!(asked["batch"], "lane-292");
    assert_eq!(asked["change"], json!(s.b));
    assert_eq!(asked["ruling"], "ask:lane-292-record-gate");
    assert_eq!(asked["reason"], REASON);
    assert_eq!(
        asked["units"],
        json!([format!(
            "continue: {}",
            serde_json::from_str::<Value>(RULED).unwrap()["what"]
                .as_str()
                .unwrap()
        )])
    );
    // asked once: a second ask of the same change is refused
    s.refused(("lane-292", &s.b, REASON), 1, "already asked");
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.hand_eject_on_ruling_alone.
#[test]
fn an_ask_with_no_batch_change_or_reason_or_naming_no_ruling_is_refused_with_its_usage() {
    let s = lane292("lane-eject-usage", "snapshot");
    // `make lane-eject`'s own door, refused before it reads a tree's rulings
    let r = eject(&s.common, s.dir.path(), None, Some(&s.b), Some(REASON));
    let got = (r.code, r.stderr.contains("make lane-eject BATCH="));
    assert_eq!(got, (2, true), "{r:?}");
    s.refused(("", &s.b, REASON), 2, "make lane-eject BATCH=");
    s.refused(("lane-292", "", REASON), 2, "make lane-eject BATCH=");
    s.refused(("lane-292", &s.b, "two"), 2, "make lane-eject BATCH=");
    s.refused(("lane-292", &s.b, "eject it now"), 2, "ask:<trigger>");
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.hand_eject_on_ruling_alone.
#[test]
fn a_ruling_unrecorded_or_naming_another_batch_or_not_the_change_s_task_is_refused() {
    let s = lane292("lane-eject-ruling", "snapshot");
    s.refused(("lane-292", &s.b, "ruled ask:lane-9-none"), 1, "no ruling");
    s.refused(
        ("lane-292", &s.b, "ruled ask:lane-13-t25"),
        1,
        "does not name",
    );
    // the ruling names all three in `asked`, and 454 T15 and 477 T141 in `what` too, but asks 454 T17 alone ejected
    s.refused(("lane-292", &s.a, REASON), 1, "(454 T15)");
    s.refused(("lane-292", &s.c, REASON), 1, "(477 T141)");
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.hand_eject_on_ruling_alone.
#[test]
fn a_ruling_ejecting_the_task_of_another_feature_is_refused() {
    // the ruling ejects 454 T17, not 999 T17, though the bare task id matches
    let s = lane292("lane-eject-feature", "snapshot");
    let pool = s.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&pool).unwrap();
    std::fs::write(&pool, text.replace("454 T17", "999 T17")).unwrap();
    s.refused(("lane-292", &s.b, REASON), 1, "(999 T17)");
}

#[test]
fn a_batch_unknown_not_open_or_not_a_snapshot_s_and_a_change_outside_it_are_refused() {
    let s = lane292("lane-eject-batch", "snapshot");
    s.refused(
        ("lane-13", &s.b, "ruled ask:lane-13-t25"),
        1,
        "no batch lane-13",
    );
    s.refused(
        ("lane-292", "0123456789", REASON),
        1,
        "not a change of batch lane-292",
    );
    let o = lane292("lane-eject-origin", "origin");
    o.refused(("lane-292", &o.b, REASON), 1, "snapshot");
    let utc = "2026-12-07T23:14:27Z";
    log::append(
        &s.common,
        utc,
        "landed",
        &json!({"batch": "lane-292", "landed": [], "ejected": []}),
    )
    .unwrap();
    s.refused(("lane-292", &s.b, REASON), 1, "not open");
}

#[test]
fn a_change_the_batch_already_ejected_is_refused() {
    let s = lane292("lane-eject-ejected", "snapshot");
    let utc = "2026-12-07T22:50:00Z";
    log::append(
        &s.common,
        utc,
        "eject",
        &json!({"batch": "lane-292", "change": s.b, "repair": "r9", "why": "red"}),
    )
    .unwrap();
    s.refused(("lane-292", &s.b, REASON), 1, "already ejected");
}

#[test]
fn a_lane_log_that_cannot_be_written_refuses_the_ask_naming_it() {
    use std::os::unix::fs::PermissionsExt;
    let s = lane292("lane-eject-unwritable", "snapshot");
    let file = s.common.join("karo-lane/lane.jsonl");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
    s.refused(("lane-292", &s.b, REASON), 1, "lane.jsonl");
}

#[test]
fn a_live_runner_refuses_the_ask() {
    let s = lane292("lane-eject-live", "snapshot");
    let lock = karo_os::tool::flock_within(&crate::locks::lock_path(&s.common), 0.0)
        .unwrap()
        .unwrap();
    s.refused(
        ("lane-292", &s.b, REASON),
        1,
        "make lane-stop NOW=1 TIER=lane",
    );
    let _ = karo_os::tool::flock(&lock, "-u");
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.hand_eject_on_ruling_alone.
#[test]
fn a_task_is_ejected_only_by_an_eject_word_before_its_feature_and_task_in_one_clause() {
    let what = serde_json::from_str::<Value>(RULED).unwrap()["what"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(super::ejects(&what, "454", "T17"));
    assert!(!super::ejects(&what, "454", "T15"));
    assert!(!super::ejects(&what, "477", "T141"));
    assert!(!super::ejects(&what, "999", "T17"));
    assert!(super::ejects("EJECT 454 T17; keep the rest", "454", "t17"));
    assert!(!super::ejects("454 T17 is to be ejected", "454", "T17"));
    assert!(!super::ejects("Never eject 454 T17", "454", "T17"));
    assert!(!super::ejects(
        "Eject 454 T17 and keep 454 T15",
        "454",
        "T15"
    ));
    assert!(!super::ejects("Eject 454 T170", "454", "T17"));
    assert!(super::ejects("Eject F454.T17", "454", "T17"));
    assert!(!super::ejects("Eject F454.T170", "454", "T17"));
    assert!(super::ejects("Eject S2", "standalone", "S2"));
    assert!(!super::ejects("Keep S2", "standalone", "S2"));
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.hand_eject_on_ruling_alone.
#[test]
fn a_ruling_that_keeps_the_change_in_other_words_does_not_eject_it() {
    // a negating word anywhere in the clause before the task, not only the word just before the eject word
    let ejected: Vec<&str> = [
        "Re-run without ejecting 454 T15",
        "Rather than ejecting 454 T15, run the rest",
        "There is no need to eject 454 T15",
        "Eject neither 454 T15 nor 477 T141",
        "Instead of ejecting 454 T15, end the batch",
        "Eject nothing: 454 T15 stays",
        // a word that leaves the task out of the ejection, or keeps it
        "Eject everything except 454 T15",
        "Eject 477 T141 except 454 T15",
        "Eject 477 T141 to keep 454 T15",
        "Eject everything excluding 454 T15",
        "Eject everything other than 454 T15",
        "Eject everything apart from 454 T15",
        "Eject everything save 454 T15",
        "Eject 477 T141 keeping 454 T15",
        "Eject 477 T141 to leave 454 T15 in",
        "Eject 477 T141 leaving 454 T15",
    ]
    .into_iter()
    .filter(|what| super::ejects(what, "454", "T15"))
    .collect();
    assert_eq!(ejected, Vec::<&str>::new());
    assert!(!super::ejects(
        "Eject neither 454 T15 nor 477 T141",
        "477",
        "T141"
    ));
    assert!(super::ejects(
        "(2) Eject 454 T15 to a fix-up repair",
        "454",
        "T15"
    ));
    assert!(super::ejects(
        "Eject 477 T141 except 454 T15",
        "477",
        "T141"
    ));
    assert!(super::ejects(
        "Run the rest, then eject 454 T15",
        "454",
        "T15"
    ));
}

// An ask of the same change in another batch is not this batch's, so it can still be asked here.
#[test]
fn another_batch_s_ask_of_the_change_does_not_refuse_this_batch_s() {
    let s = lane292("lane-eject-other", "snapshot");
    let other = json!({"event": EVENT, "batch": "lane-291", "change": s.b});
    let mut text = std::fs::read_to_string(s.common.join("karo-lane/lane.jsonl")).unwrap();
    text += &other.to_string();
    text.push('\n');
    put(s.dir.path(), ".git/karo-lane/lane.jsonl", &text);
    let r = s.eject("lane-292", &s.b, REASON);
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(s.lane().last().unwrap()["batch"], "lane-292");
}
