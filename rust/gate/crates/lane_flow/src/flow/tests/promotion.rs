// THE PROMOTION: the correctness tier's promotion moves `develop` to the hand-in, and no commit of its own changes a tracked file - a merge
// it makes adds no change of its own - so the box is ticked on `develop` because the hand-in's commit is there, and the task's state has
// one writer.

use std::path::Path;

use karo_gate_core::ci::fixtures::git;

use super::{ask, handed, World, DEVELOP, SPEC, STAGING};
use crate::run::bare::fake;

// The file of 901's blocking task, finished.
const BLOCKING: &str = "specs/open/features/901-b/tasks/closed/F901.T01.md";

// 901's tasks in the lane's tree `lane`: the blocking T01 finished, T09 open, so its close is not asked.
fn blocking_ticked(lane: &Path) {
    let spec = "specs/open/features/901-b";
    karo_gate_core::ci::fixtures::tasks(lane, spec, &["T09 a later one"]);
    karo_gate_core::ci::fixtures::tasks_done(lane, spec, &["T01 [blocking] the lane is broken"]);
}

// The one walk of a plain hand-in through promotion. QUEUED FOR ONE STAGE AT A TIME: `make lane` reads the hand-in as promotion's until the
// promotion moves `develop` to it, and as validation's from then on. ONE RUNNER STOPPED, THE OTHER'S WORK GOES ON: validation's runner is
// stopped while the promotion checks its snapshot, and `develop` still moves to the hand-in. One command that ended both would throw the
// check in flight away.
#[test]
fn a_promotion_adds_no_change_of_its_own_outlives_validation_s_stop_and_passes_the_wait_on() {
    let w = World::new("flow-promotion");
    let waits = || ask(&["status"], &w.root).stdout;
    handed(&w.hand_in());
    let hand_in = w.tip(STAGING);
    let said = waits();
    assert!(said.contains(", 1 waiting (1 for promotion)\n"), "{said}");
    // a stand-in for each runner's process; the promotion itself runs here
    fake(&w.common, crate::locks::LOCK);
    fake(&w.common, karo_gate_lane_base::check_lock::LOCK);
    let moved = w.promote_during(&|| validation_alone_stops(&w));
    let _ = ask(&["stop", "--now", "--tier", "check"], &w.root);
    assert!(moved);
    let said = waits();
    assert!(said.contains(", 1 waiting (1 for validation)\n"), "{said}");
    let develop = w.tip(DEVELOP);
    // develop holds the hand-in
    git(
        &w.root,
        &["merge-base", "--is-ancestor", &hand_in, &develop],
    );
    // and no commit of the promotion's own changes a tracked file: develop's tree is the hand-in's
    let own = git(&w.root, &["diff", "--name-only", &hand_in, &develop]);
    assert_eq!(own, "", "the promotion's own change on develop");
    // the box ticked on develop, by the hand-in's own commit
    assert!(w.ticked_at(&develop, "T01"), "{}", w.tasks_at(&develop));
    assert!(w.ticked_at(&hand_in, "T01"), "{}", w.tasks_at(&hand_in));
}

// A stop that names no tier, asked while the promotion's check runs, stops nothing and names that check; validation's own stop ends its
// runner alone.
fn validation_alone_stops(w: &World) {
    let asked = ask(&["stop", "--now"], &w.root);
    assert_eq!(asked.code, 2);
    let words = &asked.stderr;
    assert!(words.contains("TIER=check, promotion: check-"), "{words}");
    assert!(
        words.contains(" (checking), 0 min in: thrown away"),
        "{words}"
    );
    assert!(crate::locks::held(&w.common));
    let said = ask(&["stop", "--now", "--tier", "lane"], &w.root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!crate::locks::held(&w.common));
    assert!(karo_gate_lane_base::check_lock::holder(&w.common).is_some());
}

// HAND-INS BUILT ON AN EJECTED CHANGE: T01 is ejected and its repair not yet in. Documents alone, their tree's base holding T01 and not the
// revert, are promoted at the next step and hold nothing after them. Code so built waits for the repair and holds `develop`, so the builder
// that holds the repair is on the critical path - its tree's builds take the critical slot - and a builder that holds another task is not.
#[test]
fn documents_built_on_an_ejected_change_are_promoted_and_code_waits_for_the_repair_s_builder() {
    use karo_lane::lane_log::promotion::awaited;
    let w = World::new("flow-promotion-awaited");
    let before = w.tip(DEVELOP);
    let repair = super::repair::ejected(&w);
    let change = w.tip(&format!("{STAGING}^"));
    super::repair::held_as(&w, (super::FEATURE, "T01"), Some(&repair));
    let told = built_on(&w, &change, "docs/flow.md");
    assert!(w.promote(), "the snapshot runs");
    assert_ne!(w.tip(DEVELOP), before);
    git(&w.root, &["merge-base", "--is-ancestor", &told, DEVELOP]);
    assert_eq!(
        awaited(&w.common, &w.tree),
        None,
        "nothing waits for it yet"
    );
    let before = w.tip(DEVELOP);
    built_on(&w, &change, "notes/more.txt");
    w.promote();
    assert_eq!(w.tip(DEVELOP), before, "promotion waits");
    assert_eq!(awaited(&w.common, &w.tree), Some(repair));
    super::repair::held_as(&w, (super::FEATURE, "T02"), None);
    assert_eq!(awaited(&w.common, &w.tree), None);
}

// `files` committed onto `staging` in the lane's tree: the commit.
pub(super) fn onto_staging(w: &World, files: &[&str], subject: &str) -> String {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    for f in files {
        karo_gate_core::ci::fixtures::put(&lane, f, &format!("{subject}\n"));
    }
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", subject]);
    let sha = git(&lane, &["rev-parse", "HEAD"]);
    git(&lane, &["update-ref", STAGING, &sha]);
    sha
}

// `file` on `staging` as T01's answer to the repair `of`: the commit.
fn answering(w: &World, file: &str, of: &serde_json::Value) -> String {
    let fix = onto_staging(w, &[file], "900 T01 repair: the red mended on top");
    let done = serde_json::json!({"utc": "2026-12-20T06:17:42Z", "event": "done", "tree": "t", "detail": "900 T01", "commit": fix,
        "repair_of": of, "base": "staged"});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{text}{done}\n")).unwrap();
    fix
}

// The check: red while T01's work stands without its fix.
fn red_unfixed(tree: &Path, _: &str) -> i32 {
    i32::from(tree.join(super::WORK).exists() && !tree.join("notes/fix.txt").exists())
}

// T01 red with a sweep over its file, which keeps its revert from being made: the world, and the repair filed on top.
fn fixed_on_top(tag: &str) -> (World, serde_json::Value) {
    let w = World::new(tag);
    w.review_t01();
    handed(&w.hand_in());
    onto_staging(&w, &[super::WORK, "notes/other.txt"], "477 T580: the sweep");
    assert!(w.promote_by(&red_unfixed));
    let entries = karo_lane::lane_log::write::repairs(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["why"], "on-top");
    let repair = entries[0]["repair"].clone();
    (w, repair)
}

// A RED CHANGE WHOSE REVERT CANNOT BE MADE: T01 is red, a sweep over its file keeps its revert from being made, and its repair is filed on
// top. `develop` stands, nothing run and no other change ejected, until that repair is in; then the whole of `staging` is promoted.
#[test]
fn promotion_waits_for_the_repair_of_a_red_change_it_could_not_revert() {
    let (w, repair) = fixed_on_top("flow-promotion-on-top");
    let before = w.tip(DEVELOP);
    onto_staging(&w, &["notes/later.txt"], "900 T02: a later hand-in");
    assert!(
        !w.promote_by(&red_unfixed),
        "nothing is run before the repair"
    );
    assert_eq!(w.tip(DEVELOP), before);
    let said = ask(&["status"], &w.root).stdout;
    assert!(
        said.contains("is red and could not be reverted; it waits for repair"),
        "{said}"
    );
    let fix = answering(&w, "notes/fix.txt", &repair);
    assert!(w.promote_by(&red_unfixed));
    assert_eq!(w.tip(DEVELOP), fix);
    let entries = karo_lane::lane_log::write::repairs(&w.common);
    assert_eq!(entries.len(), 1, "nothing else ejected");
}

// ITS REPAIR EJECTED, AND THAT ONE ANSWERED MOOT: the first repair leaves T01 red and is ejected, the mend reaches `staging` under no
// repair's name, and `make repair-moot C=` answers the ejected repair. `develop` then moves to the mend; else it would stand for ever.
#[test]
fn promotion_goes_on_once_the_ejected_repair_of_such_a_change_is_answered_moot() {
    let (w, repair) = fixed_on_top("flow-promotion-on-top-moot");
    let vain = answering(&w, "notes/vain.txt", &repair);
    assert!(w.promote_by(&red_unfixed));
    let entries = karo_lane::lane_log::write::repairs(&w.common);
    assert_eq!(entries.len(), 2, "{entries:?}");
    let mend = onto_staging(&w, &["notes/fix.txt"], "900 T02: the mend");
    let before = w.tip(DEVELOP);
    assert!(!w.promote_by(&red_unfixed));
    assert_eq!(w.tip(DEVELOP), before, "promotion waits");
    let why = Some("mended on staging");
    let now = "2026-12-24T19:00:00Z";
    let said = crate::moot::moot_change(&w.common, Some(&vain), why, now);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(w.promote_by(&red_unfixed));
    assert_eq!(w.tip(DEVELOP), mend);
}

// ITS REPAIR ANSWERED MOOT, A `[blocking]` HAND-IN BEFORE THE MEND, an earlier red's mend before both: the next snapshot is not cut at
// the blocking hand-in, short of the mend, where it would be red in the same tests again (check-4052, 2026-12-26).
#[test]
fn promotion_is_not_cut_at_a_blocking_hand_in_short_of_the_mend_of_a_red_answered_moot() {
    let (w, repair) = fixed_on_top("flow-promotion-moot-blocking");
    let sweep = w.tip(STAGING);
    let earlier = serde_json::json!({"utc": "2026-12-25T23:57:51Z", "event": "recheck", "tier": "check", "id": "check-0",
        "snapshot": w.tip(&format!("{STAGING}^")), "repair": null, "staging": sweep, "code": 0});
    added(&crate::log::path(&w.common), &earlier);
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    blocking_ticked(&lane);
    let blocking = onto_staging(&w, &[], "901 T01: the blocking work");
    let done = serde_json::json!({"utc": "2026-12-26T00:08:31Z", "event": "done", "tree": "t", "detail": "901 T01",
        "commit": blocking, "handed_in": true, "base": "staged"});
    added(&w.common.join(karo_text::names::POOL_LOG), &done);
    let mend = onto_staging(&w, &["notes/fix.txt"], "the red's tests mended");
    let now = "2026-12-26T00:28:00Z";
    let said = crate::moot::moot(&w.common, repair.as_str(), Some("mended on staging"), now);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(w.promote_by(&red_unfixed));
    let log = crate::log::read(&w.common).to_vec();
    let last = log.iter().rfind(|l| l["event"] == "snapshot").unwrap();
    assert_eq!(last["snapshot"], mend.as_str(), "{last}");
    assert!(last["first"].is_null(), "{last}");
    assert_eq!(w.tip(DEVELOP), mend);
}

// `line` added at the end of the log `file`.
pub(super) fn added(file: &Path, line: &serde_json::Value) {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    std::fs::write(file, format!("{text}{line}\n")).unwrap();
}

// A hand-in of `file` on `staging`, T02's, its tree's base holding the ejected `change` and not the revert.
fn built_on(w: &World, change: &str, file: &str) -> String {
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    karo_gate_core::ci::fixtures::put(&w.tree, file, "the flow, told\n");
    git(&w.tree, &["add", file]);
    git(&w.tree, &["commit", "-qm", "900 T02: the flow told"]);
    let told = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &told]);
    let done = serde_json::json!({"utc": "2026-12-19T02:06:00Z", "event": "done", "tree": "t", "detail": "900 T02", "commit": told,
        "handed_in": true, "base": "staged", "built_on": [change]});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{text}{done}\n")).unwrap();
    told
}

// MAIN IN CONFLICT WITH `staging`: the tier files the taking's repair and goes on promoting, so its builder is on the critical path only
// once the lane declines to form a batch for that main.
#[test]
fn the_builder_of_main_s_conflict_is_on_the_critical_path_once_validation_stands_for_it() {
    use karo_lane::lane_log::{promotion::awaited, write};
    let w = World::new("flow-promotion-main-conflict");
    let lane = w.lane();
    let edit = |text: &str| {
        std::fs::write(lane.join("a.txt"), text).unwrap();
        git(&lane, &["commit", "-qam", text]);
    };
    edit("main's own");
    git(&lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.root, &["fetch", "-q", "origin"]);
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    edit("staging's own");
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    assert!(w.promote(), "promotion goes on without main");
    let entries = write::repairs(&w.common);
    let repair = entries[0]["repair"].as_str().unwrap().to_owned();
    super::repair::held_as(&w, ("main", &repair), Some(&repair));
    assert_eq!(awaited(&w.common, &w.tree), None, "nothing waits for it");
    let main = w.tip("origin/main");
    let why = format!("a taking of origin/main {} is in flight", &main[..10]);
    let line = serde_json::json!({"why": why, "at": 1.0});
    write::append(&w.common, "2026-12-20T01:43:06Z", "declines", &line).unwrap();
    assert_eq!(awaited(&w.common, &w.tree), Some(repair));
}

// A RED MENDED ON `staging` WHILE IT IS BISECTED: a hand-in that mends the red, its subject naming the snapshot, arrives during the first
// prefix; the search ends there, nothing ejected, and the next snapshot holds both and moves `develop`.
#[test]
fn a_red_mended_by_a_hand_in_during_its_bisection_ejects_nothing_and_the_next_snapshot_is_green() {
    let w = World::new("flow-promotion-mended");
    handed(&w.hand_in());
    let lane = w.lane();
    let put = |file: &str, subject: &str| {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        karo_gate_core::ci::fixtures::put(&lane, file, "later\n");
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
        git(&lane, &["rev-parse", "HEAD"])
    };
    put("notes/two.txt", "900: a second change");
    put("notes/three.txt", "900: a third change");
    let runs = std::cell::Cell::new(0);
    let red = |tree: &Path, _: &str| {
        runs.set(runs.get() + 1);
        if runs.get() == 2 {
            let fix = put("notes/fix.txt", "900 T02: check-1's red mended");
            let done = serde_json::json!({"utc": "2026-12-20T09:42:53Z", "event": "done", "tree": "t", "detail": "900 T02",
                "commit": fix, "handed_in": true, "base": "staged"});
            let log = w.common.join(karo_text::names::POOL_LOG);
            let text = std::fs::read_to_string(&log).unwrap_or_default();
            std::fs::write(&log, format!("{text}{done}\n")).unwrap();
        }
        i32::from(tree.join(super::WORK).exists() && !tree.join("notes/fix.txt").exists())
    };
    assert!(w.promote_by(&red));
    assert_eq!(runs.get(), 2, "the snapshot and one prefix");
    assert!(w.ticked_at(STAGING, "T01"), "T01 not ejected");
    assert!(w.promote_by(&red));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    assert!(karo_lane::lane_log::write::repairs(&w.common).is_empty());
}

// A CHANGE AT FAULT GOES ON WITH ITS MEND: a commit that names nothing rewrites the red change's file during the last prefix. The change is
// tried with it before it is ejected, so both stand on `staging` and reach `develop` by the next snapshot.
#[test]
fn a_change_at_fault_is_tried_with_a_later_mend_of_its_file_before_it_is_ejected() {
    let w = World::new("flow-promotion-beside");
    handed(&w.hand_in());
    let lane = w.lane();
    let put = |file: &str, text: &str| {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        karo_gate_core::ci::fixtures::put(&lane, file, text);
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", "900: a later change"]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
    };
    put("notes/two.txt", "bad\n");
    let mended = std::cell::Cell::new(false);
    let red = |tree: &Path, _: &str| {
        if !mended.replace(true) {
            put("notes/two.txt", "good\n");
        }
        let text = std::fs::read_to_string(tree.join("notes/two.txt"));
        i32::from(text.is_ok_and(|t| t == "bad\n"))
    };
    assert!(!w.promote_by(&red) || w.tip(DEVELOP) != w.tip(STAGING));
    assert!(karo_lane::lane_log::write::repairs(&w.common).is_empty());
    assert!(w.promote_by(&red));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// A HAND-IN WHOSE OWN RED A LATER CHANGE CURES: T01's work fails one test until a later change mends it, and the change between them fails
// another, the snapshot's. The bisection goes past T01, the other change is ejected, and T01 is promoted.
#[test]
fn a_hand_in_red_alone_in_a_test_the_batch_cures_is_not_blamed_for_the_snapshot_s_red() {
    let w = World::new("flow-promotion-cured");
    handed(&w.hand_in());
    let lane = w.lane();
    for (file, subject) in [
        ("notes/bad.txt", "900: a change red for good"),
        ("notes/cure.txt", "900: T01's own red mended"),
    ] {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        karo_gate_core::ci::fixtures::put(&lane, file, "later\n");
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
    }
    let red = |tree: &Path, _: &str| {
        let has = |f: &str| tree.join(f).exists();
        let mut said = String::new();
        if has(super::WORK) && !has("notes/cure.txt") {
            said.push_str("thread 'cured' panicked at gate/x/src/cured.rs:1:1:\n");
        }
        if has("notes/bad.txt") {
            said.push_str("thread 'bad' panicked at gate/x/src/bad.rs:1:1:\n");
        }
        (i32::from(!said.is_empty()), said)
    };
    assert!(w.promote_saying(&red));
    w.promote_saying(&red);
    let log = crate::log::read(&w.common).to_vec();
    assert!(w.ticked_at(STAGING, "T01"), "T01 not ejected: {log:#?}");
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING), "{log:#?}");
    let held = git(&w.root, &["ls-tree", "-r", "--name-only", DEVELOP]);
    assert!(held.lines().any(|f| f == super::WORK), "{held}");
    assert!(!held.lines().any(|f| f == "notes/bad.txt"), "{held}");
}

// A `[blocking]` HAND-IN BUILT ON A CHANGE BEFORE IT, in a snapshot another change turns red. Run on the prefixes that lack what it was
// built on, it is red for that alone: the red change is ejected, and the blocking one is promoted.
#[test]
fn a_blocking_hand_in_is_not_blamed_on_a_prefix_that_lacks_what_it_was_built_on() {
    promoted_but_the_red_change("flow-promotion-cure-base", false);
}

// The same where `develop` holds the red the blocking hand-in mends, so that a prefix without it is red too: the hand-in such a prefix
// ends at is not ejected for either.
#[test]
fn a_hand_in_red_for_a_blocking_one_s_sake_with_it_and_without_it_is_promoted() {
    promoted_but_the_red_change("flow-promotion-cure-twice", true);
}

// A hand-in, what the blocking work uses, a red change and the blocking work, promoted: all but the red change is on `develop`. `mends`,
// a tree without the blocking work is red.
fn promoted_but_the_red_change(tag: &str, mends: bool) {
    let w = World::new(tag);
    handed(&w.hand_in());
    let lane = w.lane();
    let put = |file: &str, text: &str, subject: &str| {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        karo_gate_core::ci::fixtures::put(&lane, file, text);
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
        git(&lane, &["rev-parse", "HEAD"])
    };
    // the bisection's first prefix ends here, before what the blocking work uses
    put("notes/more.txt", "m\n", "901: a sound change");
    let base = put("notes/base.txt", "b\n", "901: what the blocking work uses");
    put("notes/bad.txt", "b\n", "901: a change red for good");
    blocking_ticked(&lane);
    let blocking = put("notes/blocks.txt", "b\n", "901 T01: the blocking work");
    let done = serde_json::json!({"utc": "2026-12-24T00:00:00Z", "event": "done", "tree": "t", "detail": "901 T01",
        "commit": blocking, "handed_in": true, "base": "staged", "built_on": [base]});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{text}{done}\n")).unwrap();
    let red = |tree: &Path, _: &str| {
        let has = |f: &str| tree.join(f).exists();
        let absent = has(BLOCKING) && !has("notes/base.txt");
        let unmended = mends && !has(BLOCKING);
        i32::from(has("notes/bad.txt") || absent || unmended)
    };
    w.promote_by(&red);
    w.promote_by(&red);
    let log = crate::log::read(&w.common).to_vec();
    let alone = |l: &serde_json::Value| l["event"] == "run" && l["alone"] == true;
    assert!(log.iter().any(alone), "{log:#?}");
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING), "{log:#?}");
    let held = git(&w.root, &["ls-tree", "-r", "--name-only", DEVELOP]);
    let has = |f: &str| held.lines().any(|l| l == f);
    assert!(
        has(BLOCKING) && has("notes/base.txt") && has("notes/more.txt"),
        "{held}"
    );
    assert!(has(super::WORK), "the first hand-in: {held}");
    assert!(!has("notes/bad.txt"), "{held}");
}

// A `[blocking]` HAND-IN THAT WAITS for the repair of an ejected change it was built on, `develop` red in what it mends. The snapshot is
// cut before it and is red for that: the sound hand-in there is not ejected, and is promoted with the blocking one once the repair is in.
#[test]
fn a_hand_in_before_a_blocking_one_that_waits_is_not_blamed_for_the_red_it_mends() {
    let w = World::new("flow-promotion-cure-waits");
    handed(&w.hand_in());
    let sound = w.tip(STAGING);
    let bad = onto_staging(&w, &["notes/bad.txt"], "901: a change red for good");
    let lane = w.lane();
    blocking_ticked(&lane);
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "901 T01: the blocking work"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    let done = |detail: &str, commit: &str, on: &[&str]| {
        let line = serde_json::json!({"utc": "2026-12-24T00:00:00Z", "event": "done", "tree": "t", "detail": detail,
            "commit": commit, "handed_in": true, "base": "staged", "built_on": on});
        let log = w.common.join(karo_text::names::POOL_LOG);
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(&log, format!("{text}{line}\n")).unwrap();
    };
    done("901 T02", &bad, &[]);
    done("901 T01", &w.tip(STAGING), &[&bad]);
    let red = |tree: &Path, _: &str| {
        let has = |f: &str| tree.join(f).exists();
        i32::from(has("notes/bad.txt") || !has(BLOCKING))
    };
    w.promote_by(&red);
    let ejected = || -> Vec<serde_json::Value> {
        let log = crate::log::read(&w.common).to_vec();
        let of = log.into_iter().filter(|l| l["event"] == "eject");
        of.map(|l| l["change"].clone()).collect()
    };
    assert_eq!(ejected(), [bad.as_str()], "not the sound {sound}");
    let fix = onto_staging(&w, &["notes/good.txt"], "901 T02: the red change again");
    done("901 T02", &fix, &[]);
    w.promote_by(&red);
    assert_eq!(ejected(), [bad.as_str()]);
    assert_eq!(w.tip(DEVELOP), fix);
    git(&w.root, &["merge-base", "--is-ancestor", &sound, DEVELOP]);
}

// A RED OF `develop`'S OWN THAT NAMES NO TEST, with no hand-in to mend it: no sound hand-in is ejected, `develop`'s repair is filed, and its
// hand-in promotes them all.
#[test]
fn a_hand_in_is_not_blamed_for_a_silent_red_develop_has_itself() {
    let w = World::new("flow-promotion-develop-red");
    handed(&w.hand_in());
    let sound = w.tip(STAGING);
    let start = w.tip(DEVELOP);
    onto_staging(&w, &["notes/second.txt"], "901: a second sound change");
    let red = |tree: &Path, _: &str| i32::from(!tree.join("notes/mended.txt").exists());
    w.promote_by(&red);
    let log = crate::log::read(&w.common).to_vec();
    assert!(log.iter().all(|l| l["event"] != "eject"), "{log:?}");
    assert_eq!(w.tip(DEVELOP), start);
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["why"], "develop");
    let fix = answering(&w, "notes/mended.txt", &repairs[0]["repair"]);
    w.promote_by(&red);
    assert_eq!(w.tip(DEVELOP), fix);
    git(&w.root, &["merge-base", "--is-ancestor", &sound, DEVELOP]);
}

// A SHELL CHECK'S FINDING THAT `develop` HOLDS ITSELF, in a file a hand-in edits: the record places it on that hand-in, which is not
// ejected. `develop`'s repair is filed, and its hand-in promotes them both.
#[test]
fn a_hand_in_is_not_blamed_for_a_finding_develop_holds_in_a_file_it_edits() {
    let w = World::new("flow-promotion-develop-finding");
    handed(&w.hand_in());
    let start = w.tip(DEVELOP);
    let sound = onto_staging(&w, &["scripts/tool.sh"], "901: a sound edit of the script");
    let red = |tree: &Path, _: &str| {
        if tree.join("notes/mended.txt").exists() {
            return (0, String::new());
        }
        let said = "pipe-race: scripts/tool.sh:6: x\nhooks-test FAILED: pipe-race\n";
        (2, said.to_owned())
    };
    w.promote_check("hooks-changed", &red);
    let log = crate::log::read(&w.common).to_vec();
    let placed = log.iter().find(|l| l["event"] == "attribute").unwrap();
    assert_eq!(placed["how"], "record");
    assert!(log.iter().all(|l| l["event"] != "eject"), "{log:?}");
    assert_eq!(w.tip(DEVELOP), start);
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["why"], "develop");
    let fix = answering(&w, "notes/mended.txt", &repairs[0]["repair"]);
    w.promote_check("hooks-changed", &red);
    assert_eq!(w.tip(DEVELOP), fix);
    git(&w.root, &["merge-base", "--is-ancestor", &sound, DEVELOP]);
}

// A FINDING AN EARLIER HAND-IN BROUGHT, in a file only a later one edits: the record places it on the later one, which is spared and stays
// on `staging`; the earlier one is ejected.
#[test]
fn a_hand_in_is_not_blamed_for_a_finding_an_earlier_one_brought_in_a_file_it_edits() {
    let w = World::new("flow-promotion-earlier-finding");
    handed(&w.hand_in());
    let rule = onto_staging(&w, &["notes/rule.txt"], "901: a check's rule altered");
    onto_staging(&w, &["scripts/tool.sh"], "901: a sound edit of the script");
    let red = |tree: &Path, _: &str| {
        if !tree.join("notes/rule.txt").exists() {
            return (0, String::new());
        }
        let said = "pipe-race: scripts/tool.sh:6: x\nhooks-test FAILED: pipe-race\n";
        (2, said.to_owned())
    };
    w.promote_check("hooks-changed", &red);
    let log = crate::log::read(&w.common).to_vec();
    let of = |event: &str| -> Vec<&serde_json::Value> {
        log.iter().filter(|l| l["event"] == event).collect()
    };
    assert_eq!(of("attribute")[0]["how"], "record");
    assert_eq!(of("spared").len(), 1, "{log:?}");
    let ejected: Vec<_> = of("eject").iter().map(|l| l["change"].clone()).collect();
    assert_eq!(ejected, [rule.as_str()], "{log:?}");
    let held = git(&w.root, &["ls-tree", "-r", "--name-only", STAGING]);
    assert!(held.lines().any(|f| f == "scripts/tool.sh"), "{held}");
}

// A PLAN STUB REPEATED ON `develop` AND `staging`: crossed changes can leave one stub several times, the same bytes, on both. A section put
// onto `develop` by `make develop-fix` while the next snapshot runs meets the snapshot's own beside it, and the green is promoted, the stub
// there once.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_green_is_promoted_over_a_plan_stub_repeated_on_both_sides() {
    let w = World::new("flow-promotion-repeated-stub");
    handed(&w.hand_in());
    let path = format!("{SPEC}/plan.md");
    let stub = "\n### T02 (<why>)\n\n- fill me\n";
    let planned = |on: &str, more: &str| {
        git(&w.tree, &["checkout", "-q", "--detach", on]);
        let text = format!("{}{}{more}", super::PLAN, stub.repeat(3));
        karo_gate_core::ci::fixtures::put(&w.tree, &path, &text);
        git(&w.tree, &["add", &path]);
        git(&w.tree, &["commit", "-qm", "900: a plan section"]);
        git(&w.tree, &["rev-parse", "HEAD"])
    };
    let staged = |more: &str| {
        let to = planned(STAGING, more);
        git(&w.root, &["update-ref", STAGING, &to]);
        to
    };
    staged("");
    let before = w.tip(DEVELOP);
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING), "the repeats on both");
    // what the look at finished tasks reads of a move (`pace/promotion.rs`)
    let lines = crate::log::read(&w.common);
    let moved = lines.iter().rfind(|l| l["event"] == "moved").unwrap();
    let ends = (moved["from"].as_str(), moved["snapshot"].as_str());
    assert_eq!(ends, (Some(&*before), Some(&*w.tip(STAGING))));
    let three = "\n### T03 (three)\n\n- the snapshot's\n";
    let snapshot = staged(three);
    assert!(w.promote_during(&|| {
        let four = "\n### T04 (four)\n\n- put there\n";
        let fix = staged(&format!("{three}{four}"));
        put_on_develop(&w, &fix, &planned(DEVELOP, four));
    }));
    let develop = w.tip(DEVELOP);
    git(
        &w.root,
        &["merge-base", "--is-ancestor", &snapshot, &develop],
    );
    let plan = git(&w.root, &["show", &format!("{develop}:{path}")]);
    let held = |head: &str| plan.matches(head).count();
    assert_eq!(
        ["### T02 (", "### T03 (", "### T04 ("].map(held),
        [1, 1, 1],
        "{plan}"
    );
}

// `c`, the change `fix` of `staging` on `develop`'s tip, put onto `develop` as `make develop-fix` puts it.
fn put_on_develop(w: &World, fix: &str, c: &str) {
    let d = w.tip(DEVELOP);
    let (swap, _) = karo_gate_land_filing::fast_track::put(&w.root, &d, fix, c).unwrap();
    assert!(matches!(swap, karo_gate_land_base::branches::Swap::Moved));
}

// A `[blocking]` HAND-IN WITH A MECHANISM NO AUDIT ENTRY NAMES: promoted onto `develop`, and not offered to main by the direct route, which
// asks the audit register first; with its entry in, the route comes to its push (this world's refuses every one).
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing.
#[test]
fn a_blocking_hand_in_with_no_audit_entry_is_promoted_and_kept_off_main() {
    let w = World::new("flow-direct-audit");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    karo_gate_core::ci::fixtures::tasks(&lane, "specs/open/features/901-b", &["T09 a later one"]);
    let blocking = |task: &str, file: &str, text: &str| {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        // T01's file stays beside T02's, so that the route still reads it as blocking
        let done = format!("{task} [blocking] the lane is broken");
        karo_gate_core::ci::fixtures::tasks_done(&lane, "specs/open/features/901-b", &[&done]);
        karo_gate_core::ci::fixtures::put(&lane, file, text);
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", &format!("901 {task}: the work")]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
        let done = serde_json::json!({"utc": "2026-12-25T00:00:00Z", "event": "done", "tree": "t",
            "detail": format!("901 {task}"), "commit": git(&lane, &["rev-parse", "HEAD"]), "handed_in": true});
        let log = w.common.join(karo_text::names::POOL_LOG);
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(&log, format!("{text}{done}\n")).unwrap();
        assert!(w.promote_by(&|_, _| 0));
        assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
        let lines = crate::log::read(&w.common).to_vec();
        let direct = lines.iter().rfind(|l| l["event"] == "direct").unwrap();
        assert_eq!(direct["pushed"], false);
        direct["why"].as_str().unwrap().to_owned()
    };
    let why = blocking("T01", ".claude/agents/new-check.md", "a\n");
    assert!(why.contains("new-check") && why.contains("audit"), "{why}");
    let entry = "---\nkind: adopted\ntitle: t\nfor: f\nmeasured: 2026-12-18\nmeasurement: m\ncommand: c\nfalsifier: f\nthreshold: t\ncost: c\nlast-audited: never\ncadence-days: 7\ncovers: .claude/agents/new-check.md\n---\nWhy.\n";
    let why = blocking("T02", "docs/process/audits/new-check.md", entry);
    assert!(why.contains("the flow test pushes nothing"), "{why}");
}

// A `[blocking]` HAND-IN BUILT ON AN ORDINARY ONE, ANOTHER `[blocking]` ONE AFTER IT: the first cannot go to main alone and is named
// `stuck`; the second is offered to main all the same (this world's push refuses every one).
// Asserts COVERAGE_FLOOR_FULL.direct_route_unasked.
#[test]
fn a_blocking_hand_in_that_cannot_go_to_main_alone_does_not_keep_back_the_next() {
    let w = World::new("flow-direct-passed-over");
    let lane = w.lane();
    let handed = |task: &str, tag: &str, file: &str, text: &str| {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        let done = format!("{task} {tag}the lane is broken");
        karo_gate_core::ci::fixtures::tasks_done(&lane, "specs/open/features/901-b", &[&done]);
        karo_gate_core::ci::fixtures::put(&lane, file, text);
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", &format!("901 {task}: the work")]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
        let commit = git(&lane, &["rev-parse", "HEAD"]);
        let done = serde_json::json!({"utc": "2026-12-28T00:00:00Z", "event": "done", "tree": "t",
            "detail": format!("901 {task}"), "commit": commit, "handed_in": true});
        let log = w.common.join(karo_text::names::POOL_LOG);
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(&log, format!("{text}{done}\n")).unwrap();
        commit
    };
    let promoted = || {
        assert!(w.promote_by(&|_, _| 0));
        assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
        let lines = crate::log::read(&w.common).to_vec();
        lines
            .iter()
            .rfind(|l| l["event"] == "direct")
            .unwrap()
            .clone()
    };
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    karo_gate_core::ci::fixtures::tasks(&lane, "specs/open/features/901-b", &["T09 a later one"]);
    handed("T01", "", "both.txt", "a\n");
    let built_on = handed("T02", "[blocking] ", "both.txt", "a\nb\n");
    let l = promoted();
    assert_eq!(l["stuck"], serde_json::json!([built_on]), "{l}");
    assert!(l["picked"].is_null(), "{l}");
    handed("T03", "[blocking] ", "alone.txt", "c\n");
    let l = promoted();
    assert_eq!(l["stuck"], serde_json::json!([built_on]), "{l}");
    assert!(l["picked"].is_string(), "{l}");
    let why = l["why"].as_str().unwrap();
    assert!(why.contains("the flow test pushes nothing"), "{why}");
}

// A HAND-IN THAT CLOSES ANOTHER FEATURE BY ITS STATUS LINE is handed in unasked, and held at the promotion, which names it: `develop` stays
// until that feature's report is on `staging`.
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_hand_in_that_closes_another_feature_with_no_report_is_held_at_the_promotion_and_named() {
    let w = World::new("flow-promotion-closes");
    let was = w.tip(DEVELOP);
    let (spec, report) = (
        "specs/open/features/901-shut/spec.md",
        "specs/closed/features/901-shut/report.md",
    );
    let shut = "# Shut\n\n**Status**: Done 2026-12-22 (900 T01)\n\n**Affects**: tooling\n";
    karo_gate_core::ci::fixtures::put(&w.tree, spec, shut);
    handed(&w.hand_in());
    let hand_in = w.tip(STAGING);
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), was);
    assert_eq!(w.tip(STAGING), hand_in, "nothing ejected");
    let lines = crate::log::read(&w.common).to_vec();
    let owed = lines.iter().rfind(|l| l["event"] == "owed").unwrap();
    let line = owed["line"].as_str().unwrap();
    let by = format!(
        "specs/closed/features/901-shut closed by {} (",
        &hand_in[..10]
    );
    for part in [by.as_str(), "901-shut has no report.md"] {
        assert!(line.contains(part), "{part}: {line}");
    }
    onto_staging(&w, &[report], "901: its report");
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// THE TESTS LEFT UNRUN: `develop`'s kept tool does not know `rust test`'s words, and promotion compiles none. The hand-in is promoted all the
// same, the session is owed one line, and the next promotion tests from where `develop` stood before it.
#[test]
fn a_hand_in_promoted_with_its_tests_left_is_tested_by_the_next_promotion() {
    let w = World::new("flow-promotion-untested");
    let before = w.tip(DEVELOP);
    handed(&w.hand_in());
    let left = "karo-gate.sh: not run in promotion: 'rust test --own develop' - develop's kept karo-rust has no \"--own\"\n";
    w.promote_check("rust-changed", &|_, _| (0, left.to_owned()));
    let first = w.tip(DEVELOP);
    assert_ne!(first, before);
    let owed = crate::log::read(&w.common);
    let owed: Vec<_> = owed.iter().filter(|l| l["why"] == "untested").collect();
    assert_eq!(owed.len(), 1, "{owed:?}");
    onto_staging(&w, &["notes/next.txt"], "the next change");
    let asked = std::cell::RefCell::new(Vec::new());
    w.promote_check("rust-changed", &|_, target| {
        asked.borrow_mut().push(target.to_owned());
        (0, String::new())
    });
    assert_eq!(
        asked.into_inner(),
        [format!("rust-changed RUST_OWN={before}")]
    );
    assert_ne!(w.tip(DEVELOP), first);
}

// RED A SECOND TIME, ITS REVERT TOO WIDE: T01 was ejected red before, so the tripwire holds it for the round arbiter, and a sweep over its
// file keeps its revert from being made. `staging` stands, no repair is filed, and the status line says promotion stuck, not rechecking.
#[test]
fn a_held_red_change_that_nothing_reverted_reads_as_stuck_on_the_arbiter() {
    let w = World::new("flow-promotion-held-on-top");
    w.review_t01();
    handed(&w.hand_in());
    let before = "1".repeat(40);
    let add = |log: &Path, line: serde_json::Value| {
        let text = std::fs::read_to_string(log).unwrap_or_default();
        std::fs::create_dir_all(log.parent().unwrap()).unwrap();
        std::fs::write(log, format!("{text}{line}\n")).unwrap();
    };
    add(
        &w.common.join(karo_text::names::POOL_LOG),
        serde_json::json!({"utc": "2026-12-20T06:17:42Z", "event": "done", "handed_in": true, "detail": "900 T01", "commit": before}),
    );
    add(
        &crate::log::path(&w.common),
        serde_json::json!({"utc": "2026-12-20T06:18:42Z", "event": "eject", "batch": "lane-0", "change": before, "repair": null, "why": "red"}),
    );
    onto_staging(&w, &[super::WORK, "notes/other.txt"], "477 T580: the sweep");
    let tip = w.tip(STAGING);
    assert!(w.promote_by(&red_unfixed));
    assert_eq!(w.tip(STAGING), tip);
    assert!(karo_lane::lane_log::write::repairs(&w.common).is_empty());
    let line = ask(&["segment"], &w.root).stdout;
    assert!(
        line.contains("stuck - red left on staging: arbiter asked"),
        "{line}"
    );
}
