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
    _dir: TempDir,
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
        Self {
            _dir: dir,
            root,
            tree,
        }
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
    let Ejected::Reverted {
        revert,
        repair,
        with,
    } = eject(&w.tree, NOW, &w.ejection(&c)).unwrap()
    else {
        panic!("not reverted")
    };
    assert_eq!(w.staging(), revert);
    assert_eq!(parent(&w, &revert), tip, "the swap moved staging forward");
    assert!(with.is_empty());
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
    assert!(
        log[0].get("change").is_none(),
        "the eject stays the last line naming it"
    );
    assert_eq!(log[1]["change"], c.as_str());
    assert_eq!(log[1]["revert"], revert.as_str());
    assert!(
        git(&w.tree, &["status", "--porcelain"]).is_empty(),
        "the tree left clean"
    );
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), revert);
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
    let Ejected::Reverted { revert, .. } = eject(&w.tree, NOW, &e).unwrap() else {
        panic!("not reverted")
    };
    assert_eq!(
        w.at(&revert, TASKS_MD),
        Some(before),
        "the red record file reverted"
    );
    assert_eq!(
        w.at(&revert, PLAN),
        Some("### T2\n".to_owned()),
        "the rest kept"
    );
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
    let Ejected::Reverted { revert, .. } = got.unwrap() else {
        panic!("not reverted")
    };
    assert_eq!(
        parent(&w, &revert),
        *other.borrow(),
        "built again on the raced tip"
    );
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
    let Ejected::Reverted { revert, with, .. } = eject(&w.tree, NOW, &e).unwrap() else {
        panic!("not reverted")
    };
    assert_eq!(parent(&w, &revert), tip);
    let [Back::Carried { old, new }] = with.as_slice() else {
        panic!("{with:?}")
    };
    assert_eq!(old, &l);
    assert_eq!(w.staging(), *new);
    assert_eq!(parent(&w, new), revert);
    assert_eq!(
        w.at(new, "docs/notes.md").as_deref(),
        Some("The quick brown fox leaps.\n"),
        "the failing change's words out, the later one's back"
    );
    assert_eq!(
        git(&w.root, &["rev-parse", "refs/l7r/done/451-T3"]),
        *new,
        "its done ref moved"
    );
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
    let Ejected::Held {
        revert,
        trigger,
        with,
    } = eject(&w.tree, NOW, &e).unwrap()
    else {
        panic!("not held")
    };
    assert_eq!(trigger, "ask:lane-T2");
    let [Back::Carried { old, new }] = with.as_slice() else {
        panic!("{with:?}")
    };
    assert_eq!((old, parent(&w, new)), (&l, revert.clone()));
    assert_eq!(w.staging(), *new);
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
    let Ejected::Reverted {
        revert,
        repair,
        with,
    } = eject(&w.tree, NOW, &w.ejection(&c)).unwrap()
    else {
        panic!("not reverted")
    };
    let [Back::With {
        old,
        repair: r,
        stops,
    }] = with.as_slice()
    else {
        panic!("{with:?}")
    };
    assert_eq!(old, &l);
    assert!(stops.iter().any(|s| s.contains("rust/c.rs")), "{stops:?}");
    assert_eq!(w.staging(), revert, "nothing carried back");
    assert_eq!(w.at(&revert, "rust/c.rs").as_deref(), Some("fn c() {}\n"));
    assert!(
        w.at(&revert, "rust/d.rs").is_some(),
        "the hand-in between untouched"
    );
    let entry = &w.repairs()[1];
    assert_eq!(entry["repair"], r.as_str());
    assert_eq!(
        (entry["kind"].as_str(), entry["why"].as_str()),
        (Some("integrate"), Some("with"))
    );
    assert_eq!(entry["tasks"][0], "T3", "its tasks from its done ref");
    assert!(entry["attempt"]
        .as_str()
        .unwrap()
        .contains(&format!("repair {repair}")));
    assert_eq!(events(&w), ["revert", "eject", "eject"]);
    assert_eq!(w.log()[2]["change"], l.as_str());
    assert_eq!(
        git(&w.root, &["rev-parse", "refs/l7r/done/451-T3"]),
        l,
        "its ref kept"
    );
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
    let Ejected::Cannot { repair, stops } = eject(&w.tree, NOW, &w.ejection(&c)).unwrap() else {
        panic!("reverted")
    };
    assert_eq!(w.staging(), tip, "staging unmoved");
    assert!(
        stops[0].starts_with("rust/m.rs (the revert of"),
        "{stops:?}"
    );
    let entry = &w.repairs()[0];
    assert_eq!(entry["repair"], repair.as_str());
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

/// 461 T136, plan D21 step 3's rule (v): A LEDGER ROW IS THE HISTORY OF A PASS THAT RAN, read by no check as a task's state - so the
/// kept rows of an ejected change stay that history and nothing more. Pinned over the ledger's readers: every non-test source under
/// `rust/` naming `review-ledger` (the file's own name, how each reader finds it; read 2026-11-28), each with what it reads the rows
/// for, none of them a task's state (ticked, landed, carried, on `develop`). A new reader fails this test until its reading is
/// written here - and a reader that would take a row as a task's state is the rule broken, not a line to add.
const LEDGER_READERS: &[(&str, &str)] = &[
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
