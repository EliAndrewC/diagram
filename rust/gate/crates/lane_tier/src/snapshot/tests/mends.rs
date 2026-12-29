// A red mended on `staging` by a commit that names nothing and has no `done` line, as `make file-staged` files one: its red tests
// passing on the tip end the search, nothing ejected, and no later snapshot is cut between the red and the mend (`red/tip.rs`'s
// `mends`, `mended.rs`).

use std::cell::Cell;

use super::direct::{handed_in, BLOCKING};
use super::*;

const BAD: &str = "crate_b/m.rs";
const FIX: &str = "crate_b/fix.rs";

// One step whose `rust-test` is red wherever the tree holds `BAD` and not `FIX`, `meanwhile` told each whole run's number as it starts;
// how many whole runs there were.
fn stepped(w: &World, meanwhile: &dyn Fn(usize)) -> usize {
    let checks = vec!["rust-test".to_owned()];
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    let n = Cell::new(0);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        if target == "rust-test" {
            n.set(n.get() + 1);
            meanwhile(n.get());
        }
        let mut m = ByFile::new(&[BAD]);
        m.phase = Some(("crate_b", w.common.clone()));
        if tree.join(FIX).exists() {
            m.bad.clear();
        }
        // the stand-in writes the event log anew at each red, where a real one keeps the snapshot's line too
        let log = w.common.join("karo-events/_unassigned.jsonl");
        let before = std::fs::read_to_string(&log).unwrap_or_default();
        let code = m.run(tree, target, attempt);
        if code != 0 {
            let now = std::fs::read_to_string(&log).unwrap_or_default();
            std::fs::write(&log, format!("{before}{now}")).unwrap();
        }
        code
    };
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap();
    n.get()
}

// Four changes, the third red, two of `crate_b`: searched, the prefix of two green, then of three red.
fn chain(tag: &str) -> (World, Vec<String>) {
    let w = World::new(tag);
    let files = ["a.txt", "crate_b/l.rs", BAD, "d.txt"];
    let shas = files.iter().map(|f| w.hand_in(f)).collect();
    (w, shas)
}

// Nothing ejected or filed, one line that owes nothing; then `staging` whole, green.
fn ended(w: &World) {
    assert!(of(w, "eject").is_empty());
    assert!(crate::repairs::read(&w.common).is_empty());
    let ran = of(w, "recheck");
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0]["code"], 0);
    let owed = of(w, "owed").pop().unwrap();
    assert_eq!(
        (&owed["fixed"], &owed["info"]),
        (&ran[0]["staging"], &true.into())
    );
    let said = owed["line"].as_str().unwrap();
    assert!(said.contains("pass on staging's tip"), "{said}");
    assert_eq!(stepped(w, &|_| {}), 1);
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    assert!(holds(w, DEVELOP, BAD) && holds(w, DEVELOP, FIX));
}

// During the prefix of two, asked before the next prefix; during the prefix of three, asked before the charge.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_fix_filed_with_no_name_ends_the_search_at_the_next_prefix_or_before_the_charge() {
    for at in [2, 3] {
        let (w, shas) = chain(&format!("check-mends-{at}"));
        let ran = stepped(&w, &|n| {
            if n == at {
                w.hand_in(FIX);
            }
        });
        assert_eq!(ran, at);
        assert_eq!(develop_tips(&w), shas[1..2]);
        ended(&w);
    }
}

// check-4052: a mend handed in while the snapshot itself ran is asked before the search: no prefix is run, and no line tells the session
// of a bisection.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_red_mended_while_its_snapshot_ran_is_never_bisected() {
    let (w, _) = chain("check-mends-before");
    let ran = stepped(&w, &|n| {
        if n == 1 {
            w.hand_in(FIX);
        }
    });
    assert_eq!(ran, 1);
    let owed = of(&w, "owed");
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(owed[0]["unnamed"].is_null(), "{owed:?}");
    ended(&w);
}

// A red the record places on its change at once is asked too.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_placed_change_mended_since_is_not_ejected() {
    let w = World::new("check-mends-placed");
    w.hand_in(BAD);
    stepped(&w, &|n| {
        if n == 1 {
            w.hand_in(FIX);
        }
    });
    assert_eq!(of(&w, "attribute")[0]["how"], "record");
    ended(&w);
}

// A commit of the red's crate that mends nothing is tried once, and the search goes on to its charge; an unrelated commit after it,
// or one alone, asks nothing.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_fix_that_mends_nothing_is_tried_once_and_an_unrelated_commit_never() {
    let (w, shas) = chain("check-mends-not");
    stepped(&w, &|n| match n {
        2 => drop(w.hand_in("crate_b/other.rs")),
        3 => drop(w.hand_in("crate_c/x.rs")),
        _ => {}
    });
    let ran = of(&w, "recheck");
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0]["code"], 2);
    assert_eq!(of(&w, "eject")[0]["change"], shas[2].as_str());

    let (w, shas) = chain("check-mends-unrelated");
    stepped(&w, &|n| {
        if n == 2 {
            w.hand_in("crate_c/x.rs");
        }
    });
    assert!(of(&w, "recheck").is_empty());
    assert_eq!(of(&w, "eject")[0]["change"], shas[2].as_str());
}

// check-3782: a `[blocking]` hand-in between the red and its mend is taken first by no snapshot, which would lack the mend.
// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn the_next_snapshot_is_not_cut_at_a_blocking_hand_in_short_of_the_mend() {
    let (w, _) = chain("check-mends-blocking");
    stepped(&w, &|n| {
        if n == 2 {
            handed_in(&w, "T01", BLOCKING, "b.txt");
            w.hand_in(FIX);
        }
    });
    assert_eq!(stepped(&w, &|_| {}), 1);
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps.len(), 2, "{snaps:?}");
    assert_eq!(snaps[1]["snapshot"], w.tip(STAGING).as_str());
    assert!(snaps[1]["first"].is_null());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// A cut is carried to the tip the red passed at, and no further; past a change whose repair was answered moot by hand, to `staging`'s.
// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_cut_is_carried_to_the_mend_and_past_a_moot_to_the_tip() {
    let w = World::new("check-mends-cut");
    let d = w.tip(DEVELOP);
    let c: Vec<String> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|f| w.hand_in(f))
        .collect();
    let line =
        serde_json::json!({"event": "recheck", "snapshot": c[1], "staging": c[3], "code": 0});
    let past = |own: &[Value], to: &String| {
        super::super::mended::past(&w.common, &w.root, own, (&d, &c[4]), to)
    };
    let own = [line];
    assert_eq!(past(&own, &c[2]), Some(c[3].clone()));
    // before the red snapshot, or with the mend held
    assert_eq!((past(&own, &c[0]), past(&own, &c[3])), (None, None));
    assert_eq!(past(&own, &d), None);

    let entry = serde_json::json!({"utc": "2026-12-24T01:21:11Z", "repair": "r7", "feature": "", "tasks": [], "kind": "integrate",
        "ejected": [c[1]], "batch": "check-1", "why": "on-top", "units": ["rust-test"], "attempt": "/a"});
    let file = crate::repairs::path(&w.common);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, format!("{entry}\n")).unwrap();
    assert_eq!(past(&[], &c[2]), None);
    let moot = serde_json::json!({"event": "moot", "repair_of": "r7", "moot": "mended by hand"});
    std::fs::write(
        w.common.join(karo_text::names::POOL_LOG),
        format!("{moot}\n"),
    )
    .unwrap();
    assert_eq!(past(&[], &c[2]), Some(c[4].clone()));
    assert_eq!((past(&[], &c[0]), past(&[], &c[4])), (None, None));
}

// A red change whose repair was ejected, that one's own repair answered moot: a cut after the change is carried to `staging`'s tip as
// for a moot of the first repair.
// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_cut_is_carried_past_a_moot_of_the_repair_s_own_repair() {
    let w = World::new("check-mends-cut-next");
    let d = w.tip(DEVELOP);
    let c: Vec<String> = ["a", "b", "c", "d"].iter().map(|f| w.hand_in(f)).collect();
    let write = |file: std::path::PathBuf, lines: &[Value]| {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(file, text).unwrap();
    };
    let entry = serde_json::json!({"utc": "2026-12-24T01:21:11Z", "repair": "r7", "feature": "", "tasks": [], "kind": "integrate",
        "ejected": [c[0]], "batch": "check-1", "why": "on-top", "units": ["rust-test"], "attempt": "/a"});
    write(crate::repairs::path(&w.common), &[entry]);
    let eject = serde_json::json!({"event": "eject", "change": c[2], "repair": "r8"});
    write(crate::log::path(&w.common), &[eject]);
    let done = serde_json::json!({"event": "done", "commit": c[2], "detail": "main r7", "repair_of": "r7"});
    let moot = serde_json::json!({"event": "moot", "repair_of": "r8", "moot": "mended by hand"});
    let pool = w.common.join(karo_text::names::POOL_LOG);
    let past = || super::super::mended::past(&w.common, &w.root, &[], (&d, &c[3]), &c[1]);
    write(pool.clone(), std::slice::from_ref(&done));
    assert_eq!(past(), None);
    write(pool, &[done, moot]);
    assert_eq!(past(), Some(c[3].clone()));
}

// check-4052: two mended reds before the cut, the mend of the first held by it. The second, answered moot, still carries it: to
// `staging`'s tip, or to the tip its own tests passed at, and not at all where the cut holds that one too.
// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_mend_the_cut_holds_does_not_hide_a_later_one_it_lacks() {
    let w = World::new("check-mends-cut-two");
    let d = w.tip(DEVELOP);
    let files = ["a", "b", "c", "d", "e", "f"];
    let c: Vec<String> = files.iter().map(|f| w.hand_in(f)).collect();
    let entry = serde_json::json!({"utc": "2026-12-26T00:09:35Z", "repair": "r7", "feature": "", "tasks": [], "kind": "integrate",
        "ejected": [c[1]], "batch": "check-2", "why": "revert", "units": ["rust-test"], "attempt": "/a"});
    let file = crate::repairs::path(&w.common);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, format!("{entry}\n")).unwrap();
    let green = |snap: usize, tip: usize, repair: Option<&str>| serde_json::json!({"event": "recheck", "snapshot": c[snap], "staging": c[tip], "repair": repair, "code": 0});
    let past = |own: &[Value], to: usize| {
        super::super::mended::past(&w.common, &w.root, own, (&d, &c[5]), &c[to])
    };
    let first = green(0, 2, None);
    // r7 still open
    assert_eq!(past(std::slice::from_ref(&first), 3), None);
    let moot = serde_json::json!({"event": "moot", "repair_of": "r7", "moot": "mended on staging"});
    let pool = w.common.join(karo_text::names::POOL_LOG);
    std::fs::write(pool, format!("{moot}\n")).unwrap();
    assert_eq!(past(std::slice::from_ref(&first), 3), Some(c[5].clone()));
    let own = [first, green(3, 4, Some("r7"))];
    // the cut before r7's red snapshot, and at it
    assert_eq!(past(&own, 2), Some(c[4].clone()));
    assert_eq!(past(&own, 3), Some(c[4].clone()));
    assert_eq!(past(&own, 4), None);
}

// check-4051: an open red between the cut and the mend it would be carried to. Nothing is run, since either prefix is red; once the open
// one's repair is in, the cut goes on through it, and past a third red to that one's mend.
// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_cut_is_not_carried_over_an_open_red_and_goes_on_to_the_last_mend() {
    let w = World::new("check-mends-cut-open");
    let d = w.tip(DEVELOP);
    let files = ["a", "b", "c", "d", "e", "f"];
    let c: Vec<String> = files.iter().map(|f| w.hand_in(f)).collect();
    let entry = serde_json::json!({"utc": "2026-12-26T00:09:35Z", "repair": "r7", "feature": "", "tasks": [], "kind": "integrate",
        "ejected": [c[1]], "batch": "check-2", "why": "revert", "units": ["rust-test"], "attempt": "/a"});
    let file = crate::repairs::path(&w.common);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, format!("{entry}\n")).unwrap();
    let green = |snap: usize, tip: usize| serde_json::json!({"event": "recheck", "snapshot": c[snap], "staging": c[tip], "code": 0});
    let own = [green(0, 2), green(3, 4)];
    let past = || super::super::mended::past(&w.common, &w.root, &own, (&d, &c[5]), &c[0]);
    assert_eq!(past(), Some(d.clone()));
    let done = serde_json::json!({"event": "done", "commit": c[3], "detail": "main r7", "repair_of": "r7"});
    let pool = w.common.join(karo_text::names::POOL_LOG);
    std::fs::write(pool, format!("{done}\n")).unwrap();
    assert_eq!(past(), Some(c[4].clone()));
}

// A stop of the lane after a snapshot's red `run` line, its search not begun: the next step runs `staging`'s tip, which holds the mend.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_red_snapshot_cut_off_before_its_search_is_followed_by_the_tip_that_holds_the_mend() {
    let (w, shas) = chain("check-mends-cut-off");
    let d = w.tip(DEVELOP);
    let log = crate::log::path(&w.common);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let cut = serde_json::json!({"event": "snapshot", "tier": "check", "id": "check-1", "snapshot": shas[3], "develop": d, "changes": shas});
    let ran = serde_json::json!({"event": "run", "tier": "check", "id": "check-1", "snapshot": shas[3], "code": 2, "red": ["rust-test"]});
    std::fs::write(&log, format!("{cut}\n{ran}\n")).unwrap();
    w.hand_in(FIX);
    assert_eq!(stepped(&w, &|_| {}), 1);
    assert!(of(&w, "eject").is_empty());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// A red left on `staging` by a search that was stopped, nothing ejected or filed, then a `[blocking]` hand-in short of the mend; and
// `develop` moved over the red by hand where `moved`. The red's commit, the hand-in's and the mend's, `mend` the file it writes.
fn red_unanswered(tag: &str, moved: bool, mend: &str) -> (World, [String; 3]) {
    let (w, shas) = chain(tag);
    let red = shas[3].clone();
    let log = crate::log::path(&w.common);
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let at = karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
    let utc = format!("{}Z", at.split('.').next().unwrap());
    let attempt = log.with_file_name("check-1.log");
    std::fs::write(&attempt, "ran rust-test\n").unwrap();
    let cut = serde_json::json!({"utc": utc, "event": "snapshot", "tier": "check", "id": "check-1", "snapshot": red,
        "develop": w.tip(DEVELOP), "changes": shas});
    let ran = serde_json::json!({"utc": utc, "event": "run", "tier": "check", "id": "check-1", "snapshot": red, "code": 2,
        "red": ["rust-test"], "attempt": attempt.to_string_lossy()});
    std::fs::write(&log, format!("{cut}\n{ran}\n")).unwrap();
    let events = w.common.join("karo-events");
    std::fs::create_dir_all(&events).unwrap();
    let phase = serde_json::json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at,
        "clone": w.check_tree().to_string_lossy(), "crates": ["crate_b"]});
    std::fs::write(events.join("_unassigned.jsonl"), format!("{phase}\n")).unwrap();
    if moved {
        git(&w.root, &["update-ref", DEVELOP, &red]);
    }
    let first = handed_in(&w, "T01", BLOCKING, "b.txt");
    let fix = w.hand_in(mend);
    (w, [red, first, fix])
}

// check-3925, and check-3924 before the hand move: no snapshot is cut at the hand-in short of the mend. The red's tests are asked once
// on the tip, and the whole of `staging` is run and moved to.
// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_cut_over_a_red_nothing_answered_is_carried_to_the_tip_its_tests_pass_at() {
    for moved in [true, false] {
        let (w, [red, _, fix]) = red_unanswered(&format!("check-held-{moved}"), moved, FIX);
        assert_eq!(stepped(&w, &|_| {}), 1, "moved {moved}");
        let asked = of(&w, "recheck");
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert_eq!(asked[0]["snapshot"], red.as_str());
        assert_eq!(asked[0]["code"], 0);
        let snaps = of(&w, "snapshot");
        assert_eq!(snaps.len(), 2, "{snaps:?}");
        assert_eq!(snaps[1]["snapshot"], fix.as_str());
        assert!(snaps[1]["first"].is_null());
        assert!(of(&w, "eject").is_empty());
        assert_eq!(w.tip(DEVELOP), fix);
    }
}

// Red on the tip too, the red's crate moved with no mend: asked once, and the hand-in's prefix is run as it stands.
// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_cut_over_a_red_the_tip_still_shows_stands() {
    let (w, [red, first, _]) = red_unanswered("check-held-red", true, "crate_b/other.rs");
    stepped(&w, &|_| {});
    let asked = of(&w, "recheck");
    assert_eq!(asked[0]["snapshot"], red.as_str());
    assert_ne!(asked[0]["code"], 0);
    assert_eq!(of(&w, "snapshot")[1]["snapshot"], first.as_str());
}

// What answers a red: a later green run that holds it, whole or a prefix, its own green `recheck` line, and, on the chain, a change
// ejected or a repair filed for it. In `develop` the last two do not, since the mend may stand behind the cut. A cut that lacks the red
// asks nothing.
// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_red_answered_already_is_not_asked_of_a_cut() {
    let (w, [red, first, fix]) = red_unanswered("check-held-answered", false, FIX);
    let d = w.tip(DEVELOP);
    let asked = |more: &[Value], d: &str, at: &str| {
        let mut own = lines(&w.common);
        own.extend(more.iter().cloned());
        super::super::red::held::unanswered(&w.common, &w.root, &own, (d, at)).is_some()
    };
    let line = |v: Value| [v];
    assert!(asked(&[], &d, &first) && asked(&[], &red, &first));
    assert!(!asked(&[], &d, &d));
    let whole = line(serde_json::json!({"event": "run", "snapshot": first, "code": 0}));
    let prefix =
        line(serde_json::json!({"event": "run", "snapshot": fix, "prefix": first, "code": 0}));
    let short = line(serde_json::json!({"event": "run", "snapshot": fix, "prefix": d, "code": 0}));
    let green = line(serde_json::json!({"event": "recheck", "snapshot": red, "code": 0}));
    assert!(!asked(&whole, &d, &first) && !asked(&prefix, &d, &first));
    assert!(!asked(&green, &red, &first));
    assert!(asked(&short, &d, &first));
    let eject = line(serde_json::json!({"event": "eject", "id": "check-1"}));
    assert!(!asked(&eject, &d, &first) && asked(&eject, &red, &first));
    let file = crate::repairs::path(&w.common);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "{\"repair\": \"r7\", \"batch\": \"check-1\"}\n").unwrap();
    assert!(!asked(&[], &d, &first) && asked(&[], &red, &first));
}
