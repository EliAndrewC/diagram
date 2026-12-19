// The fix-up's readings on lines and reds held in memory (491 T06, plan D1, D4): no git and no `make` needed - where an actor runs on a
// bare directory its git calls fail, and what it then writes is the case. The real-git tests these stand in for are the rows of
// `specs/491-fast-tests/plan/map-runner-run.tsv`.

use std::collections::BTreeMap;

use l7r_base::tempdir::TempDir;

use super::*;

const ID: &str = "lane-9";

fn no_env(_: &str) -> Option<String> {
    None
}

// A lane whose common directory is `common`, its clock at `now`.
pub(in crate::run) fn lane_at<'a>(common: &'a Path, now: &'a dyn Fn() -> f64) -> Lane<'a> {
    Lane {
        common,
        now,
        env: &no_env,
        moved: Box::leak(Box::default()),
    }
}

pub(in crate::run) fn lane(common: &Path) -> Lane<'_> {
    lane_at(common, &|| 0.0)
}

pub(in crate::run) fn strings(of: &[&str]) -> Vec<String> {
    of.iter().map(|s| (*s).to_owned()).collect()
}

// A red Phase line of `step` over the crate `dir`, as the checks write it.
pub(in crate::run) fn phase(step: &str, dir: &str) -> Value {
    json!({"ev": "Phase", "src": "rust", "step": step, "t0": "2", "t1": "3", "code": 101, "clone": "/nonexistent", "crates": [dir]})
}

// The reds of an attempt whose Phase lines are `events` and output `text`, as the landing's reader reads them.
pub(in crate::run) fn reds(events: &[Value], text: &str) -> Vec<Red> {
    let place = Place {
        tree: "/nonexistent".into(),
        canon: "/nonexistent".into(),
        clones: BTreeMap::new(),
    };
    attribute::reds(events, ("1", "9"), &place, text)
}

// The changes T01, T02, ... each writing its file of `files`.
pub(in crate::run) fn changes(files: &[&str]) -> Vec<Change> {
    let one = |(i, f): (usize, &&str)| Change {
        files: strings(&[f]),
        tasks: vec![format!("T{:02}", i + 1)],
    };
    files.iter().enumerate().map(one).collect()
}

// The red attempt `reds` makes over `changes`, as `attempt.rs`'s `reds_of` builds it.
pub(in crate::run) fn redden(reds: &[Red], changes: &[Change]) -> Redden {
    Redden {
        n: 1,
        attempt: "/a/lane-9-1.log".to_owned(),
        units: reds.iter().map(|r| r.unit.clone()).collect(),
        one_pass: one_pass(reds),
        verdict: attribute::attribute(reds, changes),
        review: Vec::new(),
        own: Vec::new(),
        stray: stray(reds, changes),
        lint: head::of(reds),
    }
}

pub(in crate::run) fn gap(file: &str) -> String {
    format!("{file} - lines no test reaches: 3\n")
}

// A first pass refused with the one row `row`.
pub(in crate::run) fn row(row: &str) -> String {
    format!("land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  {row}\n")
}

// What the lane's log under `common` holds of `event`.
pub(in crate::run) fn of(common: &Path, event: &str) -> Vec<Value> {
    let own = |x: &Value| x["event"] == event;
    log::read(common)
        .iter()
        .filter(|x| own(x))
        .cloned()
        .collect()
}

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

// 461 T156: a red only in a file the fix-up added is its own; one a change of the batch holds too is that change's.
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

// 461 T168: a first-pass row naming a file of the fix-up's delta is the fix-up's whether or not a change holds the file too; one
// naming only a change's file is not.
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
