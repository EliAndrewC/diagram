// A tooling fix's task is being worked where a builder's tree holds it or it is prioritized, its box open; and the ticks it still holds
// then.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool::{self, Tree};

use super::{concerns, uncited, worked, Fix, Named};
use crate::pool_hold::run;

const ROWS: &str = "{\"trigger\": \"ask:t92-row\", \"fix\": \"open\", \"tooling_fix\": \"x\"}\n";

fn fix(root: &Path) -> Fix<'_> {
    Fix {
        root,
        home: "490",
        rows: ROWS,
        trigger: "ask:t92-row",
    }
}

fn tasks(root: &Path, feature: &str, text: &str) {
    let d = root.join("specs/open/features").join(feature);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("tasks.md"), text).unwrap();
}

// 490, the ruling's feature, and 495, whose T21 cites the ruling.
fn world() -> TempDir {
    let dir = TempDir::new("fix-task");
    tasks(
        dir.path(),
        "490-x",
        "- [ ] T92 ruled\n- [ ] T93 a part of the fix (ask:t92-row)\n- [ ] T94 plain\n",
    );
    tasks(
        dir.path(),
        "495-y",
        "- [ ] T21 the fix (ask:t92-row)\n- [ ] T22 plain\n",
    );
    dir
}

// The pool's one builder tree holding `held` of `feature`.
fn builder(root: &Path, feature: &str, held: &str) {
    let tree = Tree {
        tree: PathBuf::from("/nonexistent/b1"),
        feature: feature.to_owned(),
        tasks: vec![held.to_owned()],
        since: String::new(),
    };
    builder_pool::write(root, &[tree]).unwrap();
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_is_worked_where_a_builder_holds_its_open_task() {
    let dir = world();
    let root = dir.path();
    let is = |pending: Option<&Named>| worked(fix(root), root, pending);
    assert!(!is(None));
    builder(root, "495", "T22");
    assert!(!is(None));
    // T22 cites nothing: the pending row names it
    let on = |f: &str, t: &str| (f.to_owned(), t.to_owned());
    assert!(is(Some(&on("495-y", "T022"))));
    assert!(!is(Some(&on("495", "T21"))));
    builder(root, "495", "T21");
    assert!(is(None));
    // held by a tree of another feature's
    builder(root, "490", "495:T21");
    assert!(is(None));
    // its box ticked, the fix still open: worked no more
    tasks(root, "495-y", "- [x] T21 the fix (ask:t92-row)\n");
    assert!(!is(None));
    // a feature this tree lacks
    builder(root, "777", "T21");
    assert!(!is(None));
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_is_worked_where_its_open_task_is_prioritized_and_not_where_it_is_only_listed() {
    let dir = world();
    let root = dir.path();
    let is = || worked(fix(root), root, None);
    let first = ["495 T21".to_owned()];
    run::write_priority(root, &first, "now").unwrap();
    assert!(is());
    run::write_priority(root, &[], "now").unwrap();
    assert!(!is());
    // on the run list alone: no builder, and behind whatever else it lists
    let listed = [("495 T21".to_owned(), None)];
    run::set(root, &listed, ("r", "now"), (false, 0, 0)).unwrap();
    assert!(!is());
    let block = [("495 T21".to_owned(), 0)];
    run::prioritize(root, &block, &BTreeMap::new()).unwrap();
    assert!(is());
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn the_ruling_s_task_and_the_fix_s_own_stay_held() {
    let dir = world();
    let held = |t: &str| concerns(fix(dir.path()), &["T1".to_owned(), t.to_owned()]);
    assert!(held("T092"));
    assert!(held("T93"));
    assert!(!held("T94"));
}

// Catches a fix whose filed task words the trigger without its `ask:` form, which no one is then told of.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_no_open_task_cites_names_the_citation_missing() {
    let dir = world();
    let root = dir.path();
    // cited in its own feature and in another's
    assert_eq!(uncited(fix(root), None), None);
    tasks(root, "490-x", "- [ ] T92 ruled\n");
    assert_eq!(uncited(fix(root), None), None);
    // its one citing task ticked, and an open one that words the trigger another way
    let near = "- [x] T21 the fix (ask:t92-row)\n- [ ] T22 the fix of ask t92-row\n";
    tasks(root, "495-y", near);
    let missing = Some("(ask:t92-row)".to_owned());
    assert_eq!(uncited(fix(root), None), missing);
    // a pending row's task needs no citation while its box is open
    let on = |t: &str| ("495-y".to_owned(), t.to_owned());
    assert_eq!(uncited(fix(root), Some(&on("T022"))), None);
    assert_eq!(uncited(fix(root), Some(&on("T21"))), missing);
    // cited by a standalone task alone
    let alone = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&alone).unwrap();
    let text = "---\nid: S7\ntitle: the fix (ask:t92-row)\ntype: Lane\n---\n\ntext\n";
    std::fs::write(alone.join("S7.md"), text).unwrap();
    assert_eq!(uncited(fix(root), None), None);
    // a trigger no line can cite
    let hour = Fix {
        trigger: "hour:490@2",
        ..fix(root)
    };
    assert_eq!(uncited(hour, None), None);
}

// Catches a fix read as worked by no one where its task became a standalone one, whose home no list of the features holds.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_whose_task_became_a_standalone_one_is_worked_where_a_builder_holds_it() {
    let dir = world();
    let root = dir.path();
    let alone = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&alone).unwrap();
    let text = "---\nid: S7\ntitle: the fix\ntype: Lane\n---\n\ntext\n";
    std::fs::write(alone.join("S7.md"), text).unwrap();
    let map = root.join(l7r_records::features::moved::MAP);
    std::fs::write(map, "495 T30\tS7\t2026-12-25\n").unwrap();
    let pending = ("495".to_owned(), "T30".to_owned());
    assert!(!worked(fix(root), root, Some(&pending)));
    builder(root, "standalone", "S7");
    assert!(worked(fix(root), root, Some(&pending)));
}
