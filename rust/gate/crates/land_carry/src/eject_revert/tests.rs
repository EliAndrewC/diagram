// The ejection by a revert, on a scratch repository: a clean revert of one change among several with its record kept, a record file
// that a red was placed on reverted, a swap lost during the revert, a revert that meets a later hand-in and carries it back clean, one
// whose later hand-in cannot come back, and a revert that cannot be made.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, put};
use karo_lane::lane_log::write;
use karo_os::tempdir::TempDir;
use serde_json::Value;

use super::super::branches::STAGING;
use super::{eject, of_record, resting, Back, Ejected, Ejection, BETWEEN};
use crate::held::{asked, repo};

const NOW: &str = "2026-11-28T22:00:00Z";
// A month file of the review ledger's folder (`super::LEDGER`).
pub(super) const MONTH: &str = ".tooling/logs/review-ledger/2026-11.md";
const PLAN: &str = "specs/open/features/451-x/plan.md";
const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";

// A file of records that the ejected change and a later one each append to: the revert meets the later one, and the records' rule
// brings its record back.
pub(super) const NOTES: &str = "docs/notes.jsonl";
pub(super) const FIRST: &str = "{\"n\":1}\n";
pub(super) const WITH_C: &str = "{\"n\":1}\n{\"n\":2}\n";
pub(super) const WITH_L: &str = "{\"n\":1}\n{\"n\":2}\n{\"n\":3}\n";

struct World {
    dir: TempDir,
    root: PathBuf,
    tree: PathBuf,
}

impl World {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        Self::of(repo(tag), files)
    }

    // The clone at `root`, of the real git (`e2e`) or held in memory.
    fn of((dir, root): (TempDir, PathBuf), files: &[(&str, &str)]) -> Self {
        for (rel, text) in files {
            put(&root, rel, text);
        }
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "--allow-empty", "-m", "the world"]);
        git(&root, &["update-ref", STAGING, "HEAD"]);
        let tree = dir.join("tool");
        git(
            &root,
            &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
        );
        Self { dir, root, tree }
    }

    // Commits `files` on `staging`'s tip as a hand-in would, and returns the sha.
    fn on_staging(&self, subject: &str, files: &[(&str, &str)]) -> String {
        git(&self.tree, &["checkout", "-q", "--detach", STAGING]);
        for (rel, text) in files {
            if text.is_empty() {
                std::fs::remove_file(self.tree.join(rel)).unwrap();
            } else {
                put(&self.tree, rel, text);
            }
        }
        git(&self.tree, &["add", "-A"]);
        git(&self.tree, &["commit", "-qm", subject]);
        git(&self.tree, &["update-ref", STAGING, "HEAD"]);
        self.staging()
    }

    fn staging(&self) -> String {
        git(&self.root, &["rev-parse", STAGING])
    }

    // `path` as `rev` holds it, or None where `rev` lacks it.
    fn at(&self, rev: &str, path: &str) -> Option<String> {
        let out = asked(&self.root, &["show", &format!("{rev}:{path}")]);
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn common(&self) -> PathBuf {
        self.root.join(".git")
    }

    fn log(&self) -> Vec<Value> {
        karo_lane::lane_log::lines_of(&write::path(&self.common()))
    }

    fn repairs(&self) -> Vec<Value> {
        write::repairs(&self.common())
    }

    // Another writer moves `staging`, by an empty commit on its tip.
    fn race(&self) -> String {
        let old = self.staging();
        let new = git(
            &self.root,
            &[
                "commit-tree",
                &format!("{old}^{{tree}}"),
                "-p",
                &old,
                "-m",
                "another hand-in",
            ],
        );
        git(&self.root, &["update-ref", STAGING, &new, &old]);
        new
    }

    fn ejection(&self, change: &str) -> Ejection {
        Ejection {
            branch: STAGING.to_owned(),
            change: change.to_owned(),
            feature: "451-x".to_owned(),
            tasks: vec!["T2".to_owned()],
            snapshot: self.staging(),
            batch: "tier-1".to_owned(),
            why: "red".to_owned(),
            units: vec!["rust/c.rs test".to_owned()],
            attempt: "/attempts/tier-1-1.log".to_owned(),
            ..Ejection::default()
        }
    }
}

fn parent(w: &World, rev: &str) -> String {
    git(&w.root, &["rev-parse", &format!("{rev}^1")])
}

// A revert that moved the branch to `revert`, filed as `repair`, with the changes `with` reverted beside it.
fn reverted(revert: &str, repair: &str, with: Vec<Back>) -> Ejected {
    Ejected::Reverted {
        revert: revert.to_owned(),
        repair: repair.to_owned(),
        with,
    }
}

// The units of entry `n` of the repairs' file.
fn units(w: &World, n: usize) -> Vec<String> {
    serde_json::from_value(w.repairs()[n]["units"].clone()).unwrap()
}

fn events(w: &World) -> Vec<String> {
    w.log()
        .iter()
        .map(|l| l["event"].as_str().unwrap_or_default().to_owned())
        .collect()
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.record_stays.
#[test]
fn the_record_is_specs_and_the_ledger() {
    assert!(of_record(PLAN));
    assert!(of_record(MONTH));
    assert!(!of_record("dev/other.md"));
    assert!(!of_record("rust/specs/x.rs"));
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.record_stays.
#[test]
fn one_change_among_several_is_reverted_its_record_kept() {
    let w = World::new("eject-one", &[(MONTH, "| row |\n")]);
    w.on_staging("451 T1: a", &[("rust/a.rs", "fn a() {}\n")]);
    let c = w.on_staging(
        "451 T2: c",
        &[
            ("rust/c.rs", "fn c() {}\n"),
            (PLAN, "### T2\n\nthe plan\n"),
            (MONTH, "| row |\n| T2's row |\n"),
        ],
    );
    w.on_staging("451 T3: b", &[("rust/b.rs", "fn b() {}\n")]);
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let (revert, repair) = (w.staging(), "r1".to_owned());
    assert_eq!(got, Ok(reverted(&revert, &repair, Vec::new())));
    assert_eq!(parent(&w, &revert), tip, "the swap moved staging forward");
    assert_eq!(w.at(&revert, "rust/c.rs"), None, "the code reverted");
    assert!(w.at(&revert, "rust/a.rs").is_some() && w.at(&revert, "rust/b.rs").is_some());
    assert_eq!(w.at(&revert, PLAN), w.at(&tip, PLAN), "the plan kept");
    assert_eq!(w.at(&revert, MONTH), w.at(&tip, MONTH), "the ledger kept");
    let subject = git(&w.root, &["log", "-1", "--format=%B", &revert]);
    assert!(subject.contains("eject: revert 451-x T2") && subject.contains("of snapshot"));
    let r = &w.repairs()[0];
    assert_eq!(r["repair"], repair.as_str());
    assert_eq!(
        (r["kind"].as_str(), r["why"].as_str()),
        (Some("fix"), Some("red"))
    );
    assert_eq!(r["ejected"][0], c.as_str());
    assert_eq!(events(&w), ["revert", "eject"]);
    let log = w.log();
    assert_eq!(log[0]["reverted"], c.as_str());
    // the revert line does not name it under `change`, so the eject line stays the last that does
    assert!(log[0].get("change").is_none());
    assert_eq!(log[1]["change"], c.as_str());
    assert_eq!(log[1]["revert"], revert.as_str());
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), revert);
}

#[test]
fn an_ejection_under_an_entry_already_filed_files_none_its_eject_line_naming_that_entry() {
    // a later change ejected for the same red attaches to the one repair filed for it
    let w = World::new("eject-under", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let e = Ejection {
        why: "develop".to_owned(),
        repair: Some("r7".to_owned()),
        ..w.ejection(&c)
    };
    let got = eject(&w.tree, NOW, &e);
    assert_eq!(got, Ok(reverted(&w.staging(), "r7", Vec::new())));
    assert!(w.repairs().is_empty(), "no entry filed");
    let log = w.log();
    assert_eq!(events(&w), ["revert", "eject"]);
    assert_eq!(
        (log[1]["repair"].as_str(), log[1]["why"].as_str()),
        (Some("r7"), Some("develop"))
    );
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.record_stays.
#[test]
fn a_record_file_the_red_was_placed_on_is_reverted_too() {
    let w = World::new("eject-record-red", &[]);
    let before = w.at("HEAD", TASKS_MD).unwrap();
    let c = w.on_staging(
        "451 T2: c",
        &[
            ("rust/c.rs", "fn c() {}\n"),
            (TASKS_MD, &format!("{before}- [ ] T10 a bad box\n")),
            (PLAN, "### T2\n"),
        ],
    );
    let mut e = w.ejection(&c);
    e.record_red = vec![TASKS_MD.to_owned()];
    let got = eject(&w.tree, NOW, &e);
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    // the record file with the red is reverted, and the rest of the record kept
    assert_eq!(w.at(&revert, TASKS_MD), Some(before));
    assert_eq!(w.at(&revert, PLAN), Some("### T2\n".to_owned()));
    assert!(git(&w.root, &["log", "-1", "--format=%B", &revert]).contains("reverted"));
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn a_lost_swap_reverts_again_on_the_tip_that_stands() {
    let w = World::new("eject-lost", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let raced = Rc::new(Cell::new(false));
    let w = Rc::new(w);
    let (flag, world) = (Rc::clone(&raced), Rc::clone(&w));
    let other = Rc::new(std::cell::RefCell::new(String::new()));
    let kept = Rc::clone(&other);
    BETWEEN.with(|b| {
        *b.borrow_mut() = Some(Box::new(move || {
            if !flag.replace(true) {
                *kept.borrow_mut() = world.race();
            }
        }));
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    BETWEEN.with(|b| *b.borrow_mut() = None);
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    // the revert was built again on the tip that the other writer left
    assert_eq!(parent(&w, &revert), *other.borrow());
    assert_eq!(w.at(&revert, "rust/c.rs"), None);
    assert_eq!(events(&w), ["revert", "eject"], "one revert line");
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn a_lost_swap_every_time_reverts_nothing() {
    let w = Rc::new(World::new("eject-lost-all", &[]));
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let world = Rc::clone(&w);
    BETWEEN.with(|b| {
        *b.borrow_mut() = Some(Box::new(move || {
            world.race();
        }));
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    BETWEEN.with(|b| *b.borrow_mut() = None);
    let why = got.unwrap_err();
    assert!(why.contains("lost 3 times"), "{why}");
    assert!(w.log().is_empty() && w.repairs().is_empty());
    assert!(w.at(&w.staging(), "rust/c.rs").is_some());
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn a_later_hand_in_the_revert_meets_is_reverted_with_it_and_carried_back() {
    let w = World::new("eject-with", &[(NOTES, FIRST)]);
    let c = w.on_staging("451 T2: c", &[(NOTES, WITH_C)]);
    let l = w.on_staging("451 T3: l", &[(NOTES, WITH_L)]);
    git(&w.root, &["update-ref", "refs/karo/done/451-T3", &l]);
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let new = &w.staging();
    let revert = parent(&w, new);
    let back = Back::Carried {
        old: l.clone(),
        new: new.clone(),
    };
    assert_eq!(got, Ok(reverted(&revert, "r1", vec![back])));
    assert_eq!(parent(&w, &revert), tip);
    // the failing change's record is out, and the later one's is back
    let words = w.at(new, NOTES);
    assert_eq!(words.as_deref(), Some("{\"n\":1}\n{\"n\":3}\n"));
    // its done ref moved
    assert_eq!(git(&w.root, &["rev-parse", "refs/karo/done/451-T3"]), *new);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", new]),
        "451 T3: l"
    );
    assert_eq!(w.log()[0]["with"][0], l.as_str());
    assert_eq!(w.repairs().len(), 1, "no repair for the carried change");
    assert!(git(&w.root, &["log", "-1", "--format=%B", &revert]).contains("Reverted with it"));
}

#[test]
fn a_held_change_is_reverted_with_no_repair_its_eject_line_naming_the_trigger() {
    let w = World::new("eject-held", &[(NOTES, FIRST)]);
    let c = w.on_staging("451 T2: c", &[(NOTES, WITH_C)]);
    let l = w.on_staging("451 T3: l", &[(NOTES, WITH_L)]);
    let mut e = w.ejection(&c);
    e.hold = Some("ask:lane-T2".to_owned());
    let got = eject(&w.tree, NOW, &e);
    let new = &w.staging();
    let held = Ejected::Held {
        revert: parent(&w, new),
        trigger: "ask:lane-T2".to_owned(),
        with: vec![Back::Carried {
            old: l.clone(),
            new: new.clone(),
        }],
    };
    assert_eq!(got, Ok(held));
    assert!(w.repairs().is_empty(), "no repair filed");
    assert_eq!(events(&w), ["revert", "eject"]);
    let held = &w.log()[1];
    assert!(held["repair"].is_null());
    assert_eq!(held["arbiter"], "ask:lane-T2");
    assert_eq!(
        (held["change"].as_str(), held["why"].as_str()),
        (Some(c.as_str()), Some("red"))
    );
    assert_eq!(held["attempt"], "/attempts/tier-1-1.log");
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), *new);
}

// A change reverted beside the failing one that could not come back belongs to the failing one's repair.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn a_later_hand_in_that_cannot_come_back_is_ejected_under_the_same_repair() {
    let w = World::new("eject-with-stops", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    w.on_staging("451 T4: d", &[("rust/d.rs", "fn d() {}\n")]);
    let l = w.on_staging("451 T3: l", &[("rust/c.rs", "fn c() { 2 }\n")]);
    git(&w.root, &["update-ref", "refs/karo/done/451-T3", &l]);
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    // nothing was carried back, so staging stands at the revert
    let revert = w.staging();
    let line = &w.log()[2];
    let stops: Vec<String> = serde_json::from_value(line["stops"].clone()).unwrap();
    assert!(stops.iter().any(|s| s.contains("rust/c.rs")), "{stops:?}");
    let back = vec![Back::With {
        old: l.clone(),
        stops,
    }];
    assert_eq!(resting(&back), std::slice::from_ref(&l));
    assert_eq!(got, Ok(reverted(&revert, "r1", back)));
    assert_eq!(w.at(&revert, "rust/c.rs").as_deref(), Some("fn c() {}\n"));
    // the hand-in between the two is untouched
    assert!(w.at(&revert, "rust/d.rs").is_some());
    // there is one entry, the failing change's, and the later one's eject line names it
    assert_eq!(w.repairs().len(), 1);
    assert_eq!(events(&w), ["revert", "eject", "eject"]);
    assert_eq!(
        (&line["change"], &line["repair"], &line["why"]),
        (&l.as_str().into(), &"r1".into(), &"with".into())
    );
    assert_eq!(line["with"], c.as_str());
    assert!(line.get("arbiter").is_none(), "{line}");
    // its ref kept
    assert_eq!(git(&w.root, &["rev-parse", "refs/karo/done/451-T3"]), l);
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.stopped_revert_repaired.
#[test]
fn a_record_file_the_red_was_placed_on_is_no_unit_the_repair_tree_holding_it_as_the_tip_has_it() {
    // The change's own revert stops on a record file that the red was placed on. The repair's tree makes the revert with no red file
    // named, which puts that file back as the tip has it, so it is never unmerged there and must not be among the units
    let w = World::new("eject-red-unit", &[("rust/c.rs", "fn c() {}\n")]);
    let before = w.at("HEAD", TASKS_MD).unwrap();
    let c = w.on_staging(
        "451 T2: c",
        &[
            ("rust/c.rs", "fn c() { 1 }\n"),
            (TASKS_MD, &format!("{before}- [ ] T10 c's box\n")),
        ],
    );
    w.on_staging(
        "451 T3: l",
        &[
            ("rust/c.rs", "fn c() { 2 }\n"),
            (TASKS_MD, &format!("{before}- [ ] T11 l's box\n")),
            ("docs/x.md", "x\n"),
        ],
    );
    let tip = w.staging();
    let mut e = w.ejection(&c);
    e.record_red = vec![TASKS_MD.to_owned()];
    let got = eject(&w.tree, NOW, &e);
    assert!(matches!(got, Ok(Ejected::Cannot { .. })), "{got:?}");
    // the stacked revert reaches past the change's files (docs/x.md), so the red is fixed on top, with the red's units
    assert_eq!(units(&w, 0), ["rust/c.rs test"]);
    let held = super::one(&w.tree, &tip, &c, &[]).unwrap();
    assert_eq!(held, Err(vec!["rust/c.rs".to_owned()]));
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.stopped_revert_repaired.
#[test]
fn a_revert_no_later_hand_in_explains_is_an_integrate_entry() {
    let w = World::new("eject-cannot", &[("rust/m.rs", "fn m() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/m.rs", "fn m() { 1 }\n")]);
    // main's change to the same line is merged into staging: a merge is never reverted with the change
    git(&w.root, &["checkout", "-q", "-b", "side", "HEAD"]);
    git(&w.root, &["merge", "-q", "--ff-only", &c]);
    put(&w.root, "rust/m.rs", "fn m() { 9 }\n");
    git(&w.root, &["commit", "-qam", "main's own"]);
    let side = git(&w.root, &["rev-parse", "HEAD"]);
    git(&w.root, &["checkout", "-q", "main"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    git(
        &w.tree,
        &["merge", "-q", "--no-ff", "-m", "take main", &side],
    );
    git(&w.tree, &["update-ref", STAGING, "HEAD"]);
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let stops = vec![format!(
        "rust/m.rs (the revert of {} stops; no later hand-in to revert with it)",
        &c[..10]
    )];
    let repair = "r1".to_owned();
    assert_eq!(got, Ok(Ejected::Cannot { repair, stops }));
    assert_eq!(units(&w, 0), ["rust/m.rs"]);
    // staging unmoved
    assert_eq!(w.staging(), tip);
    let entry = &w.repairs()[0];
    assert_eq!(entry["repair"], "r1");
    assert_eq!(
        (entry["kind"].as_str(), entry["why"].as_str()),
        (Some("integrate"), Some("revert"))
    );
    assert_eq!(events(&w), ["eject"]);
    assert!(git(&w.tree, &["status", "--porcelain"]).is_empty());
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), tip);
}

// The tripwire's hold of a change whose revert cannot be made is kept: no repair is filed that a second builder would take before the
// round arbiter rules, and the line gives the red's units with no `revert`, so the change is known to stand.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.stopped_revert_repaired.
#[test]
fn a_held_change_whose_revert_cannot_be_made_is_held_for_the_round_arbiter_with_no_repair() {
    let w = World::new("eject-cannot-held", &[("rust/m.rs", "fn m() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/m.rs", "fn m() { 1 }\n")]);
    git(&w.root, &["checkout", "-q", "-b", "side", &c]);
    put(&w.root, "rust/m.rs", "fn m() { 9 }\n");
    git(&w.root, &["commit", "-qam", "main's own"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let merge = ["merge", "-q", "--no-ff", "-m", "take main", "side"];
    git(&w.tree, &merge);
    git(&w.tree, &["update-ref", STAGING, "HEAD"]);
    let tip = w.staging();
    let mut e = w.ejection(&c);
    e.hold = Some("ask:lane-451-T2".to_owned());
    let held = Ejected::Held {
        revert: String::new(),
        trigger: "ask:lane-451-T2".to_owned(),
        with: Vec::new(),
    };
    assert_eq!(eject(&w.tree, NOW, &e), Ok(held));
    assert!(w.repairs().is_empty());
    assert_eq!(events(&w), ["eject"]);
    let line = &w.log()[0];
    assert_eq!(line["arbiter"], "ask:lane-451-T2");
    assert_eq!(line["why"], "red");
    assert_eq!(line["units"], serde_json::json!(["rust/c.rs test"]));
    assert!(line["repair"].is_null() && line["revert"].is_null());
    assert_eq!(w.staging(), tip);
    assert!(git(&w.tree, &["status", "--porcelain"]).is_empty());
}

#[test]
fn refusals_move_nothing() {
    let w = World::new("eject-refused", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let only = w.on_staging("451 T3: record", &[(PLAN, "### T3\n")]);
    put(&w.tree, "rust/c.rs", "dirty\n");
    let why = eject(&w.tree, NOW, &w.ejection(&c)).unwrap_err();
    assert!(why.contains("not clean"), "{why}");
    git(&w.tree, &["checkout", "-q", "--", "rust/c.rs"]);
    let why = eject(&w.tree, NOW, &w.ejection(&only)).unwrap_err();
    assert!(why.contains("nothing outside the record"), "{why}");
    let stray = git(&w.root, &["commit-tree", "HEAD^{tree}", "-m", "stray"]);
    let why = eject(&w.tree, NOW, &w.ejection(&stray)).unwrap_err();
    assert!(why.contains("is not on"), "{why}");
    let mut e = w.ejection(&c);
    e.branch = "refs/heads/nothing".to_owned();
    assert!(eject(&w.tree, NOW, &e)
        .unwrap_err()
        .contains("names no commit"));
    assert!(w.log().is_empty());
    assert!(Path::new(&w.tree).exists());
}

// Runs `act` between a commit and its swap, with the number of the call: 1 is the ejection's own swap, 2 and up those of the carries
// back.
fn seam(act: impl Fn(usize) + 'static) {
    let calls = Rc::new(Cell::new(0));
    BETWEEN.with(|b| {
        *b.borrow_mut() = Some(Box::new(move || {
            calls.set(calls.get() + 1);
            act(calls.get());
        }));
    });
}

fn unseam() {
    BETWEEN.with(|b| *b.borrow_mut() = None);
}

#[test]
fn a_git_call_that_fails_stops_the_ejection_with_its_words() {
    let w = World::new("eject-locked", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    std::fs::write(w.common().join("worktrees/tool/index.lock"), "").unwrap();
    let why = eject(&w.tree, NOW, &w.ejection(&c)).unwrap_err();
    let said = why.starts_with("git reset -q --hard failed: ") && why.contains("index.lock");
    assert!(said, "{why}");
    assert!(w.log().is_empty());
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.record_stays.
#[test]
fn a_record_file_the_change_removed_stays_removed_and_a_record_conflict_is_put_back() {
    // the change removes the plan, so its revert would bring it back: the record is kept as the tip has it, removed
    let w = World::new("eject-record-gone", &[(PLAN, "### T1\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n"), (PLAN, "")]);
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    assert_eq!(
        (w.at(&revert, PLAN), w.at(&revert, "rust/c.rs")),
        (None, None)
    );
    // a later hand-in changed the plan line that the change wrote: the record's conflict is taken as the tip has it, and no later
    // hand-in is reverted for it
    let w = World::new("eject-record-conflict", &[(PLAN, "### T1\n")]);
    let c = w.on_staging(
        "451 T2: c",
        &[("rust/c.rs", "fn c() {}\n"), (PLAN, "### T2\n")],
    );
    w.on_staging("451 T3: l", &[(PLAN, "### T3\n")]);
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    assert_eq!(w.at(&revert, PLAN).as_deref(), Some("### T3\n"));
    assert_eq!(w.at(&revert, "rust/c.rs"), None);
}

#[test]
fn a_revert_git_will_not_start_is_refused_with_its_words() {
    // the change removed a file that the tree now holds untracked: git refuses the revert, with no path unmerged
    let w = World::new("eject-untracked", &[("rust/x.rs", "fn x() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/x.rs", "")]);
    put(&w.tree, "rust/x.rs", "fn mine() {}\n");
    let why = eject(&w.tree, NOW, &w.ejection(&c)).unwrap_err();
    let opens = format!("git revert --no-commit {} said: ", &c[..10]);
    assert!(why.starts_with(&opens), "{why}");
    assert!(w.log().is_empty() && w.repairs().is_empty());
}

// A later hand-in that cannot come back beside a held change gets no repair until the round arbiter rules. Its `eject` line names the
// same trigger as the held change's.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn a_later_hand_in_that_cannot_come_back_is_held_with_a_held_change() {
    let w = World::new("eject-held-with", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    let l = w.on_staging("451 T2: its fix", &[("rust/c.rs", "fn c() { 2 }\n")]);
    let mut e = w.ejection(&c);
    e.hold = Some("ask:lane-T2".to_owned());
    let Ok(Ejected::Held { with, .. }) = eject(&w.tree, NOW, &e) else {
        panic!("not held");
    };
    assert_eq!(resting(&with), std::slice::from_ref(&l));
    assert!(w.repairs().is_empty());
    let line = &w.log()[2];
    assert_eq!(line["change"], l.as_str());
    assert!(line["repair"].is_null() && line["arbiter"] == "ask:lane-T2");
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn later_hand_ins_are_reverted_with_it_newest_first_passing_one_that_touches_no_stopping_path() {
    let w = World::new("eject-with-two", &[("docs/x.md", "a\n")]);
    let c = w.on_staging("451 T2: c", &[("docs/x.md", "b\n")]);
    let l1 = w.on_staging("451 T3: l1", &[("docs/x.md", "c\n")]);
    let l2 = w.on_staging("451 T4: l2", &[("docs/x.md", "d\n")]);
    w.on_staging("451 T5: y", &[("docs/y.md", "y\n")]);
    let got = eject(&w.tree, NOW, &w.ejection(&c)).unwrap();
    // Both are carried back oldest first, and each stops on the failing change's line: the one repair has all the changes in order
    let revert = w.staging();
    assert_eq!(w.at(&revert, "docs/x.md").as_deref(), Some("a\n"));
    let Ejected::Reverted { repair, with, .. } = got else {
        panic!("{got:?}");
    };
    assert_eq!(resting(&with), [l1.clone(), l2.clone()]);
    assert_eq!(w.log()[0]["with"], serde_json::json!([l1, l2]));
    let under: Vec<Value> = w.log()[1..].to_vec();
    let changes: Vec<&str> = under.iter().filter_map(|x| x["change"].as_str()).collect();
    assert_eq!(changes, [&c, &l1, &l2]);
    assert!(under.iter().all(|x| x["repair"] == repair.as_str()));
    assert_eq!(w.repairs().len(), 1);
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.stopped_revert_repaired.
#[test]
fn a_later_hand_in_whose_own_revert_stops_on_a_merge_is_a_revert_that_cannot_be_made() {
    let w = World::new("eject-with-merge", &[("docs/x.md", "a\n")]);
    let c = w.on_staging("451 T2: c", &[("docs/x.md", "b\n")]);
    let l1 = w.on_staging("451 T3: l1", &[("docs/x.md", "c\n")]);
    // main's own change to the line is merged in, and a merge is never reverted with the change
    let side = w.on_staging("main's own", &[("docs/x.md", "d\n")]);
    git(&w.tree, &["checkout", "-q", "--detach", &l1]);
    git(
        &w.tree,
        &["merge", "-q", "--no-ff", "-m", "take main", &side],
    );
    git(&w.tree, &["update-ref", STAGING, "HEAD"]);
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let stops = vec![format!(
        "docs/x.md (the revert of {} stops; no later hand-in to revert with it)",
        &l1[..10]
    )];
    assert_eq!(
        got,
        Ok(Ejected::Cannot {
            repair: "r1".to_owned(),
            stops
        })
    );
    assert_eq!(w.staging(), tip);
    // the entry's units are the paths the change's own revert stops on, which its repair's tree holds, not the stacked revert's
    assert_eq!(units(&w, 0), ["docs/x.md"]);
}

// A tool-owned tree of the develop branch layout, whose `.git` is a file, writes the eject's line and its repair under the git common
// directory that the layout resolver names. A directory in no git tree is refused.
#[test]
fn a_layout_tree_ejects_into_the_common_directory_and_no_tree_is_refused() {
    let w = World::new("eject-layout", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let tree = w.root.join(".worktrees").join("land");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    let ejected = eject(&tree, NOW, &w.ejection(&c)).unwrap();
    assert!(matches!(ejected, Ejected::Reverted { .. }), "{ejected:?}");
    assert_eq!(events(&w), ["revert", "eject"]);
    assert_eq!(w.repairs()[0]["ejected"][0], c.as_str());
    let none = w.dir.join("none");
    std::fs::create_dir_all(&none).unwrap();
    let no = eject(&none, NOW, &w.ejection(&c)).unwrap_err();
    assert!(no.contains(" is no git tree"), "{no}");
}

mod apart;
mod carry_back;
mod comment_form;
mod develop_holds;
mod e2e;
mod foreign;
mod inside;
mod lists;
mod moved;
mod put_back;
mod settled;
mod swapped;
mod task_branch;
mod untick;
mod untick_line;
mod untick_plan;

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead.
#[test]
fn a_foreign_path_no_stacked_revert_touches_is_named_against_the_change() {
    // a staged path that neither the change nor any stacked revert changed is worded as the change's own revert's
    let w = World::new("eject-foreign-own", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    let tip = w.staging();
    put(&w.tree, "docs/x.md", "x\n");
    git(&w.tree, &["add", "docs/x.md"]);
    let got = super::foreign(&w.tree, &tip, &c, &[]).unwrap();
    let want = format!("docs/x.md (the revert of {} would touch it, a file {} never changed - an eject reverts only its change's own files)", &c[..10], &c[..10]);
    assert_eq!(got, [want]);
}

// A revert can stop on hundreds of paths, and an attempt that named each with its why would make the repair's brief too long to
// dispatch. The attempt names the first stops, how many more there are, and the file that holds them all.
#[test]
fn a_revert_that_stops_on_many_paths_names_the_first_and_where_the_rest_are() {
    let w = World::new("eject-many-stops", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let e = w.ejection(&c);
    let stops: Vec<String> = (0..229)
        .map(|i| {
            format!(
                "docs/f{i}.md (the revert of 71768494e6 would touch it, a file {} never changed)",
                &c[..10]
            )
        })
        .collect();
    let got = super::cannot(
        &w.common(),
        NOW,
        &e,
        (vec!["rust/c.rs".to_owned()], stops.clone()),
    );
    assert_eq!(
        got,
        Ok(Ejected::Cannot {
            repair: "r1".to_owned(),
            stops: stops.clone()
        })
    );
    let attempt = w.repairs()[0]["attempt"].as_str().unwrap().to_owned();
    let file = w
        .common()
        .join(format!("karo-lane/reverts/tier-1-{}.txt", &c[..10]));
    let want = format!(
        "git revert --no-commit of {} on {STAGING}, newest first with the later hand-ins it stops on: {}; {} (+227 more, every one in {})",
        &c[..10],
        stops[0],
        stops[1],
        file.display()
    );
    assert_eq!(attempt, want);
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        stops.join("\n") + "\n"
    );
    // two stops or fewer are all named, and no file is written
    let w = World::new("eject-few-stops", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let two = vec!["a (why)".to_owned(), "b (why)".to_owned()];
    super::cannot(&w.common(), NOW, &w.ejection(&c), (Vec::new(), two)).unwrap();
    let attempt = w.repairs()[0]["attempt"].as_str().unwrap().to_owned();
    assert!(attempt.ends_with("it stops on: a (why); b (why)"));
    assert!(!w.common().join("karo-lane/reverts").exists());
    // a list that cannot be written files no entry, and the error says which file
    put(
        &w.root,
        ".git/karo-lane/reverts",
        "a file in the directory's place\n",
    );
    let why = super::cannot(&w.common(), NOW, &w.ejection(&c), (Vec::new(), stops)).unwrap_err();
    let file = format!(
        "karo-lane/reverts/tier-1-{}.txt could not be written: ",
        &c[..10]
    );
    assert!(why.contains(&file));
    assert_eq!(w.repairs().len(), 1);
}

// A revert that cannot be made and whose entry cannot be filed, the repairs' file being a directory, says so and writes no eject line.
#[test]
fn a_revert_whose_entry_cannot_be_filed_is_refused_naming_the_repairs_file() {
    let w = World::new("eject-unfiled", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    std::fs::create_dir_all(write::repairs_path(&w.common())).unwrap();
    let one = vec!["a (why)".to_owned()];
    let why = super::cannot(&w.common(), NOW, &w.ejection(&c), (Vec::new(), one)).unwrap_err();
    assert!(why.contains(write::REPAIRS), "{why}");
    assert!(w.log().is_empty());
}

// A revert that cannot be made, its list of stops written but its repairs' file unwritable, gives the entry's error back, and no
// `eject` line is logged.
#[test]
fn a_revert_that_cannot_be_made_with_its_repairs_file_unwritable_gives_the_error_back() {
    let w = World::new("eject-cannot-unfiled", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    put(
        &w.root,
        ".git/karo-lane/repairs.jsonl/x",
        "a directory in the file's place\n",
    );
    let one = vec!["a (why)".to_owned()];
    let why = super::cannot(&w.common(), NOW, &w.ejection(&c), (Vec::new(), one)).unwrap_err();
    assert!(why.contains("repairs.jsonl"), "{why}");
    assert!(!write::path(&w.common()).exists());
}

// An eject of a change whose task is ticked already names the tick as `ticked` on its `eject` line and its repair entry, so that the
// repair queue leaves that entry open and the reverted work is not taken for landed. An unticked task's entry carries no `ticked`, and
// here a held change's line names none.
#[test]
fn an_eject_of_a_task_ticked_already_names_the_tick_on_its_line_and_entry() {
    const TWO: &str = "specs/open/features/451-x/tasks/F451.T2.md";
    const THREE: &str = "specs/open/features/451-x/tasks/F451.T3.md";
    const CLOSED: &str = "specs/open/features/451-x/tasks/closed/F451.T2.md";
    let of = |id: &str| format!("---\nid: F451.{id}\ntitle: a task\ntype: Lane\n---\n");
    let (two, three) = (of("T2"), of("T3"));
    let files = [
        (TASKS_MD, "# Tasks\n"),
        (TWO, two.as_str()),
        (THREE, &three),
    ];
    let w = World::new("eject-ticked", &files);
    let ticked = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    w.on_staging("451 T2 ticked", &[(TWO, ""), (CLOSED, &two)]);
    let mut ejection = w.ejection(&ticked);
    ejection.tasks = vec!["T2".to_owned(), "T3".to_owned()];
    assert!(eject(&w.tree, NOW, &ejection).is_ok());
    assert_eq!(w.repairs()[0]["ticked"], "T2");
    assert_eq!(w.log()[1]["ticked"], "T2");
    let untouched = w.on_staging("451 T3: d", &[("rust/d.rs", "fn d() {}\n")]);
    let mut ejection = w.ejection(&untouched);
    ejection.tasks = vec!["T3".to_owned()];
    ejection.batch = "tier-2".to_owned();
    assert!(eject(&w.tree, NOW, &ejection).is_ok());
    assert!(w.repairs()[1].get("ticked").is_none());
    let held = w.on_staging("451 T3: f", &[("rust/f.rs", "fn f() {}\n")]);
    let mut ejection = w.ejection(&held);
    ejection.tasks = vec!["T3".to_owned()];
    ejection.hold = Some("ask:lane-T3".to_owned());
    assert!(eject(&w.tree, NOW, &ejection).is_ok());
    assert_eq!(w.log().last().unwrap()["ticked"], "");
}

// A revert filed as a fix on top whose entry cannot be filed, the repairs' file being a directory, gives the error back and writes no
// eject line.
#[test]
fn a_fix_on_top_whose_entry_cannot_be_filed_gives_the_error_back() {
    let w = World::new("eject-on-top-unfiled", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    std::fs::create_dir_all(write::repairs_path(&w.common())).unwrap();
    let one = vec!["a (why)".to_owned()];
    let why =
        super::on_top(&w.common(), NOW, &w.ejection(&c), ("cause", "revert", one)).unwrap_err();
    assert!(why.contains(write::REPAIRS), "{why}");
    assert!(w.log().is_empty());
}
