//! `make lane-eject` (477 T146) on lane-292's shape: a snapshot batch of two staged hand-ins, stopped open on a first-pass row naming
//! no change of it, and the round arbiter's ruling recorded uncommitted in the coordinator's tree, naming the batch and the task to
//! eject. Asked: one `eject-asked` line naming the change whole, its ruling and units, nothing else written. Each refusal writes
//! nothing.

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};
use l7r_gate_core::Reply;
use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

use super::{eject, EVENT};
use crate::log;

const REASON: &str = "the round arbiter ruled ask:lane-292-record-gate: eject 454 T17";

struct Shape {
    dir: TempDir,
    common: std::path::PathBuf,
    a: String,
    b: String,
}

/// lane-292's shape: 454 T15 (`a`) and 454 T17 (`b`) in snapshot batch lane-292, stopped open; `mode` its batch line's mode.
fn lane292(tag: &str, mode: &str) -> Shape {
    let dir = repo(tag);
    let common = dir.path().join(".git");
    commit(dir.path(), "rust/a.rs", "a\n");
    let a = git(dir.path(), &["rev-parse", "HEAD"]);
    commit(dir.path(), "rust/b.rs", "b\n");
    let b = git(dir.path(), &["rev-parse", "HEAD"]);
    let coordinator = crate::layout_world::coordinator_tree(dir.path());
    let done = |sha: &str, task: &str| json!({"event": "done", "handed_in": true, "detail": format!("454 {task}"), "commit": sha, "base": "staged", "utc": "2026-12-07T22:00:00Z"});
    std::fs::write(
        common.join(l7r_shared::builder_queue::LOG),
        format!("{}\n{}\n", done(&a, "T15"), done(&b, "T17")),
    )
    .unwrap();
    let lines = [
        json!({"utc": "2026-12-07T22:46:02Z", "event": "batch", "batch": "lane-292", "mode": mode, "snapshot": b, "changes": [a, b]}),
        json!({"utc": "2026-12-07T22:49:27Z", "event": "run", "batch": "lane-292", "n": 1, "code": 2, "minutes": 1.1}),
        json!({"utc": "2026-12-07T22:49:27Z", "event": "owed", "batch": "lane-292", "stopped": true, "line": "lane: batch lane-292: make land's first pass refused at attempt 1, a row naming no change of the batch"}),
    ];
    let text: String = lines
        .iter()
        .fold(String::new(), |t, l| t + &l.to_string() + "\n");
    put(dir.path(), ".git/l7r-lane/lane.jsonl", &text);
    let ruled = json!({"trigger": "ask:lane-292-record-gate", "kind": "ask", "asked": "Batch lane-292 was refused at attempt 1, before lane-293 formed", "ruling": "continue", "what": "Eject 454 T17 to a fix-up repair that tags the two settings."});
    let other = json!({"trigger": "ask:lane-13-t25", "kind": "ask", "asked": "Batch lane-13 stopped", "ruling": "continue", "what": "End it and eject nothing."});
    put(
        &coordinator,
        "specs/477-x/arbiter.jsonl",
        &format!("{other}\n{ruled}\n"),
    );
    Shape { dir, common, a, b }
}

impl Shape {
    fn lane(&self) -> Vec<Value> {
        log::read(&self.common)
    }

    fn eject(&self, batch: &str, change: &str, reason: &str) -> Reply {
        let opt = |s: &str| (!s.is_empty()).then(|| s.to_owned());
        let (batch, change, reason) = (opt(batch), opt(change), opt(reason));
        eject(
            &self.common,
            self.dir.path(),
            batch.as_deref(),
            change.as_deref(),
            reason.as_deref(),
        )
    }

    /// `eject` refused with `code`, its stderr holding `said`, and nothing written.
    fn refused(&self, (batch, change, reason): (&str, &str, &str), code: i32, said: &str) {
        let before = self.lane();
        let r = self.eject(batch, change, reason);
        assert_eq!(r.code, code, "{r:?}");
        assert!(r.stderr.contains(said), "{r:?}");
        assert_eq!(self.lane(), before);
    }
}

#[test]
fn a_change_of_an_open_snapshot_batch_is_asked_ejected_on_the_ruling_naming_the_batch_and_its_task()
{
    let s = lane292("lane-eject-asked", "snapshot");
    let before = s.lane().len();
    let r = s.eject("lane-292", &s.b[..10], REASON);
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.contains("454 T17"), "{r:?}");
    assert!(r.stdout.contains("make lane-start"), "{r:?}");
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
        json!(["continue: Eject 454 T17 to a fix-up repair that tags the two settings."])
    );
    // asked once: a second ask of the same change is refused
    s.refused(("lane-292", &s.b, REASON), 1, "already asked");
}

#[test]
fn an_ask_with_no_batch_change_or_reason_or_naming_no_ruling_is_refused_with_its_usage() {
    let s = lane292("lane-eject-usage", "snapshot");
    s.refused(("", &s.b, REASON), 2, "make lane-eject BATCH=");
    s.refused(("lane-292", "", REASON), 2, "make lane-eject BATCH=");
    s.refused(("lane-292", &s.b, "two"), 2, "make lane-eject BATCH=");
    s.refused(("lane-292", &s.b, "eject it now"), 2, "ask:<trigger>");
}

#[test]
fn a_ruling_unrecorded_or_naming_another_batch_or_not_the_change_s_task_is_refused() {
    let s = lane292("lane-eject-ruling", "snapshot");
    s.refused(("lane-292", &s.b, "ruled ask:lane-9-none"), 1, "no ruling");
    s.refused(
        ("lane-292", &s.b, "ruled ask:lane-13-t25"),
        1,
        "does not name",
    );
    // the ruling names 454 T17, never T15
    s.refused(("lane-292", &s.a, REASON), 1, "T15");
}

#[test]
fn a_batch_unknown_not_open_or_not_a_snapshot_s_and_a_change_outside_it_are_refused() {
    let s = lane292("lane-eject-batch", "snapshot");
    s.refused(("lane-293", &s.b, REASON), 1, "no batch lane-293");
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
fn the_verb_reads_batch_change_and_reason_from_the_environment() {
    let s = lane292("lane-eject-cli", "snapshot");
    let vars = [
        ("BATCH", "lane-292"),
        ("C", s.b.as_str()),
        ("REASON", REASON),
    ];
    let env = |k: &str| vars.iter().find(|v| v.0 == k).map(|v| v.1.to_owned());
    let said = crate::lane::cli(
        &["eject".to_owned()],
        s.dir.path(),
        std::path::Path::new("/nonexistent"),
        &env,
    );
    assert_eq!(said.code, 0, "{said:?}");
    assert_eq!(s.lane().last().unwrap()["event"], EVENT);
}

#[test]
fn a_lane_log_that_cannot_be_written_refuses_the_ask_naming_it() {
    use std::os::unix::fs::PermissionsExt;
    let s = lane292("lane-eject-unwritable", "snapshot");
    let file = s.common.join("l7r-lane/lane.jsonl");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
    s.refused(("lane-292", &s.b, REASON), 1, "lane.jsonl");
}

#[test]
fn a_live_runner_refuses_the_ask() {
    let s = lane292("lane-eject-live", "snapshot");
    let lock = l7r_shared::tool::flock_within(&crate::runner::lock_path(&s.common), 0.0)
        .unwrap()
        .unwrap();
    s.refused(("lane-292", &s.b, REASON), 1, "make lane-stop NOW=1");
    let _ = l7r_shared::tool::flock(&lock, "-u");
}
