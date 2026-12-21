// A hand landing's own hold (461 T160) on scratch repositories: placed where none stands and lifted at the end, the runner started
// where a hand-in waited under it; a hold placed by hand left standing, and so one that replaced the landing's own; nothing held
// outside a repository or where the placing failed.

use std::cell::{Cell, RefCell};
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, repo};
use l7r_gate_core::Reply;
use l7r_gate_land_run::HandHold as _;
use l7r_lane::lane_hold::{self, Hold};

use super::super::{standing, Hand};
use super::{hand_in, placed};
use crate::log;

// A hand hold over `common` serving hand-ins where `serve`, its lines into `said`, its starts counted in `calls`.
fn hand<'a>(
    common: Option<&Path>,
    cwd: &Path,
    serve: bool,
    start: &'a dyn Fn() -> Reply,
    say: &'a dyn Fn(&str),
) -> Hand<'a> {
    Hand {
        common: common.map(Path::to_path_buf),
        cwd: cwd.to_path_buf(),
        serve,
        start,
        wait_s: 0.0,
        say,
        placed: RefCell::new(None),
    }
}

// The events of the lane's log under `common`, in order.
fn events(common: &Path) -> Vec<String> {
    log::read(common)
        .to_vec()
        .iter()
        .map(|v| v["event"].as_str().unwrap_or_default().to_owned())
        .collect()
}

// Asserts LANE_HOLD_RELEASED.hand_landing_holds.
#[test]
fn a_hand_landing_places_the_hold_where_none_stands_and_lifts_it_starting_the_runner_where_work_waits(
) {
    let dir = repo("lane-hand-hold");
    let root = dir.path();
    let common = root.join(".git");
    let said = RefCell::new(String::new());
    let say = |l: &str| said.borrow_mut().push_str(l);
    let calls = Cell::new(0);
    let start = || {
        calls.set(calls.get() + 1);
        Reply {
            stdout: "lane: the runner started (pid 7)\n".to_owned(),
            stderr: String::new(),
            code: 0,
        }
    };
    let h = hand(Some(&common), root, true, &start, &say);
    h.place("the hand landing of 461 T12");
    let held = standing(&common).expect("placed");
    assert_eq!(held.reason, "the hand landing of 461 T12");
    assert!(held.who.starts_with("the tree "), "{}", held.who);
    assert!(
        said.borrow().starts_with("lane: held by the tree "),
        "{}",
        said.borrow()
    );
    // a hand-in made while it lands is queued under the hold; the lift releases it and starts the runner for it
    git(
        root,
        &["commit", "-q", "--allow-empty", "-m", "461 T12: one"],
    );
    let sha = git(root, &["rev-parse", "HEAD"]).trim().to_owned();
    hand_in(root, &sha);
    h.lift();
    assert_eq!(standing(&common), None);
    assert_eq!(calls.get(), 1);
    assert!(said.borrow().contains("lane: released (held "));
    assert!(said
        .borrow()
        .ends_with("lane: the runner started (pid 7)\n"));
    assert_eq!(events(&common), ["hold", "release"]);
    // lifted once: a second lift does nothing
    h.lift();
    assert_eq!(calls.get(), 1);
}

// Asserts LANE_HOLD_RELEASED.hand_landing_holds.
#[test]
fn a_hold_placed_by_hand_survives_the_hand_landing() {
    let dir = repo("lane-hand-hold-kept");
    let root = dir.path();
    let common = root.join(".git");
    let said = RefCell::new(String::new());
    let say = |l: &str| said.borrow_mut().push_str(l);
    let start = || unreachable!();
    let mine = placed(&common);
    let h = hand(Some(&common), root, true, &start, &say);
    h.place("the hand landing of 461 T12");
    h.lift();
    assert_eq!(standing(&common), Some(mine));
    assert!(log::read(&common).to_vec().is_empty());
    assert!(
        said.borrow().starts_with("lane: a hold stands already ("),
        "{}",
        said.borrow()
    );
    assert!(said.borrow().contains(
        "by the tree c: the hand landing of T101) - this hand landing leaves it standing"
    ));
}

// Asserts LANE_HOLD_RELEASED.hand_landing_holds.
#[test]
fn a_hold_that_replaced_the_landing_s_own_stands_and_one_lifted_already_is_said() {
    let dir = repo("lane-hand-hold-replaced");
    let root = dir.path();
    let common = root.join(".git");
    let said = RefCell::new(String::new());
    let say = |l: &str| said.borrow_mut().push_str(l);
    let start = || unreachable!();
    let h = hand(Some(&common), root, true, &start, &say);
    h.place("the hand landing of 461 T12");
    let other = Hold {
        utc: "2026-11-28T19:30:00Z".to_owned(),
        reason: "the session holds it on purpose".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    };
    lane_hold::write(&common, &other).unwrap();
    h.lift();
    assert_eq!(standing(&common), Some(other));
    assert!(said
        .borrow()
        .contains("lane: the hold this hand landing placed was replaced ("));
    // placed, then lifted by hand while the landing ran
    let h = hand(Some(&common), root, true, &start, &say);
    lane_hold::remove(&common).unwrap();
    h.place("the hand landing of 461 T13");
    lane_hold::remove(&common).unwrap();
    h.lift();
    assert!(said
        .borrow()
        .ends_with("lane: the hold this hand landing placed was lifted already\n"));
}

// Asserts LANE_HOLD_RELEASED.hand_landing_holds.
#[test]
fn nothing_is_held_outside_a_repository_or_where_the_placing_failed() {
    let dir = repo("lane-hand-hold-none");
    let root = dir.path();
    let common = root.join(".git");
    let said = RefCell::new(String::new());
    let say = |l: &str| said.borrow_mut().push_str(l);
    let start = || unreachable!();
    let nowhere = hand(None, root, true, &start, &say);
    nowhere.place("the hand landing of 461 T12");
    nowhere.lift();
    assert_eq!(said.borrow().as_str(), "");
    // a reason of one word is refused by the hold's own floor: nothing placed, nothing lifted
    let thin = hand(Some(&common), root, true, &start, &say);
    thin.place("x");
    thin.lift();
    assert_eq!(standing(&common), None);
    assert!(said.borrow().starts_with("lane: a hold states why"));
}

// `make land-stop`'s lift (461 T186): the hold a hand landing of this tree placed is released, starting the runner where work waits;
// a hold of another reason or another tree stands, said; nothing standing, or no repository, says nothing.
// Asserts LANE_HOLD_RELEASED.hand_landing_holds.
#[test]
fn a_stopped_hand_landing_s_hold_is_lifted_and_no_other() {
    let dir = repo("lane-hand-hold-stopped");
    let root = dir.path();
    let common = root.join(".git");
    let said = RefCell::new(String::new());
    let say = |l: &str| said.borrow_mut().push_str(l);
    let calls = Cell::new(0);
    let start = || {
        calls.set(calls.get() + 1);
        Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 0,
        }
    };
    // the landing that placed it is gone: a fresh hand, as land-stop's own process makes, lifts it
    hand(Some(&common), root, true, &start, &say).place("the hand landing of 461 T12");
    git(
        root,
        &["commit", "-q", "--allow-empty", "-m", "461 T12: one"],
    );
    let sha = git(root, &["rev-parse", "HEAD"]).trim().to_owned();
    hand_in(root, &sha);
    let h = hand(Some(&common), root, true, &start, &say);
    said.borrow_mut().clear();
    h.lift_stopped();
    assert_eq!(standing(&common), None);
    assert_eq!(calls.get(), 1);
    assert!(
        said.borrow().starts_with("lane: released (held "),
        "{}",
        said.borrow()
    );
    // nothing standing: nothing said
    said.borrow_mut().clear();
    h.lift_stopped();
    assert_eq!(said.borrow().as_str(), "");
    // a hold placed by hand, or a hand landing's of another tree, stands
    for (reason, who) in [
        (
            "the session holds it on purpose",
            "the coordinator".to_owned(),
        ),
        (
            "the hand landing of 461 T13",
            "the tree elsewhere".to_owned(),
        ),
    ] {
        let other = Hold {
            utc: "2026-11-28T19:30:00Z".to_owned(),
            reason: reason.to_owned(),
            who,
            wind_down: false,
        };
        lane_hold::write(&common, &other).unwrap();
        h.lift_stopped();
        assert_eq!(standing(&common), Some(other));
    }
    assert!(said
        .borrow()
        .contains("is no stopped landing's of this tree - it stands"));
    hand(None, root, true, &start, &say).lift_stopped();
    assert_eq!(calls.get(), 1);
}

// RED FIRST (468 T143): the hand-in's seam answers a repair moot as `make repair-moot R= REASON=` answers it, over the clone's
// common directory - an entry the lane does not hold refused by name - and outside a repository says so.
#[test]
fn the_seam_s_moot_is_make_repair_moot_s_and_outside_a_repository_an_error() {
    let dir = repo("lane-hand-moot");
    let root = dir.path();
    let start = || Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: 0,
    };
    let say = |_: &str| {};
    let h = hand(Some(&root.join(".git")), root, true, &start, &say);
    let said = h.moot("r404", "already built - fixed elsewhere");
    assert_eq!(said.code, 1, "{said:?}");
    assert!(
        said.stderr
            .contains("repair-moot: no repair entry r404 in "),
        "{}",
        said.stderr
    );
    let none = hand(None, root, true, &start, &say).moot("r404", "already built - x y");
    assert_eq!(none.code, 1);
    assert!(
        none.stderr.contains("is in no git repository"),
        "{}",
        none.stderr
    );
}
