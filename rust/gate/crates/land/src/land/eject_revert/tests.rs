//! The ejection by a revert (feature 461 T136, plan D21 steps 3 to 5) on a scratch repository: a clean revert of one change among
//! several, its record kept; a record file a red was placed on reverted; a lost swap during the revert; a revert that meets a later
//! hand-in, carried back clean; one whose later hand-in cannot come back; a revert that cannot be made.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::lane_log::write;
use l7r_shared::tempdir::TempDir;
use serde_json::Value;

use super::super::branches::STAGING;
use super::super::unfinished::tests::repo;
use super::{eject, of_record, Back, Ejected, Ejection, Owner, BETWEEN, LEDGER};

const NOW: &str = "2026-11-28T22:00:00Z";
const PLAN: &str = "specs/451-x/plan.md";
const TASKS_MD: &str = "specs/451-x/tasks.md";

struct World {
    dir: TempDir,
    root: PathBuf,
    tree: PathBuf,
}

impl World {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        let (dir, root) = repo(tag);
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

    /// A hand-in's stand-in on `staging`'s tip: its sha.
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

    /// `rel` as `rev` holds it, none where it lacks it.
    fn at(&self, rev: &str, path: &str) -> Option<String> {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(["show", &format!("{rev}:{path}")])
            .output()
            .unwrap();
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn common(&self) -> PathBuf {
        self.root.join(".git")
    }

    fn log(&self) -> Vec<Value> {
        l7r_shared::lane_log::lines_of(&write::path(&self.common()))
    }

    fn repairs(&self) -> Vec<Value> {
        write::repairs(&self.common())
    }

    /// Another writer's move of `staging`: an empty commit on its tip.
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

/// A revert that moved the branch to `revert`, filed as `repair`, with `with` carried back or not.
fn reverted(revert: &str, repair: &str, with: Vec<Back>) -> Ejected {
    Ejected::Reverted {
        revert: revert.to_owned(),
        repair: repair.to_owned(),
        with,
    }
}

/// The units of the repairs' file's `n`th entry.
fn units(w: &World, n: usize) -> Vec<String> {
    serde_json::from_value(w.repairs()[n]["units"].clone()).unwrap()
}

fn events(w: &World) -> Vec<String> {
    w.log()
        .iter()
        .map(|l| l["event"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn the_record_is_specs_and_the_ledger() {
    assert!(of_record(PLAN));
    assert!(of_record(LEDGER));
    assert!(!of_record("dev/other.md"));
    assert!(!of_record("rust/specs/x.rs"));
}

#[test]
fn one_change_among_several_is_reverted_its_record_kept() {
    let w = World::new("eject-one", &[(LEDGER, "| row |\n")]);
    w.on_staging("451 T1: a", &[("rust/a.rs", "fn a() {}\n")]);
    let c = w.on_staging(
        "451 T2: c",
        &[
            ("rust/c.rs", "fn c() {}\n"),
            (PLAN, "### T2\n\nthe plan\n"),
            (LEDGER, "| row |\n| T2's row |\n"),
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
    assert_eq!(w.at(&revert, LEDGER), w.at(&tip, LEDGER), "the ledger kept");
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
    // the eject stays the last line naming it
    assert!(log[0].get("change").is_none());
    assert_eq!(log[1]["change"], c.as_str());
    assert_eq!(log[1]["revert"], revert.as_str());
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), revert);
}

#[test]
fn an_ejection_under_an_entry_already_filed_files_none_its_eject_line_naming_that_entry() {
    // 464 T103: a red develop's ONE repair - a later change ejected for the same red attaches to it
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
    // the red record file reverted, the rest kept
    assert_eq!(w.at(&revert, TASKS_MD), Some(before));
    assert_eq!(w.at(&revert, PLAN), Some("### T2\n".to_owned()));
    assert!(git(&w.root, &["log", "-1", "--format=%B", &revert]).contains("reverted"));
}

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
    // built again on the raced tip
    assert_eq!(parent(&w, &revert), *other.borrow());
    assert_eq!(w.at(&revert, "rust/c.rs"), None);
    assert_eq!(events(&w), ["revert", "eject"], "one revert line");
}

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

#[test]
fn a_later_hand_in_the_revert_meets_is_reverted_with_it_and_carried_back() {
    let w = World::new(
        "eject-with",
        &[("docs/notes.md", "The quick brown fox jumps.\n")],
    );
    let c = w.on_staging(
        "451 T2: c",
        &[("docs/notes.md", "The slow brown fox jumps.\n")],
    );
    let l = w.on_staging(
        "451 T3: l",
        &[("docs/notes.md", "The slow brown fox leaps.\n")],
    );
    git(&w.root, &["update-ref", "refs/l7r/done/451-T3", &l]);
    let mut e = w.ejection(&c);
    e.owners = vec![Owner {
        commit: l.clone(),
        feature: "451-x".to_owned(),
        tasks: vec!["T3".to_owned()],
    }];
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &e);
    let new = &w.staging();
    let revert = parent(&w, new);
    let back = Back::Carried {
        old: l.clone(),
        new: new.clone(),
    };
    assert_eq!(got, Ok(reverted(&revert, "r1", vec![back])));
    assert_eq!(parent(&w, &revert), tip);
    // the failing change's words out, the later one's back
    let words = w.at(new, "docs/notes.md");
    assert_eq!(words.as_deref(), Some("The quick brown fox leaps.\n"));
    // its done ref moved
    assert_eq!(git(&w.root, &["rev-parse", "refs/l7r/done/451-T3"]), *new);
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
    let w = World::new(
        "eject-held",
        &[("docs/notes.md", "The quick brown fox jumps.\n")],
    );
    let c = w.on_staging(
        "451 T2: c",
        &[("docs/notes.md", "The slow brown fox jumps.\n")],
    );
    let l = w.on_staging(
        "451 T3: l",
        &[("docs/notes.md", "The slow brown fox leaps.\n")],
    );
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

#[test]
fn a_later_hand_in_that_cannot_come_back_is_ejected_with() {
    let w = World::new("eject-with-stops", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    w.on_staging("451 T4: d", &[("rust/d.rs", "fn d() {}\n")]);
    let l = w.on_staging("451 T3: l", &[("rust/c.rs", "fn c() { 2 }\n")]);
    git(&w.root, &["update-ref", "refs/l7r/done/451-T3", &l]);
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    // nothing carried back: staging stands at the revert
    let (revert, repair) = (w.staging(), "r1".to_owned());
    let stops = units(&w, 1);
    assert!(stops.iter().any(|s| s.contains("rust/c.rs")), "{stops:?}");
    let back = Back::With {
        old: l.clone(),
        repair: "r2".to_owned(),
        stops,
    };
    assert_eq!(got, Ok(reverted(&revert, &repair, vec![back])));
    assert_eq!(w.at(&revert, "rust/c.rs").as_deref(), Some("fn c() {}\n"));
    // the hand-in between untouched
    assert!(w.at(&revert, "rust/d.rs").is_some());
    let entry = &w.repairs()[1];
    assert_eq!(entry["repair"], "r2");
    assert_eq!(
        (entry["kind"].as_str(), entry["why"].as_str()),
        (Some("integrate"), Some("with"))
    );
    // its tasks from its done ref
    assert_eq!(entry["tasks"][0], "T3");
    assert!(entry["attempt"]
        .as_str()
        .unwrap()
        .contains(&format!("repair {repair}")));
    assert_eq!(events(&w), ["revert", "eject", "eject"]);
    assert_eq!(w.log()[2]["change"], l.as_str());
    // its ref kept
    assert_eq!(git(&w.root, &["rev-parse", "refs/l7r/done/451-T3"]), l);
}

#[test]
fn a_revert_that_would_touch_a_file_its_change_never_changed_is_refused() {
    // 464 T77, lane-25's b0bee691b2: the revert of T37 met later hand-ins, reverted them with it and reverted 90 files of their work;
    // a later hand-in touching the change's file AND one of its own is never reverted with it - the revert cannot be made
    let w = World::new("eject-own-files", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    let l = w.on_staging(
        "451 T3: l",
        &[
            ("rust/c.rs", "fn c() { 2 }\n"),
            ("rust/tool-source.sh", "echo tools\n"),
        ],
    );
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let stops = vec![format!("rust/tool-source.sh (the revert of {} - stacked where a revert stopped on rust/c.rs - would touch it, a file {} never changed - an eject reverts only its change's own files)", &l[..10], &c[..10])];
    let repair = "r1".to_owned();
    assert_eq!(got, Ok(Ejected::Cannot { repair, stops }));
    // the entry's units: what the change's own revert leaves unmerged (477 T20)
    assert_eq!(units(&w, 0), ["rust/c.rs"]);
    // staging unmoved, the later hand-in's file standing
    assert_eq!(w.staging(), tip);
    assert!(w.at(&w.staging(), "rust/tool-source.sh").is_some());
    assert_eq!(events(&w), ["eject"]);
    assert!(git(&w.tree, &["status", "--porcelain"]).is_empty());
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), tip);
}

#[test]
fn a_stacked_revert_s_files_are_named_against_it_and_the_entry_holds_only_what_the_repair_tree_leaves_unmerged(
) {
    // 477 T20, lane-251's r295: the revert of 476 T56 (2575b63175) stopped on its two files, T98's (11627cd556) revert was stacked
    // for one of them, and T98's five other files were worded as files "the revert of 2575b63175 would touch" and listed in the
    // repair's brief as in conflict, while its tree, holding T56's revert alone, had one path unmerged
    let w = World::new(
        "eject-stacked-names",
        &[("scripts/s.sh", "s\n"), ("tests/t.sh", "t\n")],
    );
    let c = w.on_staging(
        "451 T2: c",
        &[("scripts/s.sh", "s 1\n"), ("tests/t.sh", "t 1\n")],
    );
    let l = w.on_staging(
        "451 T3: l",
        &[("tests/t.sh", "t 2\n"), ("docs/guards.md", "g\n")],
    );
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    // the foreign file named against the stacked revert that brings it, and the stop it was stacked for
    let s = format!("docs/guards.md (the revert of {} - stacked where a revert stopped on tests/t.sh - would touch it, a file {} never changed - an eject reverts only its change's own files)", &l[..10], &c[..10]);
    let stops = vec![s.clone()];
    let repair = "r1".to_owned();
    assert_eq!(got, Ok(Ejected::Cannot { repair, stops }));
    // the entry's units: the paths the repair's tree holds unmerged - the change's own revert, the record put back, as the
    // handout's keep makes it (`keep.rs`'s `revert`, over `one`)
    assert_eq!(units(&w, 0), ["tests/t.sh"]);
    let held = super::one(&w.tree, &tip, &c, &[]).unwrap();
    assert_eq!(held, Err(vec!["tests/t.sh".to_owned()]));
    // the attempt keeps the words
    let attempt = w.repairs()[0]["attempt"].as_str().unwrap().to_owned();
    assert!(attempt.contains(&s), "{attempt}");
}

#[test]
fn a_revert_no_later_hand_in_explains_is_an_integrate_entry() {
    let w = World::new("eject-cannot", &[("rust/m.rs", "fn m() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/m.rs", "fn m() { 1 }\n")]);
    // main's change to the same line, merged into staging: a merge is never reverted with it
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

/// The seam between a commit and its swap, run with its call's number (1 the ejection's own swap, 2 on the carries back's).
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

#[test]
fn a_record_file_the_change_removed_stays_removed_and_a_record_conflict_is_put_back() {
    // the change removes the plan: its revert would bring it back, and the record is kept as the tip has it - removed
    let w = World::new("eject-record-gone", &[(PLAN, "### T1\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n"), (PLAN, "")]);
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    assert_eq!(
        (w.at(&revert, PLAN), w.at(&revert, "rust/c.rs")),
        (None, None)
    );
    // a later hand-in changed the plan line the change wrote: the record's conflict is the tip's, no later hand-in reverted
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
    // the change removed a file the tree now holds untracked: git refuses the revert with no path unmerged
    let w = World::new("eject-untracked", &[("rust/x.rs", "fn x() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/x.rs", "")]);
    put(&w.tree, "rust/x.rs", "fn mine() {}\n");
    let why = eject(&w.tree, NOW, &w.ejection(&c)).unwrap_err();
    let opens = format!("git revert --no-commit {} said: ", &c[..10]);
    assert!(why.starts_with(&opens), "{why}");
    assert!(w.log().is_empty() && w.repairs().is_empty());
}

#[test]
fn later_hand_ins_are_reverted_with_it_newest_first_passing_one_that_touches_no_stopping_path() {
    let w = World::new("eject-with-two", &[("docs/x.md", "a\n")]);
    let c = w.on_staging("451 T2: c", &[("docs/x.md", "b\n")]);
    let l1 = w.on_staging("451 T3: l1", &[("docs/x.md", "c\n")]);
    let l2 = w.on_staging("451 T4: l2", &[("docs/x.md", "d\n")]);
    w.on_staging("451 T5: y", &[("docs/y.md", "y\n")]);
    let mut e = w.ejection(&c);
    e.owners = vec![Owner {
        commit: l1.clone(),
        feature: "451-x".to_owned(),
        tasks: vec!["T3".to_owned()],
    }];
    let got = eject(&w.tree, NOW, &e).unwrap();
    // both carried back oldest first, each stopping on the failing change's line: two `with` entries
    let revert = w.staging();
    assert_eq!(w.at(&revert, "docs/x.md").as_deref(), Some("a\n"));
    let back = |old: &str, repair: &str, n: usize| Back::With {
        old: old.to_owned(),
        repair: repair.to_owned(),
        stops: units(&w, n),
    };
    let with = vec![back(&l1, "r2", 1), back(&l2, "r3", 2)];
    assert_eq!(got, reverted(&revert, "r1", with));
    assert_eq!(w.log()[0]["with"], serde_json::json!([l1, l2]));
    let owned = (
        w.repairs()[1]["feature"].clone(),
        w.repairs()[1]["tasks"].clone(),
    );
    assert_eq!(owned, ("451-x".into(), serde_json::json!(["T3"])));
}

#[test]
fn a_later_hand_in_whose_own_revert_stops_on_a_merge_is_a_revert_that_cannot_be_made() {
    let w = World::new("eject-with-merge", &[("docs/x.md", "a\n")]);
    let c = w.on_staging("451 T2: c", &[("docs/x.md", "b\n")]);
    let l1 = w.on_staging("451 T3: l1", &[("docs/x.md", "c\n")]);
    // main's own change to the line, merged in: never reverted with it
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
    // the entry's units: the change's own stop, which its repair's tree holds, not the stacked revert's (477 T20)
    assert_eq!(units(&w, 0), ["docs/x.md"]);
}

#[test]
fn a_revert_whose_end_does_not_verify_moves_nothing() {
    // a hook leaves a path staged once the revert is committed
    let w = World::new("eject-not-verified", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let act = "echo staged > rust/staged.rs && git add rust/staged.rs";
    super::super::hand_in::tests::hook(&w.root, "post-commit", "standing", act);
    std::fs::write(w.common().join("standing"), "").unwrap();
    let tip = w.staging();
    let why = eject(&w.tree, NOW, &w.ejection(&c)).unwrap_err();
    let opens = format!(
        "NOT VERIFIED - the revert of {} on {}: ",
        &c[..10],
        &tip[..10]
    );
    let said = why.starts_with(&opens) && why.contains("staged path(s)");
    assert!(said, "{why}");
    assert_eq!(
        (w.staging(), git(&w.tree, &["rev-parse", "HEAD"])),
        (tip.clone(), tip)
    );
}

/// The world of a later hand-in reverted with the failing change and carried back clean: the world, the change and the hand-in.
fn carried_world(tag: &str) -> (Rc<World>, String, String) {
    let w = World::new(tag, &[("docs/notes.md", "The quick brown fox jumps.\n")]);
    let c = w.on_staging(
        "451 T2: c",
        &[("docs/notes.md", "The slow brown fox jumps.\n")],
    );
    let l = w.on_staging(
        "451 T3: l",
        &[("docs/notes.md", "The slow brown fox leaps.\n")],
    );
    (Rc::new(w), c, l)
}

#[test]
fn a_carry_back_whose_swap_is_lost_is_carried_again_on_the_tip_that_stands() {
    let (w, c, l) = carried_world("eject-carry-lost");
    let world = Rc::clone(&w);
    seam(move |n| {
        if n == 2 {
            world.race();
        }
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    unseam();
    let new = w.staging();
    // the carried commit stands on the other writer's tip, which stands on the revert
    let raced = parent(&w, &new);
    let revert = parent(&w, &raced);
    let back = Back::Carried { old: l, new };
    assert_eq!(got, Ok(reverted(&revert, "r1", vec![back])));
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", &raced]),
        "another hand-in"
    );
}

#[test]
fn a_carry_back_whose_swap_is_lost_every_time_is_given_up() {
    let (w, c, l) = carried_world("eject-carry-lost-all");
    let world = Rc::clone(&w);
    seam(move |n| {
        if n > 1 {
            world.race();
        }
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    unseam();
    let said = format!(
        "the swap of {STAGING} was lost 3 times running while {} was carried back",
        &l[..10]
    );
    assert_eq!(got, Err(said));
}

#[test]
fn a_carry_back_the_carry_refuses_is_said_and_the_tree_put_back() {
    // a file the change added and the hand-in changed stands untracked once the revert removed it: the pick of its carry back
    // will not start (the hand-in changes only the change's own files, 464 T77)
    let w = Rc::new(World::new(
        "eject-carry-refused",
        &[("docs/notes.md", "The quick brown fox jumps.\n")],
    ));
    let c = w.on_staging(
        "451 T2: c",
        &[
            ("docs/notes.md", "The slow brown fox jumps.\n"),
            ("docs/l.md", "c\n"),
        ],
    );
    let l = w.on_staging(
        "451 T3: l",
        &[
            ("docs/notes.md", "The slow brown fox leaps.\n"),
            ("docs/l.md", "l\n"),
        ],
    );
    let tree = w.tree.clone();
    seam(move |n| {
        if n == 1 {
            put(&tree, "docs/l.md", "mine\n");
        }
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    unseam();
    let why = got.unwrap_err();
    let opens = format!(
        "the carry back of {} was refused: git cherry-pick -n said: ",
        &l[..10]
    );
    assert!(why.starts_with(&opens), "{why}");
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), w.staging());
}

#[test]
fn an_apply_whose_end_did_not_verify_stops_its_carry_back_as_a_conflict_does() {
    // no `-n` pick in a scratch repository reaches the end that does not verify: its answer handed in
    use super::super::carry::apply::Applied;
    let fails = vec!["docs/l.md is not in the working tree".to_owned()];
    let applied = Applied::NotVerified {
        fails: fails.clone(),
        resolved: Vec::new(),
    };
    assert_eq!(super::stopped(applied), Ok(Some(fails)));
}

/// 461 T136, plan D21 step 3's rule (v): A LEDGER ROW IS THE HISTORY OF A PASS THAT RAN, read by no check as a task's state - so the
/// kept rows of an ejected change stay that history and nothing more. Pinned over the ledger's readers: every non-test source under
/// `rust/` naming `review-ledger` (the file's own name, how each reader finds it; read 2026-11-28), each with what it reads the rows
/// for, none of them a task's state (ticked, landed, carried, on `develop`). A new reader fails this test until its reading is
/// written here - and a reader that would take a row as a task's state is the rule broken, not a line to add.
const LEDGER_READERS: &[(&str, &str)] = &[
    (
        "rust/guard/shared/src/builder_queue/repairs/staged.rs",
        "a change's paths of the record left out of its deletions-only test, no row read (lane-85's tier review, f135)",
    ),
    (
        "rust/guard/src/guards/spec_commit_hooks.rs",
        "a spec-cycle commit's own paths: the ledger one it may carry, no row read (467 T32)",
    ),
    (
        "rust/guard/shared/src/speckit/touch.rs",
        "the started tasks whose edits a delta carries: the ledger a rider no task owns",
    ),
    (
        "rust/guard/src/guards/ledger_hooks.rs",
        "a commit's row short of a cell refused: the row's form",
    ),
    (
        "rust/guard/src/guards/escalation_hooks.rs",
        "an escalation-check pass recorded: the pass's own row",
    ),
    (
        "rust/guard/src/guards/coordinator_hooks.rs",
        "no row read: the ledger named as one of the files the coordinator may write (461 T255)",
    ),
    (
        "rust/guard/shared/src/coordinator.rs",
        "no row read: the ledger named in the coordinator's kept files, which make file-staged commits alone (462 T626)",
    ),
    (
        "rust/gate/crates/cohort/src/push.rs",
        "the push table's ledger-owed row: a check's pass with no row",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/census.rs",
        "the review census: rows counted by class",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/ledger.rs",
        "the ledger's lint, its rows written and read as rows",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/ledger_passes.rs",
        "each pass's row owed or written: passes, not tasks",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/ledger_passes/own_commit.rs",
        "the rows a cycle wrote committed alone onto HEAD's ledger: passes, not tasks (467 T42)",
    ),
    (
        "rust/gate/crates/arbiter/src/arbiter/bundle/reviews.rs",
        "the arbiter's bundle: the rows of a review's rounds, as history",
    ),
    (
        "rust/gate/crates/land/src/land/eject_revert.rs",
        "the record kept by a revert: the file put back, never read",
    ),
    (
        "rust/gate/crates/land/src/land/take_main.rs",
        "the taking of main: the file merged by its rows",
    ),
    (
        "rust/gate/crates/land/src/land/take_tip.rs",
        "take-tip.sh's tests: a fixture's ledger, merged by its rows",
    ),
    (
        "rust/gate/crates/land/src/land/inproc.rs",
        "the landing's in-process fixture: a file written",
    ),
    (
        "rust/gate/crates/land/src/land/cheap.rs",
        "the first pass's ledger refusal: a check's pass with no row, and the file dirty",
    ),
    (
        "rust/gate/crates/land/src/land/carry.rs",
        "the carry: the file merged by its rows",
    ),
    (
        "rust/gate/crates/land/src/land/carry/ledger.rs",
        "the carry's row merge: rows as lines",
    ),
    (
        "rust/gate/crates/land/src/land/carry/overlap.rs",
        "a conflicted path's class (468 T42): its name only, no row read",
    ),
    (
        "rust/gate/crates/measure/src/preflight.rs",
        "the preflight's list of files a run reads",
    ),
    (
        "rust/gate/crates/measure/src/measure/review_yield.rs",
        "the review yield: rows counted for what passes found",
    ),
    (
        "rust/gate/crates/pages/src/runner/work.rs",
        "a page session's passes, each given its row",
    ),
    (
        "rust/gate/crates/measure/src/measure/tool_yield/records.rs",
        "the tool yield: rows counted",
    ),
    (
        "rust/gate/crates/pages/src/coord.rs",
        "a row linted before it is appended",
    ),
    (
        "rust/gate/crates/task/src/tick/refusal.rs",
        "the tick's riders: the file never compared with main",
    ),
    (
        "rust/gate/crates/task/src/task_withdraw.rs",
        "no row read: a commit changing only the ledger (with specs/ and dev/audits/) is a record, never a task's code (464 T156)",
    ),
];

#[test]
fn no_reader_of_the_review_ledger_takes_a_row_as_a_task_s_state() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let mut found = Vec::new();
    let mut todo = vec![root.join("rust")];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if name != "target" && name != "tests" {
                    todo.push(path);
                }
                continue;
            }
            let is_test = name == "tests.rs" || name.ends_with("_tests.rs");
            if is_test || path.extension().is_none_or(|ext| ext != "rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            if text.contains("review-ledger") {
                let rel = path
                    .strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                found.push(rel);
            }
        }
    }
    found.sort();
    let mut pinned: Vec<String> = LEDGER_READERS
        .iter()
        .map(|(f, _)| (*f).to_owned())
        .collect();
    pinned.sort();
    assert_eq!(found, pinned, "a reader of dev/review-ledger.md was added or removed: write what it reads the rows for in LEDGER_READERS - never a task's state (D21 step 3's rule (v))");
}

/// 463 T047: the tool-owned tree of the develop branch layout (`/diagram/.worktrees/land`, its `.git` a FILE) writes the eject's line
/// and its repair under the git common directory the layout resolver names; a directory in no git tree is refused.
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

mod task_branch;
