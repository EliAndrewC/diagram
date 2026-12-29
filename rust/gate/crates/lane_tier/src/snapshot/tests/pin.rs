// The correctness tier's second pin: a task the tier ejected red once, its repair red again on `staging`, is ejected by the revert
// and held for the round arbiter, as the lane's runner does for a batch (`lane_batch::run::eject`'s `file_groups` and `trip`).
// There is no second repair: the ejection's `eject` line names the trigger, a `stop` line is written that the lane's `file_ruled`
// reads, `make arbiter-ask` is run in the tier's tree, and one owed line names the ask.

use super::*;

// The round arbiter's ask as the tier runs it in its tree: its words kept in the common directory's `asked` file, a bundle named.
pub(super) const ASK: &str = concat!(
    "arbiter-ask:\n\t",
    r#"@c=$$(sed 's|^gitdir: ||; s|/worktrees/.*||' .git); printf '%s\n' "SUBJECT=$(SUBJECT) FILES=$(FILES) spec=$$SPECIFY_FEATURE dir=$$SPECIFY_FEATURE_DIRECTORY" >> "$$c/asked"; echo "bundle: /tmp/arbiter-$(SUBJECT)/MANIFEST.md""#,
    "\n"
);

// A world whose base holds the ask's Makefile and the feature's spec directory.
fn world(tag: &str) -> World {
    based(World::new(tag))
}

fn based(w: World) -> World {
    commit(&w.root, "Makefile", ASK);
    commit(&w.root, "specs/open/features/461-x/spec.md", "spec\n");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

// `file` handed in as 461 `task`: the commit on `staging` and its pool log's `done` line.
fn hand_in_as(w: &World, task: &str, file: &str) -> String {
    let sha = w.hand_in(file);
    let line = serde_json::json!({"event": "done", "handed_in": true, "detail": format!("461 {task}"), "commit": sha,
        "utc": karo_gate_core::record::repo::utc_now()});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    text.push_str(&line.to_string());
    text.push('\n');
    std::fs::write(&log, text).unwrap();
    sha
}

#[test]
fn a_task_ejected_red_twice_by_the_tier_is_held_for_the_arbiter_with_no_second_repair() {
    let w = world("check-pin");
    let m = ByFile::new(&["bad.txt", "bad2.txt"]);
    let first = hand_in_as(&w, "T02", "bad.txt");
    assert!(step_by(&w, &m, &mut None));
    assert_eq!(crate::repairs::read(&w.common).len(), 1);
    // its repair handed in, red again
    let again = hand_in_as(&w, "T02", "bad2.txt");
    assert!(step_by(&w, &m, &mut None));
    // no second repair: the first alone
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["ejected"], serde_json::json!([first]));
    // ejected by the revert all the same, its eject line naming the trigger and no repair
    let ejects = of(&w, "eject");
    let held = ejects
        .iter()
        .find(|l| l["change"] == again.as_str())
        .unwrap();
    assert!(held["repair"].is_null(), "{held}");
    assert_eq!(held["arbiter"], "ask:lane-461-T02");
    assert_eq!(held["why"], "red");
    assert!(!holds(&w, &w.tip(STAGING), "bad2.txt"));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    // the hold the lane's next step reads, filing the ruling's repair
    let awaited = crate::tripwire::awaiting(&crate::log::read(&w.common).to_vec());
    assert_eq!(awaited.len(), 1, "{awaited:?}");
    let batch = held["batch"].as_str().unwrap();
    assert_eq!(awaited[0].batch, batch);
    assert_eq!(awaited[0].trigger, "ask:lane-461-T02");
    assert_eq!(awaited[0].spec, "461-x");
    assert_eq!(awaited[0].tasks, ["T02"]);
    assert_eq!(awaited[0].changes, [again.clone()]);
    // the ask run in the tier's tree with the two attempt files, under the feature
    let asked = std::fs::read_to_string(w.common.join("asked")).unwrap();
    let one = repairs[0]["attempt"].as_str().unwrap();
    let two = held["attempt"].as_str().unwrap();
    assert_ne!(one, two);
    let words =
        format!("SUBJECT=lane-461-T02 FILES={one} {two} spec=461-x dir=specs/open/features/461-x");
    assert!(asked.contains(&words), "{asked}");
    // one owed line for the hold, naming the trigger and the bundle
    let owed: Vec<Value> = lines(&w.common)
        .into_iter()
        .filter(|l| l["event"] == "owed" && l["change"] == again.as_str())
        .collect();
    assert_eq!(owed.len(), 1);
    let said = owed[0]["line"].as_str().unwrap();
    let (trigger, bundle) = (
        said.contains("ask:lane-461-T02"),
        said.contains("/tmp/arbiter-lane-461-T02/MANIFEST.md"),
    );
    assert!(
        trigger && bundle && said.contains("no repair filed"),
        "{said}"
    );
}

// A later commit resting on the held change's lines is reverted with it, and the hold names both in their order, so the ruling's
// one repair lays back both.
#[test]
fn a_later_commit_on_a_held_change_s_lines_is_held_with_it() {
    let w = based(World::new("check-pin-with"));
    let m = ByFile::new(&["bad.txt", "bad2.txt"]);
    hand_in_as(&w, "T02", "bad.txt");
    assert!(step_by(&w, &m, &mut None));
    let again = hand_in_as(&w, "T02", "bad2.txt");
    let tree = w.root.with_file_name("later");
    let at = tree.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    commit(&tree, "bad2.txt", "reworded\n");
    let later = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &later]);
    assert!(step_by(&w, &m, &mut None));
    let awaited = crate::tripwire::awaiting(&crate::log::read(&w.common).to_vec());
    assert_eq!(awaited.len(), 1, "{awaited:?}");
    assert_eq!(awaited[0].changes, [again, later]);
    assert!(!holds(&w, &w.tip(STAGING), "bad2.txt"));
}

// The held change's revert would reach past its own files, so nothing is reverted: the tier says so and names no revert, and its owed
// line names the arbiter's trigger. This test catches a hold worded as an ejection by an empty revert.
#[test]
fn a_held_change_whose_revert_reaches_too_far_is_said_to_stand_on_staging() {
    let w = world("check-pin-on-top");
    let m = ByFile::new(&["bad.txt", "bad2.txt"]);
    hand_in_as(&w, "T02", "bad.txt");
    assert!(step_by(&w, &m, &mut None));
    let again = hand_in_as(&w, "T02", "bad2.txt");
    let tree = w.root.with_file_name("later");
    let at = tree.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    std::fs::write(tree.join("swept.txt"), "swept\n").unwrap();
    git(&tree, &["add", "swept.txt"]);
    commit(&tree, "bad2.txt", "swept\n");
    let tip = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    assert!(step_by(&w, &m, &mut None));
    assert_eq!(w.tip(STAGING), tip);
    let owed: Vec<Value> = of(&w, "owed")
        .into_iter()
        .filter(|l| l["change"] == again.as_str())
        .collect();
    assert_eq!(owed.len(), 1, "{owed:?}");
    let said = owed[0]["line"].as_str().unwrap();
    assert!(
        said.contains("nothing reverted: it stands on staging"),
        "{said}"
    );
    assert!(!said.contains("ejected from staging"), "{said}");
    assert_eq!(owed[0]["held"], "ask:lane-461-T02");
    let asked = std::fs::read_to_string(w.common.join("asked")).unwrap();
    assert!(asked.contains("SUBJECT=lane-461-T02"), "{asked}");
    let awaited = crate::tripwire::awaiting(&crate::log::read(&w.common).to_vec());
    assert_eq!(awaited[0].changes, [again]);
}

// A second pin whose revert cannot be made: the round arbiter is asked as for one reverted, and the owed line does not say it was. The
// change stands on `staging`, so the tier's snapshots stop short of it until the ruling's repair is in.
#[test]
fn a_second_pin_whose_revert_cannot_be_made_is_held_for_the_arbiter_where_it_stands() {
    let w = world("check-pin-cannot");
    let m = ByFile::new(&["bad.txt", "bad2.txt"]);
    hand_in_as(&w, "T02", "bad.txt");
    assert!(step_by(&w, &m, &mut None));
    let again = hand_in_as(&w, "T02", "bad2.txt");
    // main's own change to the same file, merged after it: no revert of the change can be made
    let side = w.root.with_file_name("side");
    let path = side.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &path, &again],
    );
    commit(&side, "bad2.txt", "main's own\n");
    let own = git(&side, &["rev-parse", "HEAD"]);
    git(&side, &["checkout", "-q", "--detach", &again]);
    git(&side, &["merge", "-q", "--no-ff", "-m", "take main", &own]);
    git(&side, &["update-ref", STAGING, "HEAD"]);
    let tip = w.tip(STAGING);
    step_by(&w, &m, &mut None);
    assert_eq!(w.tip(STAGING), tip);
    assert_eq!(crate::repairs::read(&w.common).len(), 1);
    let ejects = of(&w, "eject");
    let held = ejects
        .iter()
        .find(|l| l["change"] == again.as_str())
        .unwrap();
    assert_eq!(held["arbiter"], "ask:lane-461-T02", "{held}");
    assert_eq!(
        crate::tripwire::awaiting(&crate::log::read(&w.common))[0].changes,
        [again.clone()]
    );
    assert!(w.common.join("asked").exists());
    let owed = lines(&w.common);
    let said = owed
        .iter()
        .find(|l| l["event"] == "owed" && l["change"] == again.as_str())
        .unwrap();
    let said = said["line"].as_str().unwrap();
    assert!(
        said.contains("nothing reverted: it stands on staging"),
        "{said}"
    );
    assert!(!said.contains("by the revert"), "{said}");
    // a later hand-in is not charged and does not take develop past the change
    let before = w.tip(DEVELOP);
    hand_in_as(&w, "T03", "good.txt");
    step_by(&w, &m, &mut None);
    assert_eq!(of(&w, "eject").len(), ejects.len());
    assert_eq!(w.tip(DEVELOP), before);
}
