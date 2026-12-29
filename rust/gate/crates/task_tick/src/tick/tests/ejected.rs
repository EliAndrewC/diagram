// An ejected task: not ticked until its repair hands in, is moot, or stands on main.

use super::*;

// A task whose newest hand-in the lane's log reads ejected is not ticked; a later hand-in of the task (its repair's) answers it.
#[test]
fn an_ejected_task_is_not_ticked_until_its_repair_hands_in() {
    let dir = held_repo("ejected");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let common = root.join(".git");
    let a = "aaaaaaaaaa1111111111111111111111111111111";
    let pool = common.join(karo_text::names::POOL_LOG);
    let done = |sha: &str| {
        format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T03\", \"commit\": \"{sha}\", \"handed_in\": true}}\n")
    };
    std::fs::write(&pool, done(a)).unwrap();
    let eject = serde_json::json!({"batch": "check-1", "change": a, "repair": "r3", "why": "red"});
    karo_lane::lane_log::write::append(&common, "2026-11-28T00:00:00Z", "eject", &eject).unwrap();
    let refused = tick(&ask(&root, &d, "T03", "n"), true, false);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused
            .stderr
            .contains("T03 was ejected by the lane (its hand-in aaaaaaaaaa reverted"),
        "{}",
        refused.stderr
    );
    assert!(
        refused.stderr.contains("its repair r3's hand-in landing"),
        "{}",
        refused.stderr
    );
    // a newer hand-in ejected with no repair named on its line: refused, naming the repair it waits on by no id
    let c = "cccccccccc3333333333333333333333333333333";
    let mut three = done(a);
    three.push_str(&done(c));
    std::fs::write(&pool, &three).unwrap();
    let bare = serde_json::json!({"batch": "check-2", "change": c, "why": "red"});
    karo_lane::lane_log::write::append(&common, "2026-11-28T01:00:00Z", "eject", &bare).unwrap();
    let refused = tick(&ask(&root, &d, "T03", "n"), true, false);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    // r3 answered moot does not answer the newer ejection, which names no repair
    let moot = "{\"event\": \"moot\", \"repair_of\": \"r3\", \"moot\": \"its code is on main\"}\n";
    std::fs::write(&pool, three.clone() + moot).unwrap();
    let refused = tick(&ask(&root, &d, "T03", "n"), true, false);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    let said = "ticked only by its repair's hand-in landing";
    assert!(refused.stderr.contains(said), "{}", refused.stderr);
    let mut both = done(a);
    both.push_str(&done("bbbbbbbbbb2222222222222222222222222222222"));
    std::fs::write(&pool, both).unwrap();
    let ticked = tick(&ask(&root, &d, "T03", "n"), true, false);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
}

// 9001's T03 was ejected and its repair handed in under another feature spanning both (`462 T621,9001:T03`): the tick of 9001 T03 that the
// repair's landing makes is not refused.
#[test]
fn an_ejected_task_is_ticked_by_a_repair_handed_in_under_another_feature() {
    let dir = held_repo("ejected-spanning");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let common = root.join(".git");
    let a = "aaaaaaaaaa1111111111111111111111111111111";
    let b = "bbbbbbbbbb2222222222222222222222222222222";
    let pool = common.join(karo_text::names::POOL_LOG);
    let done = |detail: &str, sha: &str| {
        format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"{detail}\", \"commit\": \"{sha}\", \"handed_in\": true}}\n")
    };
    std::fs::write(&pool, done("9001 T03", a)).unwrap();
    let eject = serde_json::json!({"batch": "check-1", "change": a, "repair": "r3", "why": "red"});
    karo_lane::lane_log::write::append(&common, "2026-11-28T00:00:00Z", "eject", &eject).unwrap();
    assert_eq!(tick(&ask(&root, &d, "T03", "n"), true, false).code, 2);
    std::fs::write(&pool, done("9001 T03", a) + &done("462 T621,9001:T03", b)).unwrap();
    let ticked = tick(&ask(&root, &d, "T03", "n"), true, false);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
}

// An ejected task whose repair `make repair-moot` answered (its change already on main) is ticked with no repair hand-in.
#[test]
fn an_ejected_task_whose_repair_is_moot_is_ticked() {
    let dir = held_repo("ejected-moot");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let common = root.join(".git");
    let a = "aaaaaaaaaa1111111111111111111111111111111";
    let pool = common.join(karo_text::names::POOL_LOG);
    let done = format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T03\", \"commit\": \"{a}\", \"handed_in\": true}}\n");
    let moot = "{\"event\": \"moot\", \"repair_of\": \"r3\", \"moot\": \"its code is on main\"}\n";
    std::fs::write(&pool, done + moot).unwrap();
    let eject = serde_json::json!({"batch": "check-1", "change": a, "repair": "r3", "why": "red"});
    karo_lane::lane_log::write::append(&common, "2026-11-28T00:00:00Z", "eject", &eject).unwrap();
    let ticked = tick(&ask(&root, &d, "T03", "n"), true, false);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
}

// An ejected task answered by an integrate repair is ticked once the repair's commit is on `origin/main`; until then the tick is refused.
// The repair's `done` line names `repair_of` and its commit, but an integrate repair hands nothing in to the lane, so no later hand-in of
// the task exists to answer the ejection.
#[test]
fn an_ejected_task_whose_integrate_repair_s_commit_is_on_main_is_ticked() {
    let dir = held_repo("ejected-integrate");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let common = root.join(".git");
    let a = "aaaaaaaaaa1111111111111111111111111111111";
    let pool = common.join(karo_text::names::POOL_LOG);
    let hand_in = format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T03\", \"commit\": \"{a}\", \"handed_in\": true}}\n");
    let repaired = |sha: &str| {
        format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T03\", \"commit\": \"{sha}\", \"repair_of\": \"r75\", \"base\": \"staged\"}}\n")
    };
    let eject =
        serde_json::json!({"batch": "lane-40", "change": a, "repair": "r75", "why": "revert"});
    karo_lane::lane_log::write::append(&common, "2026-11-30T10:11:51Z", "eject", &eject).unwrap();
    // the repair's done line names a commit main does not hold: still refused
    let off = "cccccccccc3333333333333333333333333333333";
    std::fs::write(&pool, hand_in.clone() + &repaired(off)).unwrap();
    let refused = tick(&ask(&root, &d, "T03", "n"), true, false);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.contains("its repair r75's hand-in landing"),
        "{}",
        refused.stderr
    );
    // its commit on origin/main: the tick is released
    let main = crate::git(&root, &["rev-parse", "refs/remotes/origin/main"]).1;
    let main = String::from_utf8_lossy(&main);
    std::fs::write(&pool, hand_in + &repaired(main.trim())).unwrap();
    let ticked = tick(&ask(&root, &d, "T03", "n"), true, false);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
}
