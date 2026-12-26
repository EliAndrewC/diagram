// The fix-up's readings on lines and reds held in memory, with no git and no `make` needed: where an actor runs on a bare directory
// its git calls fail, and what it then writes is the case.

use std::path::PathBuf;

use l7r_os::tempdir::TempDir;

use super::*;

const ID: &str = "lane-9";

// the fix-up's test helpers, which stand in `bare` because the snapshot crate's tests read them too
pub(in crate::run) use crate::run::bare::{
    changes, gap, lane, of, phase, redden, reds, row, strings,
};

// `lane` with batch lane-9's fix-up asked and its commit recorded by a `fixed` line.
fn recorded(l: &Lane) {
    l.append(KIND, &json!({"batch": ID, "repair": "r1", "base": "b0"}))
        .unwrap();
    let fields = json!({"batch": ID, "commit": "c0ffee", "code": 0});
    l.append("fixed", &fields).unwrap();
}

#[test]
fn the_owed_line_names_five_reds_and_counts_the_rest() {
    let units: Vec<String> = (1..=7).map(|i| format!("f{i} cover-run")).collect();
    assert_eq!(shown(&units[..2]), "f1 cover-run, f2 cover-run");
    assert_eq!(
        shown(&units),
        "f1 cover-run, f2 cover-run, f3 cover-run, f4 cover-run, f5 cover-run (+2 more)"
    );
}

// A phase that failed naming no red stands on the attempt's list, and on the fix-up's where one can be asked.
#[test]
fn a_list_lacking_a_failed_phase_s_reds_says_so_beside_the_reds_it_holds() {
    let output = "GATE FAILED: static hooks-test (every phase ran)\n";
    let red = reds(&[phase("lint", "lib")], output);
    let said = |units: &[&str], one: &[&str]| {
        let (mut units, mut one) = (strings(units), strings(one));
        not_whole(&mut units, &mut one, &red, output);
        (units, one)
    };
    let unread = "phase hooks-test unread: it failed and named no red, so this list is not whole";
    let whole = strings(&["lib lint", unread]);
    assert_eq!(said(&["lib lint"], &["lib lint"]), (whole.clone(), whole));
    assert_eq!(
        said(&["lib test"], &[]),
        (strings(&["lib test", unread]), Vec::new())
    );
    assert_eq!(said(&[], &[]), (Vec::new(), Vec::new()));
}

// A red only in a file the fix-up added is its own; one a change of the batch holds too is that change's.
#[test]
fn a_red_only_in_the_fix_up_s_own_files_is_its_own() {
    let set = changes(&["a.txt", "b.txt"]);
    let red = reds(&[], &gap("fixed.txt"));
    let own = owned(strings(&["fixed.txt"]), &red, &set);
    assert_eq!(own, ["fixed.txt cover-run"]);
    let shared = reds(&[], &gap("a.txt"));
    assert!(owned(strings(&["fixed.txt", "a.txt"]), &shared, &set).is_empty());
    assert!(owned(strings(&["fixed.txt"]), &shared, &set).is_empty());
}

// A first-pass row naming a file of the fix-up's delta is the fix-up's whether or not a change holds the file too; one naming only
// a change's file is not.
#[test]
fn a_first_pass_row_over_the_fix_up_s_delta_is_its_own_whoever_else_holds_the_file() {
    let set = changes(&["a.txt", "b.txt"]);
    let claim = "claims-gate.sh: a claim owed (b.txt::reach#the-reach): make claims-owed";
    let rows = reds(&[], &row(claim));
    let unit = format!("first-pass {claim}");
    assert_eq!(owned(strings(&["fixed.txt", "b.txt"]), &rows, &set), [unit]);
    assert!(owned(strings(&["fixed.txt"]), &rows, &set).is_empty());
    let moved = "review-gate.sh: drawing or placement code moved (fixed.txt) and no declaration answers this delta";
    let rows = reds(&[], &row(moved));
    assert_eq!(owned(strings(&["fixed.txt"]), &rows, &set).len(), 1);
}

// The delta is read only where the batch has a commit not dropped.
#[test]
fn a_batch_with_no_fix_up_has_no_red_of_its_own_and_one_whose_delta_cannot_be_read_has_none() {
    let t = TempDir::new("lane-fixup-own-none");
    let l = lane(t.path());
    let set = changes(&["a.txt"]);
    let red = reds(&[], &gap("fixed.txt"));
    assert!(own(&l, ID, t.path(), &red, &set).is_empty());
    recorded(&l);
    assert!(own(&l, ID, t.path(), &red, &set).is_empty());
}

#[test]
fn the_fix_up_s_own_red_drops_its_commit_with_its_units_and_a_later_read_finds_it_dropped() {
    let t = TempDir::new("lane-fixup-own-red");
    let l = lane(t.path());
    recorded(&l);
    let mut fix = Fix::read(&l, ID);
    assert_eq!(fix.commit.as_deref(), Some("c0ffee"));
    assert_eq!(fix.own_red(&l, ID, &[]), Ok(None));
    let own = strings(&["fixed.txt cover-run"]);
    assert_eq!(fix.own_red(&l, ID, &own), Ok(Some("c0ffee".to_owned())));
    assert_eq!(fix.commit, None);
    let last = of(t.path(), "fixed").pop().unwrap();
    assert_eq!(
        (&last["code"], &last["own"], &last["commit"]),
        (&json!(1), &json!(own), &json!("c0ffee"))
    );
    let read = Fix::read(&l, ID);
    assert!(read.spent && !read.waiting);
    assert_eq!(read.commit, None);
}

#[test]
fn a_drop_writes_one_line_and_a_drop_with_no_commit_none() {
    let t = TempDir::new("lane-fixup-drop-off");
    let l = lane(t.path());
    let mut fix = Fix {
        spent: true,
        waiting: false,
        commit: Some("c0ffee".to_owned()),
    };
    assert_eq!(fix.drop_off(&l, ID), Ok(()));
    assert_eq!(fix.drop_off(&l, ID), Ok(()));
    let lines = of(t.path(), "fixed");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["code"], 1);
}

// A ref that cannot be kept owes nothing while the gate runs: the attempt's end asks.
#[test]
fn an_early_fix_up_whose_ref_cannot_be_kept_owes_nothing() {
    let t = TempDir::new("lane-fixup-early-none");
    let l = lane(t.path());
    let units = strings(&["a.txt cover-run"]);
    let at = ("/a/lane-9-1.log", "t0", None);
    let asked = early(&l, (ID, t.path()), &[], 1, &units, at);
    assert_eq!(asked, Ok(()));
    assert!(log::read(t.path()).is_empty());
}

// An ended batch's fix-up whose commit no line records is read at its ref, which holds none here.
#[test]
fn an_ended_batch_s_fix_up_that_never_arrived_is_none() {
    let t = TempDir::new("lane-fixup-ended-none");
    let l = lane(t.path());
    let asked = json!({"batch": ID, "repair": "r1", "base": "b0", "ref": "refs/l7r/batch/lane-9"});
    l.append(KIND, &asked).unwrap();
    let lines = log::read(t.path());
    assert!(of_ended(t.path(), &lines, ID).is_none());
}

// The carry's three ends, on the tree as the carry left it.
#[test]
fn a_carry_that_stops_drops_the_fix_up_and_one_on_the_lane_s_own_tree_stops_the_runner_and_keeps_it(
) {
    let t = TempDir::new("lane-fixup-topped");
    let l = lane(t.path());
    let asked = || Fix {
        spent: true,
        waiting: false,
        commit: Some("c0ffee".to_owned()),
    };
    let on = (ID, t.path(), "b0");
    let mut fix = asked();
    let stopped = (
        2,
        "carry: refused - nothing carried\n",
        &state::Carry::Stopped,
    );
    let said = fix.topped(&l, on, "c0ffee", stopped).unwrap_err();
    assert_eq!(said, "lane: batch lane-9: the carry of its fix-up c0ffee stopped (exit 2) on the lane's own tree, no change named - the batch stays open and the fix-up kept, resumed at the next make lane-start: carry: refused - nothing carried");
    assert!(fix.commit.is_some());
    let line = of(t.path(), "carry").pop().unwrap();
    assert_eq!(
        (&line["conflict"], &line["fixup"], &line["code"]),
        (&json!([]), &json!("c0ffee"), &json!(2))
    );
    assert!(of(t.path(), "fixed").is_empty());
    let dropped = (1, "", &state::Carry::Dropped);
    assert_eq!(fix.topped(&l, on, "c0ffee", dropped), Ok(()));
    assert_eq!(fix.commit, None);
    let mut fix = asked();
    let carried = (0, "", &state::Carry::Carried);
    assert_eq!(fix.topped(&l, on, "c0ffee", carried), Ok(()));
    assert!(fix.commit.is_some());
    let codes: Vec<Value> = of(t.path(), "fixed")
        .iter()
        .map(|x| x["code"].clone())
        .collect();
    assert_eq!(codes, [1, 0]);
}

// Repair r1 over T01 of batch lane-9, its units `units`: its id.
pub(in crate::run) fn entry(common: &Path, units: &[&str]) -> String {
    let entry = repairs::Entry {
        feature: "461-x".to_owned(),
        tasks: strings(&["T01"]),
        kind: KIND.to_owned(),
        ejected: Vec::new(),
        batch: ID.to_owned(),
        why: KIND.to_owned(),
        units: strings(units),
        attempt: String::new(),
    };
    repairs::file_with(common, "2026-11-28T00:00:00Z", &entry, &[]).unwrap()
}

// A scratch clone at the knob `lane-dispatch` `runner`, no repository in it: its common directory, the pool tree its brief's
// stand-in names, and its `claude`.
pub(in crate::run) struct Dispatching {
    _dir: TempDir,
    pub common: PathBuf,
    pub pool: PathBuf,
    shell: String,
    claude: String,
}

pub(in crate::run) fn dispatching(tag: &str, claude: &str) -> Dispatching {
    let dir = TempDir::new(tag);
    let common = dir.path().join("repo/.git");
    let pool = dir.path().join("pool-t1");
    std::fs::create_dir_all(&common).unwrap();
    std::fs::create_dir_all(&pool).unwrap();
    let by = l7r_lane::tiers::By {
        why: "491 T07's test",
        who: "test",
        utc: "2026-12-03T12:00:00Z",
    };
    let clone = l7r_lane_facts::knobs::clone_of(&common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::LANE_DISPATCH, "runner", by).unwrap();
    let program = |name: &str, script: &str| {
        let at = dir.path().join(name);
        l7r_gate_core::write_executable(&at, script);
        at.to_string_lossy().into_owned()
    };
    let block = format!(
        "#!/bin/sh\necho 'BUILDER-BRIEF 461 T01 KIND=fixup JOBS=1 TREE={}'\n",
        pool.display()
    );
    Dispatching {
        shell: program("shell", &block),
        claude: program("claude", claude),
        _dir: dir,
        common,
        pool,
    }
}

impl Dispatching {
    pub(in crate::run) fn env(&self) -> impl Fn(&str) -> Option<String> + '_ {
        |k| match k {
            builder::SHELL => Some(self.shell.clone()),
            crate::dispatch::PROGRAM => Some(self.claude.clone()),
            _ => None,
        }
    }

    pub(in crate::run) fn lane<'a>(&'a self, env: &'a dyn Fn(&str) -> Option<String>) -> Lane<'a> {
        Lane {
            env,
            ..lane(&self.common)
        }
    }
}

mod wake;

// A first pass refused on spec-lint, its row cut so it names no path: the batch's one fix-up's while it is not spent, and its
// entry's text the row whole, which the unit cuts. A row of the attempt that is not among the units is left out.
#[test]
fn a_cut_spec_lint_row_is_the_one_fix_up_s_and_its_entry_takes_it_whole() {
    let t = TempDir::new("lane-fixup-refused");
    let l = lane(t.path());
    let spec_lint = "push-checks:  that measured it, or label it as a one-shot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)` | spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply). | audit-register: 77 entries well formed; the delta's 0 mechanism(s) each named by one | conflict-markers: none in 22343 tracked file(s) | record: builds cleanly (4426 page(s)) | money-candidates: 0 amount(s) owed a decision | glossary: in sync (2889 terms) | sync-with-main: spec-lint found something a review round would otherwise spend itself on (above) - feature 236, the GM: mistakes caught early and cheaply - it said: ot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)` | spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply).";
    let text = row(&format!("{spec_lint}\n  entry-gate.sh: another row"));
    let red = reds(&[], &row(spec_lint));
    let out = redden(&red, &changes(&["a.txt", "b.txt"]));
    let attribute::Refusal::Unnamed(rows) = attribute::refusal(&red, &changes(&["a.txt"])) else {
        panic!("a row that names a change");
    };
    assert!(refused(&l, ID, &rows, &out));
    let attempt = t.path().join("lane-9-1.log");
    std::fs::write(&attempt, text).unwrap();
    let whole = rows_whole(t.path(), &attempt.to_string_lossy(), &out.units);
    assert_eq!(whole, spec_lint);
    recorded(&l);
    assert!(!refused(&l, ID, &rows, &out));
}

// Only this batch's own line of this same commit says the arrival is recorded.
#[test]
fn a_fix_up_s_arrival_on_the_candidate_is_recorded_once_and_none_with_no_commit() {
    let t = TempDir::new("lane-fixup-on-candidate");
    let l = lane(t.path());
    let fix = |commit: Option<&str>| Fix {
        spent: true,
        waiting: false,
        commit: commit.map(str::to_owned),
    };
    assert_eq!(fix(None).on_candidate(&l, ID), Ok(()));
    assert!(log::read(t.path()).is_empty());
    l.append("fixed", &json!({"batch": "lane-8", "commit": "c0ffee"}))
        .unwrap();
    l.append("fixed", &json!({"batch": ID, "commit": "0ther"}))
        .unwrap();
    l.append("run", &json!({"batch": ID, "commit": "c0ffee"}))
        .unwrap();
    let c = fix(Some("c0ffee"));
    assert_eq!(c.on_candidate(&l, ID), Ok(()));
    assert_eq!(c.on_candidate(&l, ID), Ok(()));
    let lines = of(t.path(), "fixed");
    assert_eq!(lines.len(), 3);
    assert_eq!(
        (&lines[2]["batch"], &lines[2]["code"]),
        (&json!(ID), &json!(0))
    );
}

// Would catch a later fix-up line of another batch, attempt or attempt file taken as the one owed while this gate ran.
#[test]
fn the_early_line_read_is_its_own_batch_s_attempt_s_and_file_s() {
    let t = TempDir::new("lane-fixup-early-at");
    let l = lane(t.path());
    let own = json!({"batch": ID, "n": 1, EARLY: true, "repair": "r1", "attempt": "/a/1.log"});
    let read = || early_at(t.path(), ID, 1, "/a/1.log").map(|x| x["repair"].clone());
    l.append(KIND, &own).unwrap();
    for (key, value) in [
        ("batch", json!("lane-8")),
        ("n", json!(2)),
        (EARLY, json!(false)),
        ("repair", Value::Null),
        ("attempt", json!("/a/2.log")),
    ] {
        let mut near = own.clone();
        near[key] = value;
        if key != "repair" {
            near["repair"] = json!("r2");
        }
        l.append(KIND, &near).unwrap();
        assert_eq!(read(), Some(json!("r1")), "{key}");
    }
    // a line naming no attempt file stands for its attempt whatever the file
    let mut any = own;
    any["attempt"] = Value::Null;
    any["repair"] = json!("r3");
    l.append(KIND, &any).unwrap();
    assert_eq!(read(), Some(json!("r3")));
}
