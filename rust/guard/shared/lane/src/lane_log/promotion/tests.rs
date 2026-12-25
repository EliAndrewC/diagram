// A builder whose held repair the promotion waits for is told apart from an ordinary builder, and from one with an `integrate` repair that
// holds nothing up.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Tree};
use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::awaited;
use crate::lane_log::write::{path, repairs_path};

const CHANGE: &str = "cd9d5727f486198c3b6c70fb60aacc3d06a271b0";
const SINCE: &str = "2026-12-19T01:56:45Z";

// `git -C <root> <args>`'s trimmed stdout, the repository held in memory (`testkit::git`).
fn git(root: &Path, args: &[&str]) -> String {
    if args.first() == Some(&"init") {
        assert!(l7r_base::testkit::git::run(&root.to_string_lossy(), args).ok());
        return String::new();
    }
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let said = l7r_base::tool::ask(root, "git", &[&who[..], args].concat(), "");
    assert!(said.ok(), "{args:?}: {}", said.err);
    said.out.trim().to_owned()
}

fn write(file: &Path, lines: &[Value]) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let text: String = lines.iter().fold(String::new(), |mut folded, l| {
        let _ = writeln!(folded, "{l}");
        folded
    });
    std::fs::write(file, text).unwrap();
}

// A repository, `develop` at its one commit, whose pool tree `b8` is held since [`SINCE`] by a task, its brief naming `repair`.
struct World {
    _dir: TempDir,
    common: PathBuf,
    tree: PathBuf,
    develop: String,
}

fn world(tag: &str, repair: Option<&str>) -> World {
    let dir = TempDir::new(tag);
    let root = dir.path();
    git(root, &["init", "-q"]);
    git(root, &["commit", "-q", "--allow-empty", "-m", "base"]);
    let develop = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &develop]);
    let w = World {
        common: root.join(".git"),
        tree: root.join("b8"),
        develop,
        _dir: dir,
    };
    hold(&w, &["T99"]);
    pool(&w, &[brief(&w, SINCE, repair)]);
    w
}

fn hold(w: &World, tasks: &[&str]) {
    let held = Tree {
        tree: w.tree.clone(),
        feature: "489".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: SINCE.to_owned(),
    };
    builder_pool::write(&w.common, &[held]).unwrap();
}

fn pool(w: &World, lines: &[Value]) {
    write(&w.common.join(l7r_base::names::POOL_LOG), lines);
}

fn brief(w: &World, utc: &str, repair: Option<&str>) -> Value {
    let mut l =
        json!({"utc": utc, "event": "brief", "tree": w.tree, "detail": "489 T99", "kind": "fix"});
    if let Some(r) = repair {
        l["repair"] = json!(r);
    }
    l
}

fn filed(w: &World, repair: &str, kind: &str, why: &str) {
    let e =
        json!({"utc": SINCE, "repair": repair, "kind": kind, "why": why, "batch": "check-3196"});
    write(&repairs_path(&w.common), &[e]);
}

// The tier's `waits` line on `repair`, `develop` to be cut to `cut`.
fn waits(repair: &str, cut: &str) -> Value {
    json!({"utc": "2026-12-19T02:07:06Z", "event": "waits", "tier": "check", "change": CHANGE, "repair": repair, "cut": cut})
}

// Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
#[test]
fn the_repair_of_a_red_develop_is_awaited_while_its_tree_is_held() {
    let w = world("awaited-develop", Some("r622"));
    filed(&w, "r622", "integrate", "develop");
    assert_eq!(awaited(&w.common, &w.tree).as_deref(), Some("r622"));
    // another tree holds nothing promotion waits for
    assert_eq!(awaited(&w.common, &w.common.join("b1")), None);
    // answered moot, develop's red waits for no builder
    let moot =
        json!({"utc": SINCE, "event": "moot", "repair_of": "r622", "moot": "a later green run"});
    pool(&w, &[brief(&w, SINCE, Some("r622")), moot]);
    assert_eq!(awaited(&w.common, &w.tree), None);
    // the mark ends with the hold
    pool(&w, &[brief(&w, SINCE, Some("r622"))]);
    assert!(awaited(&w.common, &w.tree).is_some());
    hold(&w, &[]);
    assert_eq!(awaited(&w.common, &w.tree), None);
}

// Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
#[test]
fn the_repair_of_an_ejected_change_is_awaited_while_a_hand_in_waits_for_it() {
    let w = world("awaited-ejected", Some("r634"));
    filed(&w, "r634", "fix", "red");
    let lane = |lines: &[Value]| write(&path(&w.common), lines);
    // ejected, and nothing on `staging` built on it: promotion goes on
    lane(&[json!({"utc": SINCE, "event": "eject", "change": "e01cbedf49", "repair": "r634"})]);
    assert_eq!(awaited(&w.common, &w.tree), None);
    lane(&[waits("r634", &w.develop)]);
    assert_eq!(awaited(&w.common, &w.tree).as_deref(), Some("r634"));
    // the wait is another repair's
    lane(&[waits("r633", &w.develop)]);
    assert_eq!(awaited(&w.common, &w.tree), None);
    // the hand-in taken by a snapshot since: it waits no more
    let took = json!({"utc": SINCE, "event": "snapshot", "tier": "check", "changes": [CHANGE]});
    lane(&[waits("r634", &w.develop), took]);
    assert_eq!(awaited(&w.common, &w.tree), None);
    // `develop` not yet at the cut: the tier still promotes what stands short of it
    let root = w.common.parent().unwrap();
    git(root, &["commit", "-q", "--allow-empty", "-m", "ahead"]);
    let ahead = git(root, &["rev-parse", "HEAD"]);
    lane(&[waits("r634", &ahead)]);
    assert_eq!(awaited(&w.common, &w.tree), None);
}

// A red snapshot no ejection clears holds `develop` whatever its repair's `why` (a red merge of main, the hand-ins' red behind one, a
// revert that cannot be made, a fix on top), until `develop` moves to a whole snapshot.
// Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
#[test]
fn the_repair_of_a_red_snapshot_is_awaited_until_develop_moves() {
    let w = world("awaited-red", Some("r570"));
    let lane = |lines: &[Value]| write(&path(&w.common), lines);
    let is = || awaited(&w.common, &w.tree).is_some();
    let owed = |why: &str| json!({"utc": SINCE, "event": "owed", "id": "check-2897", "why": why, "repair": "r570"});
    let moved = json!({"utc": SINCE, "event": "moved", "id": "check-2900"});
    for why in ["main", "hand-ins", "revert", "on-top"] {
        filed(&w, "r570", "integrate", why);
        // no red snapshot names it: a landing batch's repair, which holds no promotion
        lane(&[]);
        assert!(!is(), "{why}");
        lane(&[owed("check-red")]);
        assert!(is(), "{why}");
        // a green prefix moves `develop` part of the way, the red still ahead of it
        let part = json!({"utc": SINCE, "event": "moved", "id": "check-2898", "prefix": 1});
        lane(&[owed("check-red"), part]);
        assert!(is(), "{why}");
        lane(&[owed("check-red"), moved.clone()]);
        assert!(!is(), "{why}");
        lane(&[moved.clone(), owed("check-red")]);
        assert!(is(), "{why}");
    }
    // main's conflict, the same `why` as a red merge: its line is the taking's own
    filed(&w, "r570", "integrate", "main");
    lane(&[owed("main")]);
    assert!(!is());
    // a later red merge of the same red, its line naming this repair as the first
    let mut dup = owed("check-red");
    dup["repair"] = json!("r571");
    dup["duplicate_of"] = json!("r570");
    lane(&[dup]);
    assert!(is());
    // an ejected change's repair: the snapshot runs on without the change
    filed(&w, "r570", "fix", "red");
    lane(&[owed("check-red")]);
    assert!(!is());
    // answered moot
    filed(&w, "r570", "integrate", "revert");
    assert!(is());
    let moot = json!({"utc": SINCE, "event": "moot", "repair_of": "r570", "moot": "settled"});
    pool(&w, &[brief(&w, SINCE, Some("r570")), moot]);
    assert!(!is());
}

// Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
#[test]
fn an_ordinary_builder_and_an_integrate_repair_are_not_awaited() {
    // an ordinary task, a red develop and a wait standing beside it
    let w = world("awaited-ordinary", None);
    filed(&w, "r634", "integrate", "develop");
    write(&path(&w.common), &[waits("r634", &w.develop)]);
    assert_eq!(awaited(&w.common, &w.tree), None);
    // main's conflict: promotion goes on without main's change
    let w = world("awaited-main", Some("r635"));
    filed(&w, "r635", "integrate", "main");
    assert_eq!(awaited(&w.common, &w.tree), None);
    // the tree's brief is an earlier hold's
    let w = world("awaited-earlier", Some("r622"));
    filed(&w, "r622", "integrate", "develop");
    pool(&w, &[brief(&w, "2026-12-18T15:31:24Z", Some("r622"))]);
    assert_eq!(awaited(&w.common, &w.tree), None);
    // a later brief of the hold names no repair
    let later = brief(&w, "2026-12-19T03:00:00Z", None);
    pool(&w, &[brief(&w, SINCE, Some("r622")), later]);
    assert_eq!(awaited(&w.common, &w.tree), None);
}

// The newest wait stands until a snapshot since has taken its dependent; an older wait never stands in its place.
// Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
#[test]
fn the_newest_wait_stands_until_a_later_snapshot_takes_its_dependent() {
    use super::{standing, WAITS};
    let wait = |c: &str| json!({"event": WAITS, "change": c});
    let snapshot = |c: &[&str]| json!({"event": "snapshot", "changes": c});
    let of = |newest: &[Value]| standing(newest.iter()).map(|l| l["change"].clone());
    let run = json!({"event": "run"});
    assert_eq!(of(&[run.clone(), snapshot(&["a"])]), None);
    let older = snapshot(&["b"]);
    let still = [run, snapshot(&["a"]), wait("b"), older, wait("c")];
    assert_eq!(of(&still), Some(json!("b")));
    assert_eq!(of(&[snapshot(&["a", "b"]), wait("b"), wait("c")]), None);
}

// The commit of main whose conflict a repair takes, while the lane forms no batch until that repair is built.
const MAIN: &str = "5ae3ba203679ea7d545dab5b67f14ccc0f48725c";

fn declines(why: &str) -> Value {
    json!({"utc": "2026-12-20T01:43:06Z", "event": "declines", "why": why, "at": 1.0})
}

fn in_flight(main: &str) -> Value {
    declines(&format!("a taking of origin/main {main} is in flight: develop e7fe8a002e does not hold it and does not merge clean with it"))
}

// Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
#[test]
fn the_repair_of_main_s_conflict_is_awaited_while_the_lane_declines_for_that_main() {
    let w = world("awaited-validation", Some("r653"));
    filed(&w, "r653", "integrate", "main");
    let took = json!({"utc": SINCE, "event": "take-main", "main": MAIN, "conflict": ["carry.rs"], "repair": "r653"});
    let lane = |more: &[Value]| {
        write(
            &path(&w.common),
            &[std::slice::from_ref(&took), more].concat(),
        );
    };
    let is = || awaited(&w.common, &w.tree).is_some();
    let batch = json!({"utc": SINCE, "event": "batch", "batch": "lane-630"});
    let cleared = json!({"utc": SINCE, "event": "declines", "cleared": true});
    // the lane declines nothing: promotion and validation go on without main's change
    lane(&[]);
    assert!(!is());
    lane(&[in_flight("5ae3ba2036")]);
    assert_eq!(awaited(&w.common, &w.tree).as_deref(), Some("r653"));
    // a batch formed since, the decline ended, a decline for another state, for another tip of main, or naming none
    for since in [
        batch.clone(),
        cleared,
        declines("the lane's tree is held"),
        in_flight("c08b459c9a"),
        in_flight("-"),
    ] {
        lane(&[in_flight("5ae3ba2036"), since.clone()]);
        assert!(!is(), "{since}");
    }
    lane(&[batch, in_flight("5ae3ba2036")]);
    assert!(is());
    // validation switched off: nothing waits on the taking, whatever the last decline said
    let root = w.common.parent().unwrap();
    let record = root.join("docs/settings/switches.json");
    write(&record, &[json!({"validation": {"state": "off"}})]);
    assert!(!is());
}

// The lane's own entry for a conflict between `develop` and main names its main itself, no `take-main` line naming the repair.
// Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
#[test]
fn the_lane_s_own_entry_for_main_s_conflict_is_awaited_by_the_main_it_names() {
    let w = world("awaited-unmerged", Some("r578"));
    let entry = |kind: &str| json!({"utc": SINCE, "repair": "r578", "kind": kind, "why": "main", "batch": "stalled", "main": MAIN});
    write(&repairs_path(&w.common), &[entry("integrate")]);
    let unmerged = declines("develop e7fe8a002e does not merge clean with origin/main 5ae3ba2036: its integrate entry waits until either tip moves (464 T11)");
    for why in [unmerged, in_flight("5ae3ba2036")] {
        write(&path(&w.common), &[why]);
        assert_eq!(awaited(&w.common, &w.tree).as_deref(), Some("r578"));
    }
    // a repair of another kind takes no main
    write(&repairs_path(&w.common), &[entry("fix")]);
    assert_eq!(awaited(&w.common, &w.tree), None);
}

// A batch holds its changes while it waits for its fix-up, so that builder's tree is awaited until the batch takes the fix-up or ends.
// Asserts COMPILER_PLACES_SHARED.awaited_is_critical.
#[test]
fn a_batch_s_fix_up_is_awaited_until_the_batch_takes_it_or_ends() {
    let w = world("awaited-fixup", Some("r662"));
    let entry = json!({"utc": SINCE, "repair": "r662", "kind": "fixup", "why": "fixup", "batch": "lane-626"});
    write(&repairs_path(&w.common), &[entry]);
    let ev = |event: &str, batch: &str| json!({"utc": SINCE, "event": event, "batch": batch, "repair": "r662"});
    let lane = |lines: &[Value]| write(&path(&w.common), lines);
    let is = || awaited(&w.common, &w.tree).is_some();
    lane(&[ev("batch", "lane-626")]);
    assert!(!is(), "no fix-up asked");
    let asked = [ev("batch", "lane-626"), ev("fixup", "lane-626")];
    lane(&asked);
    assert_eq!(awaited(&w.common, &w.tree).as_deref(), Some("r662"));
    for (event, batch, want) in [
        ("owed", "lane-626", true),
        // another batch's end is not this one's
        ("landed", "lane-625", true),
        ("taken", "lane-626", false),
        ("landed", "lane-626", false),
        ("stop", "lane-626", false),
    ] {
        lane(&[&asked[..], &[ev(event, batch)]].concat());
        assert_eq!(is(), want, "{event} {batch}");
    }
    // asked again once its first commit was taken
    lane(
        &[
            &asked[..],
            &[ev("taken", "lane-626"), ev("fixup", "lane-626")],
        ]
        .concat(),
    );
    assert!(is());
    // the fix-up the batch asks is another repair's
    let mut other = ev("fixup", "lane-626");
    other["repair"] = json!("r663");
    lane(&[other]);
    assert!(!is());
    // validation switched off: the batch takes nothing
    lane(&asked);
    let record = w
        .common
        .parent()
        .unwrap()
        .join("docs/settings/switches.json");
    write(&record, &[json!({"validation": {"state": "off"}})]);
    assert!(!is());
}

#[test]
fn the_red_lints_of_a_held_repair_are_its_units_crates_and_an_ordinary_tree_has_none() {
    let w = world("red-lints", Some("r662"));
    let units = [
        "rust/a lint",
        "rust/b/src/x.rs cover-run",
        "rust/c rust/d lint",
        "rust/e format",
    ];
    let entry = json!({"utc": SINCE, "repair": "r662", "kind": "fixup", "batch": "lane-626", "units": units});
    write(&repairs_path(&w.common), &[entry]);
    let of = |tree: &Path| super::red_lints(&w.common, tree);
    assert_eq!(of(&w.tree), ["rust/a", "rust/c", "rust/d"]);
    assert!(of(&w.common.join("b1")).is_empty());
}
