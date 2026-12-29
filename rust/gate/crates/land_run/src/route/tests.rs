// The one route on the landing's scratch clone: refused outside the lane's tree naming the route, the lane's own tree let through
// unrecorded, the escape recorded with its reason and refused without one; and `main` refusing before the landing.

use std::path::{Path, PathBuf};

use karo_text::builder_pool::{write, Tree, COORDINATOR, LANE};
use karo_text::env::Rooted;

use super::super::tests::{fx, has, NOTE};
use super::{rule, HandHold as _, Route, ESCAPE, GUARD};

// The registry of `root`'s repository holding `tree` as the lane's, its other entries kept - the coordinator's tree the fixture
// registers, so the world keeps the shape of the develop branch layout.
pub(in super::super) fn adopt(root: &Path, tree: &Path) {
    let lane = Tree {
        tree: tree.to_path_buf(),
        feature: String::new(),
        tasks: vec![LANE.to_owned()],
        since: "2026-11-28T00:00:00Z".to_owned(),
    };
    let mut trees = karo_text::builder_pool::read_all(&root.join(".git"));
    trees.retain(|t| !t.lane());
    trees.push(lane);
    write(&root.join(".git"), &trees).unwrap();
}

// The route's guard-log entries in `logs` (one file each), in the order written, each `(event, rule, detail)`.
fn records(logs: &Path) -> Vec<(String, String, String)> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(logs)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    files.sort();
    files
        .iter()
        .filter_map(|p| {
            serde_json::from_str::<serde_json::Value>(
                &std::fs::read_to_string(p).unwrap_or_default(),
            )
            .ok()
        })
        .filter(|v| v["guard"] == GUARD)
        .map(|v| {
            let s = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
            (s("event"), s("rule"), s("detail"))
        })
        .collect()
}

// The root with its own guard log and `vars`.
fn rooted(root: &Path, logs: &Path, vars: &[(&str, &str)]) -> Rooted {
    let mut all = vec![("GUARD_LOG_DIR", logs.to_str().unwrap())];
    all.extend_from_slice(vars);
    Rooted::with(root.to_path_buf(), &all)
}

// A refusal's text, "" where the route was not refused.
fn refusal(r: Route) -> String {
    if let Route::Refused(s) = r {
        s
    } else {
        String::new()
    }
}

fn tasks() -> Vec<String> {
    vec!["T1".to_owned(), "T2".to_owned()]
}

// Asserts LANDING_ONLY_IN_LANE.lane_tree_only.
// Asserts LANDING_ONLY_IN_LANE.firings_recorded.
#[test]
fn a_landing_outside_the_lane_s_tree_is_refused_naming_the_route() {
    let fx = fx("route-outside");
    let logs = fx.dir.join("logs");
    // no lane adopted: the adoption named
    let none = refusal(rule(&rooted(&fx.root, &logs, &[]), "461", &tasks()));
    has(&none, "a landing runs only in the landing lane's tree");
    let land = fx.root.join(".worktrees/land");
    has(
        &none,
        &format!("make builder-tree-adopt TREE={})", land.display()),
    );
    has(&none, "make lane-start");
    has(&none, "make builder-done T=<task> F=461");
    has(
        &none,
        "LAND_HERE_OK=\"<why the lane cannot>\" make land F=461 T=\"T1 T2\"",
    );
    // a lane adopted elsewhere: its tree named
    let lane: PathBuf = fx.dir.join("lane");
    std::fs::create_dir_all(&lane).unwrap();
    adopt(&fx.root, &lane);
    let other = refusal(rule(&rooted(&fx.root, &logs, &[]), "461", &tasks()));
    has(&other, &format!("its tree is {}", lane.display()));
    let rows = records(&logs);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|(e, r, d)| e == "blocked"
        && r == "outside-the-lane"
        && d.starts_with("461 T1 T2 in ")));
}

// Asserts LANDING_ONLY_IN_LANE.tree_from_registry.
// Asserts LANDING_ONLY_IN_LANE.firings_recorded.
#[test]
fn the_lane_s_own_tree_passes_unrecorded() {
    let here = fx("route-lane");
    let logs = here.dir.join("logs");
    adopt(&here.root, &here.root);
    assert_eq!(
        rule(&rooted(&here.root, &logs, &[]), "461", &tasks()),
        Route::Lane
    );
    assert_eq!(
        refusal(rule(&rooted(&here.root, &logs, &[]), "461", &tasks())),
        ""
    );
    // the lane's variables are no escape: the tree decides
    let elsewhere = fx("route-lane-vars");
    let vars = [("KARO_LANE_BATCH", "461-1"), ("KARO_LAND_ALONE", "1")];
    assert!(matches!(
        rule(&rooted(&elsewhere.root, &logs, &vars), "461", &tasks()),
        Route::Refused(_)
    ));
    assert_eq!(records(&logs).len(), 1);
}

// Asserts LANDING_ONLY_IN_LANE.escape_for_lane_failure.
// Asserts LANDING_ONLY_IN_LANE.firings_recorded.
#[test]
fn the_escape_is_recorded_with_its_reason_and_refused_without_one() {
    let fx = fx("route-escape");
    let logs = fx.dir.join("logs");
    let why = "the lane cannot carry its own fix";
    let said = rule(&rooted(&fx.root, &logs, &[(ESCAPE, why)]), "461", &tasks());
    assert_eq!(
        said,
        Route::Escaped(format!(
            "land: LAND_HERE_OK - landing outside the lane's tree, recorded: {why}"
        ))
    );
    let thin = refusal(rule(
        &rooted(&fx.root, &logs, &[(ESCAPE, "x")]),
        "461",
        &tasks(),
    ));
    has(&thin, "LAND_HERE_OK needs a REASON, not just a value");
    let rows = records(&logs);
    assert_eq!(rows[0].0, "escaped");
    assert_eq!(rows[0].1, "land-here-ok");
    let detail = &rows[0].2;
    assert!(detail.starts_with("461 T1 T2 in "));
    assert!(detail.ends_with(why));
    assert_eq!(
        (rows[1].0.as_str(), rows[1].1.as_str(), rows[1].2.as_str()),
        ("blocked", "LAND_HERE_OK-no-reason", "x")
    );
}

// Asserts LANDING_ONLY_IN_LANE.lane_tree_only.
// Asserts LANDING_ONLY_IN_LANE.escape_for_lane_failure.
#[test]
fn main_refuses_outside_the_lane_before_the_landing_and_writes_its_end() {
    let fx = fx("route-main");
    let logs = fx.dir.join("logs");
    let scripts = |_: &Path| fx.dir.join("tree/scripts");
    let args = vec!["449".to_owned(), "T1".to_owned()];
    let nothing = || {};
    let code = super::super::main(
        &args,
        &fx.root,
        NOTE,
        &scripts,
        &nothing,
        &rooted(Path::new("."), &logs, &[]),
    );
    assert_eq!(code, Ok(2));
    // nothing of the landing ran: no stub was called
    assert_eq!(fx.log(), "");
    let log = std::fs::read_to_string(fx.root.join(".git/karo-events/449-x.jsonl")).unwrap();
    assert!(log.contains("\"step\":\"end\""), "{log}");
    // the escape lets it on to the landing, whose unreadable tasks.md then raises in the first pass
    std::fs::write(fx.root.join("specs/open/features/449-x/tasks.md"), [0xff]).unwrap();
    let why = [
        (ESCAPE, "the lane is down for repair"),
        ("KARO_LAND_ALONE", "1"),
    ];
    assert!(super::super::main(
        &args,
        &fx.root,
        NOTE,
        &scripts,
        &nothing,
        &rooted(Path::new("."), &logs, &why)
    )
    .is_err());
}

// A hold that records what the landing asked of it.
#[derive(Default)]
struct Asked(std::cell::RefCell<Vec<String>>);

impl super::HandHold for Asked {
    fn place(&self, reason: &str) {
        self.0.borrow_mut().push(format!("place: {reason}"));
    }
    fn lift(&self) {
        self.0.borrow_mut().push("lift".to_owned());
    }
}

// A hold that does not answer a moot refuses it with the clone's command: the trait's default, which each hold has its own copy of.
#[test]
fn a_hold_with_no_moot_of_its_own_refuses_it_naming_the_command() {
    let said = super::HandHold::moot(&Asked::default(), "r9", "already built - x");
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    assert!(
        said.stderr.contains("make repair-moot R=r9 REASON="),
        "{}",
        said.stderr
    );
}

// Asserts LANE_HOLD_RELEASED.hand_landing_holds.
#[test]
fn a_hand_landing_places_the_hold_at_its_start_and_lifts_it_at_its_end_red_or_green() {
    let fx = fx("route-hold");
    let logs = fx.dir.join("logs");
    let scripts = |_: &Path| fx.dir.join("tree/scripts");
    let args = vec!["449".to_owned(), "T1".to_owned()];
    let nothing = || {};
    let run = |vars: &[(&str, &str)], hold: &Asked| {
        super::super::main_held(
            &args,
            &fx.root,
            NOTE,
            (&scripts, &nothing),
            &rooted(Path::new("."), &logs, vars),
            hold,
        )
    };
    // refused outside the lane: nothing placed
    let refused = Asked::default();
    assert_eq!(run(&[], &refused), Ok(2));
    assert!(refused.0.borrow().is_empty());
    // let through by the escape: placed before the landing and lifted after it, though the landing raises (its tasks.md unreadable)
    std::fs::write(fx.root.join("specs/open/features/449-x/tasks.md"), [0xff]).unwrap();
    let why = [
        (ESCAPE, "the lane is down for repair"),
        ("KARO_LAND_ALONE", "1"),
    ];
    let hand = Asked::default();
    assert!(run(&why, &hand).is_err());
    assert_eq!(
        *hand.0.borrow(),
        ["place: the hand landing of 449 T1", "lift"]
    );
    // the lane's own landing holds nothing: its runner is the lane
    adopt(&fx.root, &fx.root);
    let lane = Asked::default();
    assert!(run(&[("KARO_LAND_ALONE", "1")], &lane).is_err());
    assert!(lane.0.borrow().is_empty());
    // the plain seam places nothing
    super::NoHold.place("x");
    super::NoHold.lift();
    super::NoHold.lift_stopped();
    // a hold with no stopped landing's lift of its own lifts nothing
    let none = Asked::default();
    super::HandHold::lift_stopped(&none);
    assert!(none.0.borrow().is_empty());
}

// A lane batch's empty `T=` outside the lane's tree: refused with the escape or without it, no hold placed, and logged as a refusal.
// It would catch a refused landing counted as a use of the escape, and a refusal that offers the escape it does not take.
// Asserts LANDING_ONLY_IN_LANE.tickless_in_lane_alone.
// Asserts LANDING_ONLY_IN_LANE.firings_recorded.
#[test]
fn a_tickless_landing_outside_the_lane_is_logged_as_refused_and_never_as_an_escape() {
    let fx = fx("route-tickless");
    let logs = fx.dir.join("logs");
    let scripts = |_: &Path| fx.dir.join("tree/scripts");
    let args = ["449".to_owned(), String::new()];
    let batch = ("KARO_LANE_BATCH", "449-1");
    let why = (ESCAPE, "the lane is down for repair");
    let hold = Asked::default();
    for vars in [&[batch][..], &[batch, why][..]] {
        let base = rooted(Path::new("."), &logs, vars);
        let doors: super::super::Doors<'_> = (&scripts, &|| {});
        let said = super::super::main_held(&args, &fx.root, NOTE, doors, &base, &hold);
        assert_eq!(said, Ok(2));
        let told = refusal(rule(&rooted(&fx.root, &logs, vars), "449", &[]));
        has(&told, "an empty T= lands only in the landing lane's tree");
        assert!(!told.contains(ESCAPE), "{told}");
    }
    assert!(hold.0.borrow().is_empty());
    let rows = records(&logs);
    assert_eq!(rows.len(), 4);
    assert!(rows
        .iter()
        .all(|(e, r, _)| e == "blocked" && r == "tickless-outside-the-lane"));
}

// The lane's tree is found from the common directory the layout resolver reads from the files: in the develop branch layout a
// linked worktree (`<checkout>/.worktrees/land`), whose `.git` is a file, beside the coordinator's registry entry.
// Asserts LANDING_ONLY_IN_LANE.tree_from_registry.
// Asserts LANDING_ONLY_IN_LANE.lane_tree_only.
#[test]
fn in_the_layout_the_lane_s_worktree_passes_and_another_tree_is_refused_naming_it() {
    let fx = fx("route-layout");
    let logs = fx.dir.join("logs");
    let add = |role: &str| {
        let tree = fx.root.join(".worktrees").join(role);
        let at = tree.to_string_lossy().into_owned();
        karo_gate_core::ci::fixtures::git(&fx.root, &["worktree", "add", "-q", "--detach", &at]);
        tree
    };
    let (lane, coordinator) = (add("land"), add("coordinator"));
    let entry = |tree: &Path, holder: &str| Tree {
        tree: tree.to_path_buf(),
        feature: String::new(),
        tasks: vec![holder.to_owned()],
        since: "2026-12-01T00:00:00Z".to_owned(),
    };
    let entries = [entry(&lane, LANE), entry(&coordinator, COORDINATOR)];
    write(&fx.root.join(".git"), &entries).unwrap();
    assert!(lane.join(".git").is_file());
    assert_eq!(
        rule(&rooted(&lane, &logs, &[]), "463", &tasks()),
        Route::Lane
    );
    let other = refusal(rule(&rooted(&coordinator, &logs, &[]), "463", &tasks()));
    has(&other, &format!("its tree is {}", lane.display()));
}

// The seam's own answer where no lane is reached (`NoHold`, a landing asked of the land crates alone): refused, naming the command.
#[test]
fn no_lane_answers_a_moot_through_no_hold() {
    let said = super::NoHold.moot("r9", "already built - x y");
    assert_eq!(said.code, 2);
    has(&said.stderr, "make repair-moot R=r9 REASON=");
}
