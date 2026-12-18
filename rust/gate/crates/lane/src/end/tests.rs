// `make lane-end` (feature 464 T44) on lane-13's shape: a snapshot batch of two staged hand-ins, red three times, its fix-up spent,
// stopped open on a first-pass row naming no change of it, its candidate kept at `refs/l7r/batch/lane-13`, and the round arbiter's
// ruling `ask:lane-13-t25` recorded uncommitted in the coordinator's tree (the develop branch layout, 476 T53: the checkout's
// `.worktrees/coordinator`, named in the registry). Ended: one `landed` line, nothing landed, nothing ejected, its reason
// and ruling; one `owed` line; the ref deleted, the done refs kept; every reader of the lane's log reading the batch ended and its
// hand-ins waiting; the fix-up's repair entry closed. Each refusal writes nothing.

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
    coordinator: std::path::PathBuf,
    a: String,
    b: String,
}

// lane-13's shape; `fixing`: its lines cut at the `fixup` line, the batch awaiting its fix-up (its entry open).
fn lane13(tag: &str, fixing: bool) -> Shape {
    let dir = repo(tag);
    let common = dir.path().join(".git");
    commit(dir.path(), "rust/a.rs", "a\n");
    let a = git(dir.path(), &["rev-parse", "HEAD"]);
    commit(dir.path(), "rust/b.rs", "b\n");
    let b = git(dir.path(), &["rev-parse", "HEAD"]);
    git(dir.path(), &["update-ref", REF, &b]);
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(dir.path());
    git(dir.path(), &["update-ref", "refs/l7r/done/464-T01", &a]);
    git(dir.path(), &["update-ref", "refs/l7r/done/464-T02", &b]);
    let done = |sha: &str, task: &str| json!({"event": "done", "handed_in": true, "detail": format!("464 {task}"), "commit": sha, "base": "staged", "utc": "2026-11-29T08:00:00Z"});
    std::fs::write(
        common.join(l7r_shared::names::POOL_LOG),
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
        &coordinator,
        "specs/464-x/arbiter.jsonl",
        &format!("{other}\n{ruled}\n"),
    );
    Shape {
        dir,
        common,
        coordinator,
        a,
        b,
    }
}

impl Shape {
    fn lane(&self) -> Vec<Value> {
        log::read(&self.common).to_vec()
    }

    fn end(&self, batch: Option<&str>, reason: Option<&str>) -> l7r_gate_core::Reply {
        end(&self.common, self.dir.path(), batch, reason)
    }

    fn has_ref(&self, name: &str) -> bool {
        !git(self.dir.path(), &["for-each-ref", name]).is_empty()
    }

    // Each hand-in's state as `make lane` computes it, `origin/main` holding neither.
    fn states(&self) -> Vec<HandInState> {
        let pool = log::lines_of(&self.common.join(l7r_shared::names::POOL_LOG));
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
                "lane: no ruling of the round arbiter holds the trigger ask:lane-13-t99 (read: every specs/*/arbiter.jsonl of {} and {}) - make arbiter-ask asks one\n",
                s.dir.path().display(),
                s.coordinator.display()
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
        &s.coordinator,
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
    // the lock held by this process's own open of it: end's open is another, refused it at once
    let lock = l7r_shared::tool::flock_within(&crate::locks::lock_path(&s.common), 1.0)
        .unwrap()
        .unwrap();
    let said = s.end(Some("lane-13"), Some(REASON));
    drop(lock);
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

// Run from outside any tree, the arbiter's uncommitted ruling is read in the coordinator's tree, never the main checkout (the
// common directory's parent; 463 T068), and the batch ends.
#[test]
fn run_outside_a_work_tree_the_ruling_is_read_in_the_coordinator_s_tree() {
    let s = lane13("lane-end-outside", false);
    let outside = TempDir::new("lane-end-outside-cwd");
    assert_eq!(
        super::roots(&s.common, outside.path()),
        vec![outside.path().to_path_buf(), s.coordinator.clone()]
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

const KEPT: &str = "refs/l7r/fixup-ended/lane-13";

// lane-13's shape with its fix-up r34 ARRIVED (one commit on the batch as carried, at the ref) and `staging` one hand-in past the
// batch's snapshot; `staged` sets `hand-in-base`; `clash` makes that hand-in add the fix-up's own file, so the carry stops.
fn arrived(tag: &str, staged: bool, clash: bool) -> (Shape, String, String) {
    let s = lane13(tag, false);
    let p = s.dir.path();
    // one path a commit
    let commit = |rel: &str, text: &str| {
        put(p, rel, text);
        git(p, &["add", rel]);
        git(p, &["commit", "-qm", "c"]);
    };
    git(p, &["checkout", "-q", "-b", "staging"]);
    let other = if clash { "rust/fix.rs" } else { "rust/d.rs" };
    commit(other, "another hand-in\n");
    let tip = git(p, &["rev-parse", "HEAD"]);
    git(p, &["checkout", "-q", "main"]);
    commit("rust/fix.rs", "the fix-up's lines\n");
    let fix = git(p, &["rev-parse", "HEAD"]);
    git(p, &["update-ref", REF, &fix]);
    if staged {
        put(
            &s.coordinator,
            l7r_shared::switches::FILE,
            &json!({"hand-in-base": {"state": "staged"}}).to_string(),
        );
    }
    (s, tip, fix)
}

// 464 T69 (4): an ended batch's ARRIVED fix-up is carried onto `staging` - its delta alone, one commit on the tip that stands - so
// the next snapshot batch holds it (three hand carries on 2026-11-29: lane-22's r45, lane-23's r46, lane-24's r47).
#[test]
fn an_ended_batch_s_arrived_fix_up_is_carried_onto_staging() {
    let (s, tip, fix) = arrived("lane-end-fixup", true, false);
    let p = s.dir.path();
    let said = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0, "{said:?}");
    let now = git(p, &["rev-parse", "refs/heads/staging"]);
    assert_ne!(now, tip, "staging moved");
    assert_eq!(git(p, &["rev-parse", "refs/heads/staging^"]), tip);
    assert_eq!(
        git(p, &["show", "refs/heads/staging:rust/fix.rs"]),
        "the fix-up's lines"
    );
    assert_eq!(
        git(p, &["show", "refs/heads/staging:rust/d.rs"]),
        "another hand-in"
    );
    let subject = git(p, &["log", "-1", "--format=%s", "refs/heads/staging"]);
    let named = subject.contains("lane-13") && subject.contains("r34");
    assert!(named, "{subject}");
    let words = s.lane().last().unwrap()["line"]
        .as_str()
        .unwrap()
        .to_owned();
    let carried = format!(
        "its fix-up r34 ({}) carried onto staging as {}",
        &fix[..10],
        &now[..10]
    );
    assert!(words.contains(&carried), "{words}");
    assert!(!s.has_ref(REF) && !s.has_ref(KEPT));
}

// 464 T69 (4): a carry that stops ends the batch all the same (the ruling carried out), `staging` unmoved, the commit kept under its
// own ref and the hand carry named; off `staged` nothing is carried and the commit is kept and named likewise.
#[test]
fn a_fix_up_that_cannot_be_carried_is_kept_and_named() {
    for (tag, staged, clash, why) in [
        (
            "lane-end-fixup-clash",
            true,
            true,
            "stops in conflict on rust/fix.rs",
        ),
        (
            "lane-end-fixup-origin",
            false,
            false,
            "hand-in-base is not staged",
        ),
    ] {
        let (s, tip, fix) = arrived(tag, staged, clash);
        let p = s.dir.path();
        let said = s.end(Some("lane-13"), Some(REASON));
        assert_eq!(said.code, 0, "{said:?}");
        assert_eq!(git(p, &["rev-parse", "refs/heads/staging"]), tip);
        assert_eq!(git(p, &["rev-parse", KEPT]), fix);
        assert!(!s.has_ref(REF));
        let words = s.lane().last().unwrap()["line"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(words.contains(why), "{words}");
        let kept = format!("its fix-up r34 ({}) is kept at {KEPT}", &fix[..10]);
        assert!(words.contains(&kept), "{words}");
    }
}

// 477 T29 (lane-253's r298, carried by hand by 477 T28): a carry onto `staging` that stops is FILED as an integrate repair, `why`
// `ended`, its delta kept at its own ref for the handout to pick - so `make builder-next` offers it and the `owed` line names it,
// never a hand carry; off `staged` (no `staging` to carry onto) nothing is filed.
#[test]
fn a_fix_up_whose_carry_stops_is_filed_for_a_builder() {
    let (s, _, fix) = arrived("lane-end-fixup-filed", true, true);
    s.end(Some("lane-13"), Some(REASON));
    let repairs = crate::repairs::read(&s.common);
    let e = repairs.last().unwrap();
    assert_eq!(e["repair"], "r35");
    assert_eq!(
        (&e["kind"], &e["why"], &e["batch"]),
        (
            &json!("integrate"),
            &json!("ended"),
            &json!("ended-lane-13")
        )
    );
    assert_eq!(
        (&e["feature"], &e["tasks"], &e["ejected"]),
        (&json!(""), &json!([]), &json!([fix]))
    );
    let carry = "refs/l7r/fixup-carry/lane-13";
    assert_eq!(e["attempt"], carry);
    assert_eq!(git(s.dir.path(), &["rev-parse", carry]), fix);
    let unit = e["units"][0].as_str().unwrap_or_default();
    assert!(unit.ends_with("stops in conflict on rust/fix.rs"), "{e}");
    let words = s.lane().last().unwrap()["line"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(words.contains("filed as integrate repair r35"), "{words}");
    assert!(!words.contains("by hand"), "{words}");
    let (s, _, _) = arrived("lane-end-fixup-unfiled", false, false);
    s.end(Some("lane-13"), Some(REASON));
    assert_eq!(crate::repairs::read(&s.common).len(), 1);
}

// 477 T127 (folded: lane-280's r331, 2026-12-07): the fix-up whose stopped carry is filed as an integrate repair is answered moot by
// that filing - its handed-in commit's done ref parked at `refs/l7r/fixup-ended/<id>` - so no hand-in after names it to close by hand
// (477 T121's named r331 beside r333, filed for the same commit, and the session ran `make repair-moot`).
#[test]
fn a_fix_up_filed_as_an_integrate_repair_is_answered_moot_by_the_filing() {
    let (s, _, fix) = arrived("lane-end-fixup-filed-moot", true, true);
    let p = s.dir.path();
    let done_ref = "refs/l7r/done/464-T09";
    git(p, &["update-ref", done_ref, &fix]);
    let pool = s.common.join(l7r_shared::names::POOL_LOG);
    let done = json!({"event": "done", "handed_in": true, "detail": "464 T09", "commit": fix, "repair_of": "r34", "base": "staged", "utc": "2026-11-29T09:40:00Z"});
    let text = std::fs::read_to_string(&pool).unwrap() + &done.to_string() + "\n";
    std::fs::write(&pool, text).unwrap();
    s.end(Some("lane-13"), Some(REASON));
    let moot: Vec<Value> = log::lines_of(&pool)
        .into_iter()
        .filter(|l| l["event"] == l7r_shared::lane_log::MOOT)
        .collect();
    assert_eq!(moot.len(), 1, "{moot:?}");
    assert_eq!(
        (
            &moot[0]["repair_of"],
            &moot[0]["batch"],
            &moot[0]["changes"]
        ),
        (&json!("r34"), &json!("lane-13"), &json!([fix]))
    );
    let why = moot[0]["moot"].as_str().unwrap_or_default();
    assert!(why.contains("filed as integrate repair r35"), "{why}");
    assert!(!s.has_ref(done_ref));
    assert_eq!(git(p, &["rev-parse", KEPT]), fix);
    let words = s.lane().last().unwrap()["line"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(words.contains("filed as integrate repair r35"), "{words}");
    let moot_said = "its fix-up r34 answered moot by that filing";
    assert!(words.contains(moot_said), "{words}");
}

// 464 T69 (4): a fix-up a run of the batch dropped (its `fixed` line's code not 0) is kept, never carried, and named so.
#[test]
fn a_fix_up_a_run_dropped_is_kept_not_carried() {
    let (s, tip, fix) = arrived("lane-end-fixup-dropped", true, false);
    let p = s.dir.path();
    let log = p.join(".git/l7r-lane/lane.jsonl");
    let fixed = json!({"utc": "2026-11-29T09:44:00Z", "event": "fixed", "batch": "lane-13", "commit": fix, "code": 2});
    let text = std::fs::read_to_string(&log).unwrap() + &fixed.to_string() + "\n";
    std::fs::write(&log, text).unwrap();
    let said = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0);
    assert_eq!(git(p, &["rev-parse", "refs/heads/staging"]), tip);
    let words = s.lane().last().unwrap()["line"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(words.contains("not carried: a run of the batch dropped it"));
}

// 477 T636: the pool tree held for the batch's fix-up (every task of its repair entry, lane-551's r573 on b1 2026-12-16) is freed
// by the end, its uncommitted work kept at `refs/l7r/fixup-ended/<id>` first.
#[test]
fn the_end_frees_its_fix_up_s_tree_its_uncommitted_work_kept() {
    let s = lane13("lane-end-fixup-tree", true);
    let p = s.dir.path();
    let b1 = p.join(".worktrees/b1");
    git(
        p,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &b1.to_string_lossy(),
            "HEAD",
        ],
    );
    std::fs::write(b1.join("rust/fix.rs"), "half done\n").unwrap();
    let mut trees = l7r_shared::builder_pool::read_all(&s.common);
    trees.push(l7r_shared::builder_pool::Tree {
        tree: b1.clone(),
        feature: "464".to_owned(),
        tasks: vec!["T01".to_owned(), "T02".to_owned()],
        since: "2026-11-29T09:12:30Z".to_owned(),
    });
    l7r_shared::builder_pool::write(&s.common, &trees).unwrap();
    let said = s.end(Some("lane-13"), Some(REASON));
    assert_eq!(said.code, 0, "{said:?}");
    let now = l7r_shared::builder_pool::read(&s.common);
    assert!(now.iter().find(|x| x.tree == b1).unwrap().tasks.is_empty());
    let kept = "refs/l7r/fixup-ended/lane-13";
    assert_eq!(
        git(p, &["show", &format!("{kept}:rust/fix.rs")]),
        "half done"
    );
    let words = s.lane().last().unwrap()["line"]
        .as_str()
        .unwrap()
        .to_owned();
    let freed = format!(
        "; its fix-up r34's tree {} freed (its uncommitted work kept at {kept}, ",
        b1.display()
    );
    assert!(words.contains(&freed), "{words}");
}
