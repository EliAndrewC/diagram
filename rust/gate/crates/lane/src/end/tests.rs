//! `make lane-end` (feature 464 T44) on lane-13's shape: a snapshot batch of two staged hand-ins, red three times, its fix-up spent,
//! stopped open on a first-pass row naming no change of it, its candidate kept at `refs/l7r/batch/lane-13`, and the round arbiter's
//! ruling `ask:lane-13-t25` recorded uncommitted in the clone. Ended: one `landed` line, nothing landed, nothing ejected, its reason
//! and ruling; one `owed` line; the ref deleted, the done refs kept; every reader of the lane's log reading the batch ended and its
//! hand-ins waiting; the fix-up's repair entry closed. Each refusal writes nothing.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};
use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

use super::end;
use crate::log::{self, BatchState, HandInState, World};

const REF: &str = "refs/l7r/batch/lane-13";
const REASON: &str = "the round arbiter ruled ask:lane-13-t25: end it and eject nothing";

struct Shape {
    dir: TempDir,
    common: std::path::PathBuf,
    a: String,
    b: String,
}

/// lane-13's shape; `fixing`: its lines cut at the `fixup` line, the batch awaiting its fix-up (its entry open).
fn lane13(tag: &str, fixing: bool) -> Shape {
    let dir = repo(tag);
    let common = dir.path().join(".git");
    commit(dir.path(), "rust/a.rs", "a\n");
    let a = git(dir.path(), &["rev-parse", "HEAD"]);
    commit(dir.path(), "rust/b.rs", "b\n");
    let b = git(dir.path(), &["rev-parse", "HEAD"]);
    git(dir.path(), &["update-ref", REF, &b]);
    git(dir.path(), &["update-ref", "refs/l7r/done/464-T01", &a]);
    git(dir.path(), &["update-ref", "refs/l7r/done/464-T02", &b]);
    let done = |sha: &str, task: &str| json!({"event": "done", "handed_in": true, "detail": format!("464 {task}"), "commit": sha, "base": "staged", "utc": "2026-11-29T08:00:00Z"});
    std::fs::write(
        common.join(l7r_shared::builder_queue::LOG),
        format!("{}\n{}\n", done(&a, "T01"), done(&b, "T02")),
    )
    .unwrap();
    let mut lines = vec![
        json!({"utc": "2026-11-29T08:47:49Z", "event": "batch", "batch": "lane-13", "mode": "snapshot", "snapshot": b, "changes": [a, b]}),
        json!({"utc": "2026-11-29T09:12:10Z", "event": "run", "batch": "lane-13", "n": 1, "code": 2, "minutes": 13.1}),
        json!({"utc": "2026-11-29T09:12:11Z", "event": "fixup", "batch": "lane-13", "n": 1, "repair": "r34", "base": b, "ref": REF, "carried": [a, b]}),
    ];
    if !fixing {
        lines.extend([
            json!({"utc": "2026-11-29T09:43:02Z", "event": "run", "batch": "lane-13", "n": 2, "code": 2, "minutes": 13.5}),
            json!({"utc": "2026-11-29T09:45:10Z", "event": "run", "batch": "lane-13", "n": 3, "code": 2, "minutes": 1.3}),
            json!({"utc": "2026-11-29T09:45:10Z", "event": "owed", "batch": "lane-13", "stopped": true, "line": "lane: batch lane-13: make land's first pass refused at attempt 3, a row naming no change of the batch"}),
        ]);
    }
    let text: String = lines
        .iter()
        .fold(String::new(), |t, l| t + &l.to_string() + "\n");
    put(dir.path(), ".git/l7r-lane/lane.jsonl", &text);
    let entry = json!({"utc": "2026-11-29T09:12:11Z", "repair": "r34", "feature": "464-x", "tasks": ["T01", "T02"], "kind": "fixup", "ejected": [], "batch": "lane-13", "why": "fixup", "units": ["rust/gate lint"], "attempt": ""});
    put(
        dir.path(),
        ".git/l7r-lane/repairs.jsonl",
        &format!("{entry}\n"),
    );
    let ruled = json!({"trigger": "ask:lane-13-t25", "kind": "ask", "asked": "Batch lane-13 stopped at attempt 3", "ruling": "continue", "what": "Route (b). End batch lane-13 and eject nothing."});
    let other = json!({"trigger": "ask:lane-12-t9", "kind": "ask", "asked": "Batch lane-12 stopped", "ruling": "continue", "what": "Resume it."});
    put(
        dir.path(),
        "specs/464-x/arbiter.jsonl",
        &format!("{other}\n{ruled}\n"),
    );
    Shape { dir, common, a, b }
}

impl Shape {
    fn lane(&self) -> Vec<Value> {
        log::read(&self.common)
    }

    fn end(&self, batch: Option<&str>, reason: Option<&str>) -> l7r_gate_core::Reply {
        end(&self.common, self.dir.path(), batch, reason)
    }

    fn has_ref(&self, name: &str) -> bool {
        !git(self.dir.path(), &["for-each-ref", name]).is_empty()
    }

    /// Each hand-in's state as `make lane` computes it, `origin/main` holding neither.
    fn states(&self) -> Vec<HandInState> {
        let pool = log::lines_of(&self.common.join(l7r_shared::builder_queue::LOG));
        let all = log::hand_ins(&pool);
        let lane = self.lane();
        let refs: BTreeSet<String> = [self.a.clone(), self.b.clone()].into();
        let hand_ins = log::on_lane(all.clone(), &refs, &lane);
        let batches = log::batches(&lane);
        let none = BTreeSet::new();
        let w = World {
            hand_ins: &hand_ins,
            all: &all,
            on_main: &none,
            log: &lane,
            batches: &batches,
        };
        hand_ins.iter().map(|h| log::state(h, &w)).collect()
    }
}

#[test]
fn lane_13_ended_lands_nothing_ejects_nothing_and_every_reader_reads_it_ended_its_hand_ins_waiting()
{
    let s = lane13("lane-end-13", false);
    assert_eq!(
        s.states(),
        vec![
            HandInState::InBatch("lane-13".to_owned()),
            HandInState::InBatch("lane-13".to_owned())
        ]
    );
    let before = s.lane().len();
    let said = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0, "{said:?}");
    let lane = s.lane();
    assert_eq!(lane.len(), before + 2);
    let landed = &lane[before];
    assert_eq!(landed["event"], "landed");
    assert_eq!(landed["batch"], "lane-13");
    assert_eq!(landed["landed"], json!([]));
    assert_eq!(landed["ejected"], json!([]));
    assert_eq!(landed["runs"], 3);
    assert_eq!(landed["minutes"], 27.9);
    assert_eq!(
        landed["ended"],
        json!({"by": "make lane-end", "reason": REASON, "ruling": "ask:lane-13-t25"})
    );
    let owed = &lane[before + 1];
    assert_eq!(owed["event"], "owed");
    assert_eq!(owed["batch"], "lane-13");
    let words = owed["line"].as_str().unwrap();
    assert_eq!(
        words,
        "lane: batch lane-13 ended by make lane-end on the round arbiter's ruling ask:lane-13-t25 - nothing landed, nothing ejected \
         (3 run(s), 27.9 minutes): its 2 change(s) wait again, and develop's next snapshot forms a new batch"
    );
    assert_eq!(said.stdout, format!("{words}\n"));
    // every reader: the batch's state, Recovery's open, each hand-in's state
    let b = log::batches(&lane).pop().unwrap();
    assert_eq!(b.state, BatchState::Landed);
    assert!(!b.open());
    // l7r_shared::lane_log::state_of
    assert_eq!(log::state_of(&b.lines), BatchState::Landed);
    assert_eq!(s.states(), vec![HandInState::Waiting, HandInState::Waiting]);
    assert!(!s.has_ref(REF), "the candidate's ref is deleted");
    assert!(s.has_ref("refs/l7r/done/464-T01") && s.has_ref("refs/l7r/done/464-T02"));
    // a second end finds it ended and writes nothing
    let again = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(again.code, 1);
    assert_eq!(
        again.stderr,
        "lane: batch lane-13 is not open (landed) - nothing to end\n"
    );
    assert_eq!(s.lane().len(), before + 2);
}

#[test]
fn a_batch_awaiting_its_fix_up_ended_closes_the_fix_up_s_entry() {
    let s = lane13("lane-end-fixing", true);
    let open = |c: &Path| -> Vec<String> {
        l7r_shared::builder_queue::repairs::open(c)
            .into_iter()
            .map(|r| r.id)
            .collect()
    };
    assert_eq!(open(&s.common), vec!["r34".to_owned()]);
    let said = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0, "{said:?}");
    assert!(open(&s.common).is_empty());
    let landed = &s.lane()[3];
    assert_eq!(
        (landed["runs"].clone(), landed["minutes"].clone()),
        (json!(1), json!(13.1))
    );
}

#[test]
fn each_refusal_names_its_fix_and_writes_nothing() {
    let s = lane13("lane-end-refuse", false);
    let before = s.lane();
    let usage = "lane: make lane-end BATCH=<id> REASON=\"<why, two words or more, naming the round arbiter's ruling it carries out: ask:<trigger>>\"\n";
    let cases: [(Option<&str>, Option<&str>, i32, String); 7] = [
        (None, Some(REASON), 2, usage.to_owned()),
        (Some("lane-13"), None, 2, usage.to_owned()),
        (Some("lane-13"), Some("later"), 2, usage.to_owned()),
        (
            Some("lane-13"),
            Some("the gate keeps failing"),
            2,
            "lane: a batch is ended only on the round arbiter's ruling - REASON= names its trigger (ask:<trigger>), and make arbiter-ask asks one\n".to_owned(),
        ),
        (
            Some("lane-13"),
            Some("ruled so by ask:lane-13-t99"),
            1,
            format!(
                "lane: no ruling of the round arbiter holds the trigger ask:lane-13-t99 (read: every specs/*/arbiter.jsonl of {}) - make arbiter-ask asks one\n",
                s.dir.path().display()
            ),
        ),
        (
            Some("lane-13"),
            Some("ruled so by ask:lane-12-t9"),
            1,
            "lane: the ruling ask:lane-12-t9 does not name batch lane-13 - name the ruling that ends it\n".to_owned(),
        ),
        (
            Some("lane-99"),
            Some("ruled so by ask:lane-13-t25"),
            1,
            "lane: the ruling ask:lane-13-t25 does not name batch lane-99 - name the ruling that ends it\n".to_owned(),
        ),
    ];
    for (batch, reason, code, stderr) in cases {
        let said = s.end(batch, reason);
        let (got, want) = ((said.code, said.stderr), (code, stderr));
        assert_eq!(got, want, "{batch:?} {reason:?}");
    }
    // a ruling naming a batch the log has none of
    let ruled =
        json!({"trigger": "ask:lane-77-t1", "ruling": "continue", "what": "End batch lane-77."});
    put(
        s.dir.path(),
        "specs/464-x/arbiter.jsonl",
        &format!("{ruled}\n"),
    );
    let none = s.end(Some("lane-77"), Some("ruled so (ask:lane-77-t1)."));
    assert_eq!(
        (none.code, none.stderr),
        (1, "lane: the lane's log has no batch lane-77\n".to_owned())
    );
    assert_eq!(s.lane(), before);
    assert!(s.has_ref(REF));
}

#[test]
fn a_live_runner_refuses_the_end_naming_make_lane_stop() {
    let s = lane13("lane-end-live", false);
    let lock = crate::runner::lock_path(&s.common);
    // `--no-fork`: the sleep is the process holding the lock, so killing it leaves nothing running
    let mut holder = std::process::Command::new("flock")
        .arg("--no-fork")
        .arg(&lock)
        .args(["sleep", "30"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let t0 = std::time::Instant::now();
    while !crate::runner::held(&s.common) && t0.elapsed().as_secs() < 5 {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let said = s.end(Some("lane-13"), Some(REASON));
    let _ = holder.kill();
    let _ = holder.wait();
    assert_eq!(said.code, 1);
    assert_eq!(
        said.stderr,
        "lane: the lane's runner is alive, and would resume batch lane-13 - make lane-stop NOW=1 first, then make lane-end again\n"
    );
    assert_eq!(s.lane().len(), 6);
}

#[test]
fn the_verb_reads_batch_and_reason_from_the_environment() {
    let s = lane13("lane-end-cli", false);
    let vars = [("BATCH", "lane-13"), ("REASON", REASON)];
    let env = |k: &str| vars.iter().find(|v| v.0 == k).map(|v| v.1.to_owned());
    let said = crate::lane::cli(
        &["end".to_owned()],
        s.dir.path(),
        Path::new("/nonexistent"),
        &env,
    );
    assert_eq!(said.code, 0, "{said:?}");
    assert_eq!(s.lane().last().unwrap()["event"], "owed");
    assert!(!s.has_ref(REF));
}

#[test]
fn a_bare_ask_token_names_no_trigger() {
    let s = lane13("lane-end-bare", false);
    let before = s.lane();
    for reason in ["ruled so by ask: nothing more", "ruled so by (ask:)."] {
        let said = s.end(Some("lane-13"), Some(reason));
        assert_eq!(said.code, 2, "{reason}");
        let named = said.stderr.contains("names its trigger (ask:<trigger>)");
        assert!(named, "{reason}");
    }
    assert_eq!(s.lane(), before);
}

#[test]
fn run_outside_a_work_tree_the_ruling_is_read_in_the_clone() {
    let s = lane13("lane-end-outside", false);
    let outside = TempDir::new("lane-end-outside-cwd");
    let roots = super::roots(&s.common, outside.path());
    assert_eq!(
        roots,
        vec![outside.path().to_path_buf(), s.dir.path().to_path_buf()]
    );
    let said = end(&s.common, outside.path(), Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0, "{said:?}");
    assert_eq!(s.lane().last().unwrap()["event"], "owed");
}

#[test]
fn a_log_that_cannot_be_written_refuses_naming_it() {
    use std::os::unix::fs::PermissionsExt;
    let s = lane13("lane-end-unwritable", false);
    let file = log::path(&s.common);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
    let said = s.end(Some("lane-13"), Some(REASON));
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(said.code, 1, "{said:?}");
    assert!(said.stdout.is_empty());
    let head = format!("lane: {}: ", file.display());
    assert!(said.stderr.starts_with(&head), "{}", said.stderr);
    assert!(said.stderr.ends_with('\n'));
    assert_eq!(s.lane().len(), 6);
    assert!(s.has_ref(REF), "nothing written, the candidate's ref kept");
}

#[test]
fn a_batch_with_an_earlier_ejection_ended_keeps_it_ejected() {
    let s = lane13("lane-end-ejected", false);
    let eject = json!({"utc": "2026-11-29T09:44:00Z", "event": "eject", "batch": "lane-13", "change": s.a, "why": "refusal"});
    let text = std::fs::read_to_string(log::path(&s.common)).unwrap() + &eject.to_string() + "\n";
    put(s.dir.path(), ".git/l7r-lane/lane.jsonl", &text);
    let said = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0, "{said:?}");
    let lane = s.lane();
    assert_eq!(lane[lane.len() - 2]["ejected"], json!([s.a]));
    let words = lane.last().unwrap()["line"].as_str().unwrap().to_owned();
    let standing = words.contains("nothing landed, its 1 earlier ejection(s) standing");
    assert!(standing, "{words}");
    assert!(words.contains("its 1 change(s) wait again"), "{words}");
}
