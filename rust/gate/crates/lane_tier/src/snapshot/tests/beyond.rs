// A red snapshot that a `[blocking]` cure stands past the end of (`red/bisect/beyond.rs`): `develop` holds the red the cure mends, so each
// prefix of the snapshot shows it, and no change of the snapshot is ejected for it.

use super::cures::{broken, cure, said_step};
use super::direct::BLOCKING;
use super::waits::{ejected, hand};
use super::*;

// What a check says of a tree of these worlds that is red: a red change, or one of the two reds `develop` holds and its cure absent.
fn silent(has: &dyn Fn(&str) -> bool) -> Option<String> {
    let first = has("broken.txt") && !has("uses.txt");
    let second = has("broken2.txt") && !has("uses2.txt");
    (first || second || has("bad.txt")).then(String::new)
}

// Each run of `develop` for the snapshot `id`: its exit.
pub(super) fn on_develop(w: &World, id: &str) -> Vec<i64> {
    prefix_runs(w, id)
        .iter()
        .filter(|r| r["k"] == 0)
        .map(|r| r["code"].as_i64().unwrap())
        .collect()
}

// The lines that said the snapshot `id` ends on `develop`'s own red, none owing anything.
fn ended(w: &World, id: &str) -> Vec<String> {
    of(w, "owed")
        .iter()
        .filter(|l| l["id"] == id && l["info"] == true && l["repair"].is_null())
        .map(|l| l["line"].as_str().unwrap().to_owned())
        .collect()
}

// A sound change, a red one and the cure built on it. The red one ejected, the cure waits for its repair, and the snapshot is cut to the
// sound change alone: red there for what the cure mends.
fn waiting(tag: &str, sound: &str, red: &dyn Fn(&dyn Fn(&str) -> bool) -> Option<String>) {
    let w = broken(tag);
    // what the cure reads, so that a run with it is red for the red change alone
    hand(&w, "T06", &[("mod.txt", "m\n")], &[]);
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    let start = w.tip(DEVELOP);
    let s = hand(&w, "T02", &[(sound, "#!/bin/sh\n")], &[]);
    let x = hand(&w, "T04", &[("bad.txt", "b\n")], &[]);
    let b = cure(&w, &[], &[&x]);
    said_step(&w, &["hooks-changed"], red);
    assert_eq!(ejected(&w), [x.clone()], "never the sound change {s}");
    assert_eq!(of(&w, "snapshot").last().unwrap()["snapshot"], s.as_str());
    assert_eq!(on_develop(&w, "check-2"), [2]);
    let said = ended(&w, "check-2");
    assert_eq!(said.len(), 1, "{:?}", of(&w, "owed"));
    assert!(
        said[0].contains(&format!("77 T01 ({})", &b[..10])),
        "{said:?}"
    );
    // nothing placed, spared or filed: the red change's repair is the one owed
    let placed = of(&w, "attribute")
        .into_iter()
        .filter(|l| l["id"] == "check-2");
    assert_eq!(placed.count(), 0);
    assert!(of(&w, "spared").is_empty());
    assert_eq!(crate::repairs::read(&w.common).len(), 1);
    assert_eq!(w.tip(DEVELOP), start);
    // it is not run again as it is
    let runs = of(&w, "snapshot").len();
    said_step(&w, &["hooks-changed"], red);
    assert_eq!(of(&w, "snapshot").len(), runs);
    // the red change's repair lifts the wait, and the snapshot that holds the cure is green
    let r = hand(&w, "T04", &[("good.txt", "g\n")], &[]);
    said_step(&w, &["hooks-changed"], red);
    assert_eq!(w.tip(DEVELOP), r);
    assert_eq!(ejected(&w), [x]);
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_snapshot_cut_before_a_waiting_cure_ejects_no_change_for_the_red_the_cure_mends() {
    waiting("beyond-waits", "one.txt", &silent);
}

// The red names the suite of the sound change's own file, so the record places it there.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn nor_is_a_change_ejected_that_the_record_places_that_red_on() {
    waiting("beyond-placed", "scripts/sync-with-main.sh", &|has| {
        let own = has("bad.txt");
        silent(has).map(|_| {
            if own {
                String::new()
            } else {
                "HOOK TESTS FAILED: sync-with-main.sh (whole log kept: /x)\n  FAIL  one\n"
                    .to_owned()
            }
        })
    });
}

// `develop` with two reds, each mended by a `[blocking]` hand-in of its own: a change, the first cure and the second. The first cure's
// prefix is the first snapshot, and lacks the second.
fn two_cures(tag: &str, change: &str) -> (World, String, String) {
    let w = broken(tag);
    hand(
        &w,
        "T06",
        &[("broken2.txt", "b\n"), ("mod.txt", "m\n")],
        &[],
    );
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    let s = hand(&w, "T02", &[(change, "1\n")], &[]);
    cure(&w, &[], &[]);
    let tasks = format!("{BLOCKING}\n{}\n", BLOCKING.replace("T01", "T07"));
    let files = [
        ("specs/open/features/77-x/tasks.md", tasks.as_str()),
        ("uses2.txt", "u\n"),
    ];
    let second = hand(&w, "T07", &files, &[]);
    (w, s, second)
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_first_cure_s_prefix_red_for_what_a_second_one_mends_ejects_nothing_and_the_whole_tip_is_run() {
    let (w, _, second) = two_cures("beyond-first", "one.txt");
    said_step(&w, &["rust-test"], &silent);
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert_eq!(on_develop(&w, "check-1"), [2]);
    assert_eq!(ended(&w, "check-1").len(), 1);
    assert_eq!(w.tip(DEVELOP), second, "in the same step");
}

// `develop` green with the cures the snapshot holds: the red is the change's own.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_red_change_is_ejected_though_a_cure_stands_past_the_snapshot_where_develop_is_not_red() {
    let (w, x, second) = two_cures("beyond-green", "bad.txt");
    let red = |has: &dyn Fn(&str) -> bool| {
        let first = has("broken.txt") && !has("uses.txt");
        (first || has("bad.txt")).then(String::new)
    };
    said_step(&w, &["rust-test"], &red);
    assert_eq!(on_develop(&w, "check-1"), [0]);
    assert!(ended(&w, "check-1").is_empty());
    assert_eq!(ejected(&w), [x]);
    assert!(holds(&w, DEVELOP, "uses2.txt"), "the second cure {second}");
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_cure_ejected_itself_is_no_cure_and_the_red_is_develop_s_to_repair() {
    let (w, _, second) = two_cures("beyond-ejected", "one.txt");
    let line = serde_json::json!({"event": "eject", "change": second, "why": "red"});
    crate::tier::line(&w.common, "eject", &line).unwrap();
    said_step(&w, &["rust-test"], &silent);
    assert!(ended(&w, "check-1").is_empty());
    // the bisection asks `develop`, with the cure the snapshot holds and without it
    assert_eq!(on_develop(&w, "check-1"), [2, 2]);
    assert_eq!(ejected(&w), [second]);
    assert_eq!(crate::repairs::read(&w.common)[0]["why"], "develop");
}

// The second cure answers a repair filed for the snapshot: the red is said as mended by it, as a bisection ended by one says it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_cure_that_names_the_red_ends_it_as_mended() {
    let (w, _, second) = two_cures("beyond-names", "one.txt");
    let entry = l7r_lane::lane_log::write::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: "check-1".to_owned(),
        why: "develop".to_owned(),
        units: Vec::new(),
        attempt: String::new(),
    };
    let at = l7r_gate_core::record::repo::utc_now();
    let repair = l7r_lane::lane_log::write::file(&w.common, &at, &entry).unwrap();
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let commit = format!("\"commit\":\"{second}\"");
    let text = std::fs::read_to_string(&log).unwrap();
    let answers = text.replace(&commit, &format!("{commit},\"repair_of\":\"{repair}\""));
    assert_ne!(answers, text);
    std::fs::write(&log, answers).unwrap();
    said_step(&w, &["rust-test"], &silent);
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    let owed = of(&w, "owed");
    assert_eq!(owed[0]["id"], "check-1", "{owed:?}");
    assert_eq!(owed[0]["fixed"], second.as_str(), "{owed:?}");
    assert_eq!(w.tip(DEVELOP), second);
}

#[test]
fn a_develop_that_cannot_be_brought_is_the_step_s_error() {
    let (w, ..) = two_cures("beyond-lost", "one.txt");
    let d = w.tip(DEVELOP);
    let checks = vec!["rust-test".to_owned()];
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &|c| {
            if c == d {
                return Err("no develop".to_owned());
            }
            brought(&w.common, c)
        },
        make: &|_, _, _| 2,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &|_: &Path| {},
        env: &no_env,
    };
    assert_eq!(step(&tier, &mut None), Err("no develop".to_owned()));
    assert!(ejected(&w).is_empty());
}
