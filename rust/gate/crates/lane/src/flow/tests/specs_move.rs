// AN ORDINARY DAY'S WORK DONE AFTER `specs/` HAS MOVED, the move made by its own command and put in force by `make specs-move PUT=1`: T01 is
// handed in and promoted, a change of before the move is ejected from `develop` without the move with it, and the move is undone and work
// goes on in the old place. Between them the put is refused at every moment that is not quiet.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_gate_land_carry::eject_revert::{eject, Ejected, Ejection};
use l7r_gate_task_add::task_add::task_move::layout;

use super::repair::held_as;
use super::{handed, World, DEVELOP, FEATURE, STAGING, WORK};

// The types of the flow's two tasks, whose lines no sign fits.
const TYPES: &str = "900 T01\tHook\n900 T02\tHook\n";

const NEW: &str = "specs/open/features/900-flow";

// `make specs-move <words>` in the tree `at`, and its commit.
fn made(at: &Path, words: &[&str]) {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let said = layout::cli(&words, at);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    git(at, &["commit", "-qm", "specs moved"]);
}

// `make specs-move QUIET=1` or `PUT=1` in the tree `at`.
fn asked(at: &Path, verb: &str) -> Reply {
    let words = ["specs-move".to_owned(), verb.to_owned()];
    crate::lane::cli(&words, at, Path::new("/no/such/l7r-gate"), &|_| None)
}

// The move made in the tree `at`.
fn moved(w: &World, at: &Path) {
    let types = w.common.join("types.tsv");
    std::fs::write(&types, TYPES).unwrap();
    made(at, &["--types", &types.to_string_lossy()]);
}

// A tree of its own at `staging`'s tip, for the move.
fn tree(w: &World) -> PathBuf {
    let at = w.root.parent().unwrap().join("move");
    if !at.exists() {
        let to = at.to_string_lossy().into_owned();
        git(
            &w.root,
            &["worktree", "add", "-q", "--detach", &to, STAGING],
        );
    }
    git(&at, &["checkout", "-q", "--detach", STAGING]);
    at
}

// `file` committed on both branches.
fn on_both(w: &World, file: &str, text: &str) -> String {
    let at = tree(w);
    put(&at, file, text);
    git(&at, &["add", "-A"]);
    git(&at, &["commit", "-qm", file]);
    let tip = git(&at, &["rev-parse", "HEAD"]);
    for branch in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", branch, &tip]);
    }
    tip
}

// What `rev` holds under `specs/`.
fn specs(w: &World, rev: &str) -> String {
    git(&w.root, &["ls-tree", "-r", "--name-only", rev, "specs/"])
}

#[test]
fn a_day_s_work_goes_on_after_the_move_and_after_its_undoing() {
    let w = World::new("flow-specs-move");
    let old = on_both(&w, "notes/old.txt", "of before the move\n");
    put_in_force(&w);
    worked_after_it(&w);
    ejected_without_it(&w, old);
    put_undone(&w);
    worked_after_its_undoing(&w);
}

// The move made and put, refused before it is one and while promotion works.
fn put_in_force(w: &World) {
    let at = tree(w);
    // HEAD is no move yet
    assert!(asked(&at, "put")
        .stderr
        .contains("neither the move nor its undoing"));
    moved(w, &at);
    let quiet = asked(&at, "quiet");
    assert_eq!(quiet.code, 0, "{}{}", quiet.stdout, quiet.stderr);
    let was = w.tip(DEVELOP);
    crate::lane::tests::fake(&w.common, l7r_gate_lane_base::check_lock::LOCK);
    let busy = asked(&at, "put");
    assert!(
        busy.stderr
            .contains("promotion's runner works: make lane-stop TIER=check"),
        "{}",
        busy.stderr
    );
    assert_eq!((w.tip(DEVELOP), asked(&at, "quiet").code), (was, 1));
    let stop = ["stop", "--now", "--tier", "check"].map(str::to_owned);
    crate::lane::cli(&stop, &w.root, Path::new("/no/such/l7r-gate"), &|_| None);
    // a run list that does not read is said, and holds the move back no more than its absence does
    put(&w.common, "pool-hold.json", "not json\n");
    let after = w.common.join("l7r-specs-move/after/pool-hold.json");
    std::fs::write(after, "{}").unwrap();
    let done = asked(&at, "put");
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done.stdout.contains("were not renamed"), "{}", done.stdout);
    std::fs::remove_file(w.common.join("pool-hold.json")).unwrap();
    assert_eq!(w.tip(STAGING), w.tip(DEVELOP));
}

// T01's builder, its tree cut before the move, hands in, and the work is promoted, then validated: main has the task in its new place.
fn worked_after_it(w: &World) {
    handed(&w.hand_in());
    let waits = asked(&tree(w), "quiet");
    assert!(
        waits.stdout.contains("NO - a hand-in waits on staging"),
        "{}",
        waits.stdout
    );
    assert!(w.promote());
    let now = specs(w, DEVELOP);
    assert!(
        now.contains(&format!("{NEW}/tasks/closed/F900.T01.md")),
        "{now}"
    );
    assert!(now.contains(&format!("{NEW}/tasks/F900.T02.md")), "{now}");
    assert!(!now.contains("specs/900-flow"), "{now}");
    let landed = w.land_as(FEATURE, "T01", NEW);
    assert_eq!(landed.code, 0, "{}\n{}", landed.stdout, landed.stderr);
    let main = "refs/remotes/origin/main";
    git(&w.root, &["diff", "--quiet", main, DEVELOP]);
}

// A change of before the move is taken off develop: its file goes, and nothing of the move.
fn ejected_without_it(w: &World, old: String) {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", DEVELOP]);
    let e = Ejection {
        branch: DEVELOP.to_owned(),
        change: old,
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: w.tip(DEVELOP),
        batch: "lane-1".to_owned(),
        why: "red".to_owned(),
        units: vec!["notes/old.txt".to_owned()],
        ..Ejection::default()
    };
    let out = eject(&lane, "2026-12-25T07:00:00Z", &e).unwrap();
    assert!(matches!(out, Ejected::Reverted { .. }), "{out:?}");
    let files = git(&w.root, &["ls-tree", "-r", "--name-only", DEVELOP]);
    assert!(
        !files.contains("notes/old.txt") && files.contains(WORK),
        "{files}"
    );
    assert!(!files.contains("specs/900-flow"), "{files}");
    git(&w.root, &["update-ref", STAGING, &w.tip(DEVELOP)]);
}

// The move undone, waiting for the tree that a task holds on it.
fn put_undone(w: &World) {
    // T03, filed since the move, is no line anywhere: the undoing keeps it, so T02's hand-in closes no feature
    let third = "---\nid: F900.T03\ntitle: filed since the move\ntype: Hook\n---\n";
    on_both(w, &format!("{NEW}/tasks/F900.T03.md"), third);

    held_as(w, (FEATURE, "T02"), None);
    let at = tree(w);
    made(&at, &["--undo"]);
    let held = asked(&at, "put");
    assert!(
        held.stderr.contains("they stand on the move"),
        "{}",
        held.stderr
    );
    git(&w.tree, &["checkout", "-q", "--detach", "HEAD"]);
    let mut trees = l7r_text::builder_pool::read_all(&w.common);
    trees.retain(|t| t.tree != w.tree);
    l7r_text::builder_pool::write(&w.common, &trees).unwrap();
    let done = asked(&at, "put");
    assert_eq!(done.code, 0, "{}", done.stderr);
}

// T02 handed in and promoted in the old place, where T03, filed after the move, stands too.
fn worked_after_its_undoing(w: &World) {
    held_as(w, (FEATURE, "T02"), None);
    // the brief it logs names no review tier, which reads as `builder`: without it the tier is the flow's own, as T01's was
    std::fs::remove_file(w.common.join(l7r_text::names::POOL_LOG)).unwrap();
    put(&w.tree, "notes/two.txt", "the second task's work\n");
    let var = |name: &str| match name {
        "MSG" => "900 T02: more\n\nDecisions: none".to_owned(),
        _ => String::new(),
    };
    handed(&l7r_gate_land::hand_in_with(
        &["T02".to_owned(), FEATURE.to_owned()],
        &w.tree,
        &var,
    ));
    assert!(w.promote());
    let now = specs(w, DEVELOP);
    assert!(
        now.contains("specs/900-flow/tasks/closed/F900.T02.md")
            && now.contains("specs/900-flow/tasks/F900.T03.md")
            && !now.contains("specs/open/features"),
        "{now}"
    );
}

// Another's work on `staging` between the move and its put: refused, the way on named, and no branch moved.
#[test]
fn a_move_that_staging_went_past_is_not_put() {
    let w = World::new("flow-specs-move-late");
    let at = tree(&w);
    moved(&w, &at);
    handed(&w.hand_in());
    let tips = (w.tip(STAGING), w.tip(DEVELOP));
    let late = asked(&at, "put");
    assert_eq!(late.code, 1);
    assert!(
        late.stderr.contains("staging went on to"),
        "{}",
        late.stderr
    );
    assert_eq!((w.tip(STAGING), w.tip(DEVELOP)), tips);
}
