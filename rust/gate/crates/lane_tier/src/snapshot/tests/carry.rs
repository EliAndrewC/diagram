// A cut held at a stuck eject revert. The lane's eject revert of a change `develop` holds is on `staging`, an earlier bisection
// is stuck on it, and a later hand-in waits (`waits.rs`), so the snapshot is cut at that revert. The prefix through it reverts
// what `develop` holds and is red by construction and is not run again, so the tier would never reach the repair that puts the
// change back. Here: a cut whose prefix holds a stuck commit is carried through the repair of each eject revert in it that the
// chain holds after the cut; a cut already run red is not run again; and `make tier-carry` carries the tier past a commit on the
// round arbiter's ruling.

use karo_gate_land_base::branches::short;
use serde_json::json;

use super::direct::handed_in;
use super::*;

// Every check green: the reds here are the tier's own `reverts-develop` (`reverts.rs`).
fn green(_: &Path, _: &str) -> i32 {
    0
}

fn step_once(w: &World) -> bool {
    super::direct::stepped(w, &green, &|_, _| Ok(()), &|_| Ok(()))
}

// The side tree a hand-in or an eject is committed in, brought to `staging`'s tip.
fn side(w: &World) -> PathBuf {
    let side = w.root.with_file_name("hand");
    if !side.is_dir() {
        git(
            &w.root,
            &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
        );
    }
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    side
}

fn pool_line(w: &World, line: &Value) {
    let log = w.common.join(karo_text::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    text.push_str(&line.to_string());
    text.push('\n');
    std::fs::write(&log, text).unwrap();
}

// `file` handed in as feature 77's `task` onto `staging`, its `done` line naming `built_on` and `repair_of` where given.
fn hand(w: &World, task: &str, file: &str, built_on: &[&str], repair_of: Option<&str>) -> String {
    let mut own = json!({"built_on": built_on});
    if let Some(r) = repair_of {
        own["repair_of"] = json!(r);
    }
    keep(w, task, file, &own)
}

// The same, `own` the fields of the `done` line beside those every hand-in's has.
pub(super) fn keep(w: &World, task: &str, file: &str, own: &Value) -> String {
    let side = side(w);
    std::fs::write(side.join(file), format!("{task}\n")).unwrap();
    git(&side, &["add", "-A"]);
    let n = of_pool(w);
    git(
        &side,
        &["commit", "-qm", &format!("77 {task}: hand-in {n}")],
    );
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    let mut line = json!({"utc": karo_gate_core::record::repo::utc_now(), "event": "done", "tree": "t",
        "detail": format!("77 {task}"), "commit": sha, "handed_in": true, "base": "staged"});
    for (k, v) in own.as_object().unwrap() {
        line[k] = v.clone();
    }
    pool_line(w, &line);
    sha
}

fn of_pool(w: &World) -> usize {
    std::fs::read_to_string(w.common.join(karo_text::names::POOL_LOG))
        .unwrap_or_default()
        .lines()
        .count()
}

// The lane's eject of `x` (`task`, its `file`) on `staging` as `land`'s `eject_revert.rs` writes it: the revert commit, its
// `revert` and `eject` lines filing `repair`.
pub(super) fn eject(w: &World, x: &str, task: &str, file: &str, repair: &str) -> String {
    let side = side(w);
    git(&side, &["rm", "-q", file]);
    let subject = format!(
        "eject: revert 77-x {task} ({}) of snapshot 0000000000 - refusal",
        short(x)
    );
    git(&side, &["commit", "-qm", &subject]);
    let revert = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &revert]);
    let utc = karo_gate_core::record::repo::utc_now();
    crate::log::append(&w.common, &utc, "revert",
        &json!({"branch": STAGING, "reverted": x, "to": revert, "snapshot": "0000000000", "with": []})).unwrap();
    crate::log::append(&w.common, &utc, "eject",
        &json!({"batch": "lane-1", "change": x, "repair": repair, "why": "refusal", "revert": revert})).unwrap();
    revert
}

// An earlier snapshot's bisection stuck on `change` (`red/stuck.rs`'s owed line).
fn stuck_on(w: &World, change: &str) {
    crate::log::append(
        &w.common,
        &karo_gate_core::record::repo::utc_now(),
        "owed",
        &json!({"tier": TIER, "id": "check-0", "why": RED, "stuck": change, "trigger": format!("ask:tier-{}-stuck", short(change)), "line": "stuck"}),
    )
    .unwrap();
}

fn snapshots(w: &World) -> Vec<String> {
    of(w, "snapshot")
        .iter()
        .filter_map(|l| l["snapshot"].as_str().map(str::to_owned))
        .collect()
}

// The shape of the module's doc: T18, T50 and T66 handed in and taken by `develop`; then their lane ejects on `staging` (T18's
// first, the stuck one), and T93, built on T50, handed in onto them, so that it waits on T50's repair and the cut stands before
// T50's revert, at T18's. Returns the world, T18, T50 and T66's changes, T18's revert and T93.
fn incident(tag: &str) -> (World, [String; 3], String, String) {
    let (w, _origin) = super::direct::world(tag);
    handed_in(&w, "T01", "T01 a task", "");
    let x18 = hand(&w, "T18", "t18.txt", &[], None);
    let x50 = hand(&w, "T50", "t50.txt", &[], None);
    let x66 = hand(&w, "T66", "t66.txt", &[], None);
    for r in [DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, STAGING]);
    }
    let r18 = eject(&w, &x18, "T18", "t18.txt", "r1");
    let _r50 = eject(&w, &x50, "T50", "t50.txt", "r2");
    let _r66 = eject(&w, &x66, "T66", "t66.txt", "r3");
    stuck_on(&w, &r18);
    let x93 = hand(&w, "T93", "t93.txt", &[x50.as_str()], None);
    (w, [x18, x50, x66], r18, x93)
}

// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
#[test]
fn a_cut_holding_a_stuck_revert_snapshots_through_the_repairs_the_chain_holds_after_it() {
    let (w, [_, x50, _], r18, _) = incident("carry-through");
    let d = w.tip(DEVELOP);
    // r1 puts T18 back, r3 puts T66 back; T50's repair r2 is not yet in
    let f18 = hand(&w, "T18", "t18.txt", &[], Some("r1"));
    let f66 = hand(&w, "T66", "t66.txt", &[], Some("r3"));
    step_once(&w);
    // the cut at T18's revert is carried through r1 and then r3 (T66's revert lies in the prefix through r1): never run at r18
    assert_eq!(snapshots(&w), [f66.clone()], "{:?}", of(&w, "waits"));
    assert!(!snapshots(&w).contains(&r18));
    // still red on T50's revert alone (develop holds T50), nothing ejected, develop held
    let owed: Vec<String> = of(&w, "owed")
        .iter()
        .filter(|l| l["why"] == crate::snapshot::REVERTS)
        .map(|l| l["line"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(
        owed[0].contains("T50") && !owed[0].contains("T18") && !owed[0].contains("T66"),
        "{}",
        owed[0]
    );
    assert_eq!(w.tip(DEVELOP), d);
    assert!(of(&w, "eject").iter().all(|l| l["tier"] != TIER));
    // T50's repair: the wait lifts, the whole tip runs green and develop moves to it
    let f50 = hand(&w, "T50", "t50.txt", &[], Some("r2"));
    step_once(&w);
    assert_eq!(w.tip(DEVELOP), f50);
    let _ = (f18, x50);
}

// T18's repair ejected in its turn and mended under a task T18 never had: the cut is carried through the mend.
// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
#[test]
fn a_cut_is_carried_through_the_repair_of_an_ejected_repair() {
    let (w, [x18, ..], r18, _) = incident("carry-repair-of-repair");
    let f18 = hand(&w, "T18", "t18.txt", &[], Some("r1"));
    let f66 = hand(&w, "T66", "t66.txt", &[], Some("r3"));
    let _gone = eject(&w, &f18, "T18", "t18.txt", "r4");
    let mend = hand(&w, "T80", "t18.txt", &[], Some("r4"));
    step_once(&w);
    assert_eq!(snapshots(&w), [mend], "{x18} {r18} {f66}");
}

// Asserts LANE_CARRIED_PAST_A_STICK.red_cut_not_rerun.
#[test]
fn a_cut_already_run_red_is_not_run_again_when_staging_moves() {
    let (w, _, r18, _) = incident("carry-ran-red");
    step_once(&w);
    // no repair on the chain: the cut stands at T18's revert, red as it reverts what develop holds
    assert_eq!(snapshots(&w), [r18.clone()]);
    // staging moves with a hand-in that repairs nothing: the same cut is not run again
    let _other = hand(&w, "T70", "t70.txt", &[], None);
    assert!(!step_once(&w));
    assert_eq!(snapshots(&w), [r18]);
}

// `make tier-carry` as `lane.rs` calls it, run from the world's tree.
fn carry(w: &World, change: &str, reason: &str) -> karo_gate_core::Reply {
    crate::tier_carry::carry(&w.common, &w.root, Some(change), Some(reason))
}

// Asserts LANE_CARRIED_PAST_A_STICK.carried_by_hand_on_ruling.
#[test]
fn make_tier_carry_refuses_without_a_ruling_naming_the_commit_and_then_carries_the_cut_to_the_tip()
{
    let (w, [x18, ..], r18, _) = incident("carry-by-hand");
    step_once(&w);
    assert_eq!(snapshots(&w), [r18.clone()]);
    let trigger = format!("ask:tier-{}-stuck", short(&r18));
    let reason = format!("carry the tier on its head, ruled {trigger}");
    // no commit, no reason, no trigger: usage
    assert_eq!(carry(&w, "", &reason).code, 2);
    assert_eq!(carry(&w, &r18, "one").code, 2);
    let r = carry(&w, &r18, "the ruling said so");
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("ask:<trigger>"), "{}", r.stderr);
    // no ruling holds the trigger
    let r = carry(&w, &r18, &reason);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("no ruling"), "{}", r.stderr);
    let spec = w.root.join("specs/open/features/77-x");
    std::fs::create_dir_all(&spec).unwrap();
    let row = json!({"trigger": trigger, "kind": "ask", "ruling": "continue",
        "what": format!("Treat {} as superseded and carry the tier on that head.", short(&r18))});
    std::fs::write(spec.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
    // a commit that names none, one develop holds, and one the ruling does not name
    let r = carry(&w, "no-such-commit", &reason);
    assert!(
        r.code == 1 && r.stderr.contains("names no commit"),
        "{}",
        r.stderr
    );
    let r = carry(&w, &x18, &reason);
    assert!(
        r.code == 1 && r.stderr.contains("not a commit of staging over develop"),
        "{}",
        r.stderr
    );
    let tip = w.tip(STAGING);
    let r = carry(&w, &tip, &reason);
    assert!(
        r.code == 1 && r.stderr.contains("does not name"),
        "{}",
        r.stderr
    );
    // carried: one line, and the next step runs the whole tip though T93 still waits
    let r = carry(&w, &short(&r18), &reason);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("carried past"), "{}", r.stdout);
    let lines = of(&w, crate::tier::EVENT);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["change"], r18.as_str());
    assert_eq!(lines[0]["ruling"], trigger.as_str());
    let r = carry(&w, &r18, &reason);
    assert!(
        r.code == 1 && r.stderr.contains("already carried"),
        "{}",
        r.stderr
    );
    assert!(step_once(&w));
    assert_eq!(snapshots(&w), [r18.clone(), tip]);
    // the tier's line unwritten (the lane's log a directory here, so none reads as carried): refused, the error said
    let log = crate::log::path(&w.common);
    std::fs::remove_file(&log).unwrap();
    std::fs::create_dir(&log).unwrap();
    let r = carry(&w, &r18, &reason);
    assert_eq!(r.code, 1, "{}", r.stdout);
    assert!(!r.stderr.is_empty());
}

// Asserts LANE_CARRIED_PAST_A_STICK.carried_by_hand_on_ruling.
#[test]
fn a_carry_line_naming_no_commit_of_the_chain_leaves_the_cut() {
    let (w, _, r18, x93) = incident("carry-elsewhere");
    crate::log::append(
        &w.common,
        &karo_gate_core::record::repo::utc_now(),
        crate::tier::EVENT,
        &json!({"tier": TIER, "change": "0000000000000000000000000000000000000000"}),
    )
    .unwrap();
    step_once(&w);
    assert_eq!(snapshots(&w), [r18]);
    let _ = x93;
}
