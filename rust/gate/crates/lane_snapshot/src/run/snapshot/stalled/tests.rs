// A taking of main stalled past the bound, on a bare directory's logs: no git answers there, so a repair naming both tips stays
// open, as one `develop` does not hold yet does.

use l7r_base::tempdir::TempDir;

use super::*;
use crate::run::bare::{lane, lane_at, of, strings};

const D: &str = "0123456789abcdef";
const MAIN: &str = "fedcba9876543210";
const PAST: f64 = declines::OWED_S + 1.0;

// The step past the bound, as the log stands, the merge's conflict on `a.txt`.
fn past(l: &Lane) {
    let files = || "tree\na.txt\n".to_owned();
    stalled(l, &log::read(l.common), (D, MAIN), PAST, &files).unwrap();
}

// An integrate repair of batch `batch`, filed.
fn filed(common: &Path, batch: &str) -> String {
    let entry = repairs::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: batch.to_owned(),
        why: "main".to_owned(),
        units: strings(&["a.txt (both sides)"]),
        attempt: "git merge of origin/main into staging, aborted".to_owned(),
    };
    repairs::file_with(common, "2026-12-13T11:33:00Z", &entry, &[]).unwrap()
}

// The tier's taking of main `main` stopped in conflict, its repair `r`.
fn took(l: &Lane, main: &str, r: &str) {
    let fields = json!({"main": main, "conflict": ["a.txt"], "repair": r});
    l.append("take-main", &fields).unwrap();
}

// The pool's trees: one holding repair `id` under `main`, or none.
fn pool(common: &Path, id: Option<&str>) {
    let tree = |id: &str| l7r_base::builder_pool::Tree {
        tree: common.join("b9"),
        feature: "main".to_owned(),
        tasks: strings(&[id]),
        since: "2026-12-13T11:40:00Z".to_owned(),
    };
    let trees: Vec<_> = id.map(tree).into_iter().collect();
    l7r_base::builder_pool::write(common, &trees).unwrap();
}

// The bound: under it, or with no decline standing, the step reads and writes nothing more; at it the entry is filed.
// Asserts LANE_CARRIED_PAST_A_STICK.stalled_main_owned.
#[test]
fn a_taking_is_stalled_once_its_decline_has_stood_the_bound() {
    let dir = TempDir::new("lane-stalled-bound");
    let now = || 1000.0 + declines::OWED_S;
    let l = lane_at(dir.path(), &now);
    step(&l, dir.path(), D, "why").unwrap();
    assert!(repairs::read(dir.path()).is_empty());
    let fields = json!({"why": "why", "at": 1000.0});
    l.append(declines::EVENT, &fields).unwrap();
    let lines = log::read(dir.path());
    assert_eq!(stood(&lines, "why", now() - 1.0), None);
    assert_eq!(stood(&lines, "why", now()), Some(declines::OWED_S));
    step(&l, dir.path(), D, "why").unwrap();
    assert_eq!(repairs::read(dir.path()).len(), 1);
}

// No repair naming the taking: one entry filed and said, once; said again for a new unheld spell; answered moot, never filed again.
// Asserts LANE_CARRIED_PAST_A_STICK.stalled_main_owned.
#[test]
fn a_stalled_taking_no_repair_names_files_one_said_once_a_spell_and_never_filed_again() {
    let dir = TempDir::new("lane-stalled-file");
    let common = dir.path();
    let l = lane(common);
    past(&l);
    let entries = repairs::read(common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    let e = &entries[0];
    assert_eq!(
        (&e["kind"], &e["why"]),
        (&json!("integrate"), &json!("main"))
    );
    assert_eq!((&e["snapshot"], &e["main"]), (&json!(D), &json!(MAIN)));
    assert_eq!(e["units"], json!(["a.txt"]));
    let owed = of(common, "owed");
    let line = owed[0]["line"].as_str().unwrap();
    assert!(line.contains("filed as integrate repair r1"), "{line}");
    assert_eq!(open(common).len(), 1);
    past(&l);
    assert_eq!(
        (repairs::read(common).len(), of(common, "owed").len()),
        (1, 1)
    );
    // a builder holds it: one held line, nothing said
    pool(common, Some("r1"));
    past(&l);
    past(&l);
    assert_eq!((of(common, HELD).len(), of(common, "owed").len()), (1, 1));
    // released, the repair still open: said again, once
    pool(common, None);
    past(&l);
    past(&l);
    assert_eq!(of(common, "owed").len(), 2);
    let moot = json!({"utc": "2026-12-13T13:00:00Z", "event": "moot", "repair_of": "r1", "moot": "the GM's word"});
    std::fs::write(common.join(l7r_base::names::POOL_LOG), format!("{moot}\n")).unwrap();
    assert!(open(common).is_empty());
    past(&l);
    assert_eq!(
        (repairs::read(common).len(), of(common, "owed").len()),
        (1, 2)
    );
}

// An open taking of an earlier tip, no builder on it, is said once; held, it keeps the step silent.
// Asserts LANE_CARRIED_PAST_A_STICK.stalled_main_owned.
#[test]
fn an_open_taking_is_said_once_while_no_builder_holds_it_and_files_nothing_beside_it() {
    for held in [false, true] {
        let dir = TempDir::new("lane-stalled-open");
        let common = dir.path();
        let l = lane(common);
        let r = filed(common, "main-0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a");
        took(&l, "0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a", &r);
        pool(common, held.then_some(r.as_str()));
        past(&l);
        past(&l);
        assert_eq!(repairs::read(common).len(), 1);
        let owed = of(common, "owed");
        assert_eq!(owed.len(), usize::from(!held), "{owed:?}");
        let said = format!("naming it, {r}, no builder holds");
        assert!(owed
            .iter()
            .all(|x| x["line"].as_str().unwrap().contains(&said)));
    }
}

// The taking's own conflict repair answered on `staging`: nothing filed beside it, named once.
// Asserts LANE_CARRIED_PAST_A_STICK.stalled_main_owned.
#[test]
fn a_taking_whose_conflict_repair_was_answered_files_no_second_and_names_it_once() {
    let dir = TempDir::new("lane-stalled-answered");
    let common = dir.path();
    let l = lane(common);
    took(&l, MAIN, "r577");
    past(&l);
    past(&l);
    assert!(repairs::read(common).is_empty());
    let owed = of(common, "owed");
    assert_eq!(owed.len(), 1);
    assert_eq!(
        (&owed[0]["why"], &owed[0]["repair"]),
        (&json!(OWED), &json!("r577"))
    );
    let line = owed[0]["line"].as_str().unwrap();
    assert!(line.contains("its conflict repair r577 answered"), "{line}");
}
