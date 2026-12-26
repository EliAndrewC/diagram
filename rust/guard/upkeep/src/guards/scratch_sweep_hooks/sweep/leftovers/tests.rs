// The per-clone leftovers on a fixture: a mirror and a clone with their git directories and generation caches, a worktree whose
// `.git` is a file, every entry's age set by hand up to the fixture's root.

use std::fs::File;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::{
    credentials_kept, dead_stores, event_copies, feature_named, git_dirs, landed, number,
    open_elsewhere, scratchpad, snapshots, CREDENTIALS,
};
use crate::guards::scratch_sweep_hooks::sweep::{landed_leftovers, remove, Item};
use crate::guards::scratch_sweep_hooks::Config;
use l7r_os::tempdir::TempDir;

const DAY: u64 = 86_400;

// Write `path`, and set it and every directory from it up to `top` to `days` days ago.
fn put(top: &Path, path: &Path, days: u64) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x").unwrap();
    let when = SystemTime::now() - Duration::from_secs(days * DAY);
    let mut at = Some(path);
    while let Some(p) = at {
        File::open(p).unwrap().set_modified(when).unwrap();
        if p == top {
            break;
        }
        at = p.parent();
    }
}

fn world() -> (TempDir, Config) {
    let base = TempDir::new("guard-sweep-leftovers");
    let mut c = Config::from_env(&|_| None, 4242);
    c.mirror = base.join("diagram");
    c.clones = base.join("diagram/.clones");
    std::fs::create_dir_all(c.clones.join("clone/.git")).unwrap();
    std::fs::create_dir_all(c.mirror.join(".git")).unwrap();
    // a worktree: its `.git` a file, its scratch in its clone's
    std::fs::create_dir_all(c.clones.join("wt")).unwrap();
    std::fs::write(
        c.clones.join("wt/.git"),
        "gitdir: ../clone/.git/worktrees/wt\n",
    )
    .unwrap();
    (base, c)
}

fn ago(days: u64) -> SystemTime {
    SystemTime::now() - Duration::from_secs(days * DAY)
}

fn names(found: &[(PathBuf, &str)], top: &Path) -> Vec<String> {
    let mut v: Vec<String> = found
        .iter()
        .map(|(p, _)| p.strip_prefix(top).unwrap().display().to_string())
        .collect();
    v.sort();
    v
}

// Asserts DISK_SWEPT_BY_AGE.snapshots_by_age.
#[test]
fn a_snapshot_goes_idle_a_week_unless_it_carries_a_verdict() {
    let (base, c) = world();
    let top = &*base;
    let clone = c.clones.join("clone/.git/review-snapshot");
    put(top, &clone.join("building-review--old/dispatch.md"), 8);
    put(top, &clone.join("building-review--fresh/dispatch.md"), 1);
    // the review tree's, its verdict carried by its copy: its copy keys the unit's content key after its review (`tree::of_unit`), so
    // it is kept whatever its age
    let carried = format!(
        r#"{{"verdict": "PASS", "content_key": "{}"}}"#,
        sheet_key("s", "x", "x")
    );
    tree_snap(
        top,
        &c.clones.join("clone/.git"),
        "glyph-check--tree",
        30,
        Some(&carried),
    );
    put(
        top,
        &c.mirror
            .join(".git/review-snapshot/size-audit--old/clone/x.svg"),
        9,
    );
    // a loose file in the snapshots' directory is no snapshot
    put(top, &clone.join("stray.txt"), 30);
    assert_eq!(
        names(&snapshots(&c, ago(7)), top),
        [
            "diagram/.clones/clone/.git/review-snapshot/building-review--old",
            "diagram/.git/review-snapshot/size-audit--old"
        ]
    );
    // the worktree's .git is a file: no git directory of its own
    let gits = git_dirs(&c).len();
    assert_eq!(gits, 2);
}

// The content key of a sheet's drawing and notes, as the reviews crate's `files_key` hashes them, written out here so the test pins
// the formula rather than calling the code it checks.
fn sheet_key(sheet: &str, svg: &str, notes: &str) -> String {
    let data = format!("{sheet}.svg\0{svg}\0{sheet}.notes.md\0{notes}\0");
    l7r_base::sha256::hex(data.as_bytes())[..16].to_owned()
}

// A review tree's snapshot of `unit` on sheet `s` (its copy's drawing and notes both `x`), `days` idle, and its verdict where given.
fn tree_snap(top: &Path, git: &Path, unit: &str, days: u64, verdict: Option<&str>) {
    let dir = git.join("review-snapshot").join(unit);
    put(top, &dir.join("clone/s.svg"), days);
    put(top, &dir.join("clone/s.notes.md"), days);
    std::fs::write(
        dir.join("tree.json"),
        r#"{"commit": "c", "key": "k", "on": "s"}"#,
    )
    .unwrap();
    File::open(dir.join("tree.json"))
        .unwrap()
        .set_modified(ago(days))
        .unwrap();
    File::open(&dir).unwrap().set_modified(ago(days)).unwrap();
    if let Some(v) = verdict {
        let file = git.join("review-verdicts").join(format!("{unit}.json"));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, v).unwrap();
    }
}

// A review tree's snapshot is kept, whatever its age, only while a verdict is carried by its copy (`prereq::carried`: a PASS or
// NEEDS-WORK whose content key, or whose clean change-scoped round's `to`, is the copy's key); one carrying none goes idle past the
// snapshot age like any other.
// Asserts DISK_SWEPT_BY_AGE.snapshots_by_age.
#[test]
fn a_review_tree_s_snapshot_goes_idle_once_it_carries_no_verdict() {
    let (base, c) = world();
    let top = &*base;
    let git = c.mirror.join(".git");
    let key = sheet_key("s", "x", "x");
    let pass = |k: &str| format!(r#"{{"verdict": "PASS", "content_key": "{k}"}}"#);
    tree_snap(top, &git, "glyph-check--carried", 30, Some(&pass(&key)));
    let scoped = format!(
        r#"{{"verdict": "NEEDS-WORK", "content_key": "old", "scoped": {{"clean": true, "from": "old", "to": "{key}"}}}}"#
    );
    tree_snap(top, &git, "glyph-check--scoped", 30, Some(&scoped));
    let unclean = format!(
        r#"{{"verdict": "PASS", "content_key": "old", "scoped": {{"clean": false, "from": "old", "to": "{key}"}}}}"#
    );
    tree_snap(top, &git, "glyph-check--unclean", 30, Some(&unclean));
    tree_snap(top, &git, "glyph-check--moved", 30, Some(&pass("other")));
    tree_snap(top, &git, "glyph-check--none", 30, None);
    let nr = format!(r#"{{"verdict": "NOT-REVIEWABLE", "content_key": "{key}"}}"#);
    tree_snap(top, &git, "glyph-check--nr", 30, Some(&nr));
    tree_snap(top, &git, "glyph-check--torn", 30, Some("{"));
    // a review in progress: no verdict yet, taken a day ago
    tree_snap(top, &git, "glyph-check--fresh", 1, None);
    assert_eq!(
        names(&snapshots(&c, ago(7)), top),
        [
            "diagram/.git/review-snapshot/glyph-check--moved",
            "diagram/.git/review-snapshot/glyph-check--none",
            "diagram/.git/review-snapshot/glyph-check--nr",
            "diagram/.git/review-snapshot/glyph-check--torn",
            "diagram/.git/review-snapshot/glyph-check--unclean",
        ]
    );
}

// A stand-in for the gate at `<base>/gate`: `reviews owed --root <tree> --units --landing` prints, one a line, the units the file
// `<tree>/owes` lists (none where it is missing), and exits `<tree>/rc`'s code where that file is there.
fn stub_gate(base: &Path) -> PathBuf {
    let gate = base.join("gate");
    // written by `install`, never this process: a parallel test's fork can hold this process's write descriptor open, and the stub's
    // run then fails `Text file busy`, every tree's ask unanswered and nothing taken
    l7r_os::testkit::write_executable(
        &gate,
        "#!/bin/sh\n[ \"$1 $2 $3 $5 $6\" = 'reviews owed --root --units --landing' ] || exit 9\n\
         [ -f \"$4/rc\" ] && exit \"$(cat \"$4/rc\")\"\n\
         [ -f \"$4/owes\" ] && sed 's/$/\\tsize-audit\\tx\\ts\\twhy/' \"$4/owes\"\nexit 0\n",
    );
    gate
}

// A review tree's snapshot carried by its verdict goes idle past the snapshot age once no tree owes its unit: every tree is asked
// `reviews owed --units --landing`, the mirror (never a workspace) excepted; a tree that cannot answer keeps every carried one, and so
// does no gate to ask.
// Asserts DISK_SWEPT_BY_AGE.snapshots_by_age.
#[test]
fn a_carried_snapshot_goes_idle_once_no_tree_owes_its_unit() {
    let (base, mut c) = world();
    let top = &*base;
    let git = c.mirror.join(".git");
    let key = sheet_key("s", "x", "x");
    let pass = format!(r#"{{"verdict": "PASS", "content_key": "{key}"}}"#);
    for unit in [
        "glyph-check--owed",
        "glyph-check--owed-nowhere",
        "glyph-check--mirror-owes",
    ] {
        tree_snap(top, &git, unit, 30, Some(&pass));
    }
    // a carried snapshot still fresh is not asked about at all
    tree_snap(top, &git, "glyph-check--fresh", 1, Some(&pass));
    std::fs::write(c.clones.join("clone/owes"), "glyph-check--owed\n").unwrap();
    // the mirror's answer is not asked: it is never a workspace
    std::fs::write(c.mirror.join("owes"), "glyph-check--mirror-owes\n").unwrap();
    // no gate kept: nothing carried is taken
    c.gate = base.join("no-gate");
    assert!(names(&snapshots(&c, ago(7)), top).is_empty());
    c.gate = stub_gate(top);
    assert_eq!(
        names(&snapshots(&c, ago(7)), top),
        [
            "diagram/.git/review-snapshot/glyph-check--mirror-owes",
            "diagram/.git/review-snapshot/glyph-check--owed-nowhere",
        ]
    );
    // a tree whose ask fails: owed unknown, every carried one kept
    std::fs::write(c.clones.join("wt/rc"), "1").unwrap();
    assert!(names(&snapshots(&c, ago(7)), top).is_empty());
}

// The gate asked is the kept one, in the shared tools' directory, and never one a tree built: an old build's gate, which lists by the
// rules of its day, is not run, so with none kept every carried snapshot stays.
// Asserts DISK_SWEPT_BY_AGE.snapshots_by_age.
#[test]
fn the_gate_asked_is_the_kept_one_and_never_a_trees_own() {
    let (base, mut c) = world();
    let top = &*base;
    let git = c.mirror.join(".git");
    let key = sheet_key("s", "x", "x");
    let pass = format!(r#"{{"verdict": "PASS", "content_key": "{key}"}}"#);
    tree_snap(top, &git, "glyph-check--owed-nowhere", 30, Some(&pass));
    let configured = |k: &str, v: &str| {
        let (home, k, v) = (base.join("home"), k.to_owned(), v.to_owned());
        let env = move |n: &str| match n {
            "HOME" => Some(home.display().to_string()),
            n if n == k => Some(v.clone()),
            _ => None,
        };
        Config::from_env(&env, 4242).gate
    };
    assert_eq!(
        configured("SCRATCH_SWEEP_GATE", "/named/gate"),
        Path::new("/named/gate")
    );
    assert_eq!(
        configured("L7R_TOOLS_DIR", "/tools"),
        Path::new("/tools/good/l7r-gate")
    );
    c.gate = configured("", "");
    assert_eq!(c.gate, base.join("home/.cache/l7r-tools/good/l7r-gate"));
    // a tree's old build, which would say no tree owes anything, is not asked
    c.cargo = base.join("home/.cache/l7r-cargo-target");
    let old = c.cargo.join("clone/tool");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::rename(stub_gate(top), old.join("l7r-gate")).unwrap();
    assert!(names(&snapshots(&c, ago(7)), top).is_empty());
    let kept = c.gate.parent().unwrap();
    std::fs::create_dir_all(kept).unwrap();
    std::fs::rename(stub_gate(top), &c.gate).unwrap();
    assert_eq!(
        names(&snapshots(&c, ago(7)), top),
        ["diagram/.git/review-snapshot/glyph-check--owed-nowhere"]
    );
}

// A hand-made copy of an event log beside it goes idle past the sweep's age; the logs themselves, and the layout cutover's `.pre-463`
// files outside the event logs' directory, never.
// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn an_event_log_s_copy_goes_idle_and_the_log_never() {
    let (base, c) = world();
    let top = &*base;
    let events = c.mirror.join(".git/l7r-events");
    put(top, &events.join("449-rust-codebase.jsonl.pre-t168"), 10);
    put(top, &events.join("449-rust-codebase.jsonl"), 10);
    put(top, &events.join("450-x.jsonl.pre-t9"), 1);
    put(
        top,
        &c.clones
            .join("clone/.git/l7r-events/400-y.jsonl.pre-refile"),
        10,
    );
    put(top, &c.mirror.join(".git/pairing-key.pre-463"), 10);
    assert_eq!(
        names(&event_copies(&c, ago(3)), top),
        [
            "diagram/.clones/clone/.git/l7r-events/400-y.jsonl.pre-refile",
            "diagram/.git/l7r-events/449-rust-codebase.jsonl.pre-t168"
        ]
    );
}

// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_dead_store_of_the_generation_cache_goes_idle_and_the_live_one_never() {
    let (base, c) = world();
    let top = &*base;
    put(top, &c.clones.join("clone/.gencache/rolls/ab/x.json"), 18);
    put(top, &c.clones.join("clone/.gencache/rust/reads.tsv"), 40);
    put(top, &c.clones.join("clone/.gencache/ast-426/x"), 1);
    put(top, &c.clones.join("wt/.gencache/h10/x"), 30);
    put(top, &c.mirror.join(".gencache/rust/entries/x"), 40);
    assert_eq!(
        names(&dead_stores(&c, ago(3)), top),
        [
            "diagram/.clones/clone/.gencache/rolls",
            "diagram/.clones/wt/.gencache/h10"
        ]
    );
}

// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn a_landing_takes_its_tasks_directories_in_the_git_directory_and_never_a_note_or_a_log() {
    let (base, c) = world();
    let top = &*base;
    let git = c.clones.join("clone/.git");
    for f in [
        "t204/tree/a.rs",
        "t204-land.log",
        "t2040/x",
        "t31-parked/x",
        "tmp.x/y",
        "l7r-handoffs/T204-scratch/run.sh",
        "l7r-handoffs/T204-a1b2c3.md",
        "l7r-handoffs/T2041-scratch/x",
        "l7r-handoffs/T31-scripts/x",
        "l7r-handoffs/probe/x",
    ] {
        put(top, &git.join(f), 0);
    }
    assert_eq!(
        names(&landed(&git, &[204, 31]), &git),
        [
            "l7r-handoffs/T204-scratch",
            "l7r-handoffs/T31-scripts",
            "t204",
            "t31-parked"
        ]
    );
    assert!(landed(&git, &[]).is_empty());
    assert!(landed(&base.join("no-such"), &[204]).is_empty());
    assert_eq!(number("t31-parked", 't'), Some(31));
    assert_eq!(number("T432-scratch", 'T'), Some(432));
    assert_eq!(number("tmp.x", 't'), None);
    assert_eq!(number("probe", 'T'), None);
}

// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn a_landing_takes_its_tasks_scratch_worlds_in_its_own_session_s_scratchpad_by_whole_number() {
    let (base, mut c) = world();
    let top = &*base;
    c.root = base.join("root");
    c.keep = "sess".to_owned();
    let pad = c.root.join("-diagram--clones-x/sess/scratchpad");
    for f in [
        "t51-a.txt",
        "t515-b/x",
        "t51/x",
        "t51x.log",
        "tmp.y",
        "notes.md",
    ] {
        put(top, &pad.join(f), 0);
    }
    put(top, &c.root.join("-diagram/other/scratchpad/t51-c"), 0);
    // an entry holding a registered worktree's tree stays
    let tree = pad.join("t51-wt/tree");
    std::fs::create_dir_all(tree.parent().unwrap()).unwrap();
    crate::guards::scratch_sweep_hooks::sweep::fixture::worktree(&c.clones, &tree);
    assert_eq!(
        names(&scratchpad(&c, "9", &[51], &[]), &pad),
        ["t51", "t51-a.txt", "t51x.log"]
    );
    assert_eq!(names(&scratchpad(&c, "9", &[515], &[]), &pad), ["t515-b"]);
    assert!(scratchpad(&c, "9", &[], &[]).is_empty());
    c.keep = String::new();
    assert!(scratchpad(&c, "9", &[51], &[]).is_empty());
}

// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn an_entry_naming_its_feature_is_taken_by_that_feature_s_landing_alone() {
    let (base, mut c) = world();
    let top = &*base;
    c.root = base.join("root");
    c.keep = "sess".to_owned();
    let pad = c.root.join("-diagram/sess/scratchpad");
    for f in [
        "473-t05-a.log",
        "473-t05/x",
        "473-t5.txt",
        "473-t050.log",
        "471-t05-b.log",
        "4730-t05.log",
        "473-05.log",
        "473-t.log",
        "t05-bare.log",
    ] {
        put(top, &pad.join(f), 0);
    }
    // the number held from bare entries (another feature's open box) is still the named entries' to take
    assert_eq!(
        names(&scratchpad(&c, "473-disk-scratch-hygiene", &[], &[5]), &pad),
        ["473-t05", "473-t05-a.log", "473-t5.txt"]
    );
    assert_eq!(
        names(&scratchpad(&c, "473", &[5], &[5]), &pad),
        ["473-t05", "473-t05-a.log", "473-t5.txt", "t05-bare.log"]
    );
    assert_eq!(
        names(&scratchpad(&c, "471", &[], &[5]), &pad),
        ["471-t05-b.log"]
    );
    assert!(scratchpad(&c, "473", &[], &[]).is_empty());
    assert_eq!(feature_named("473-t05-a.log"), Some(("473", 5)));
    assert_eq!(feature_named("473-t"), None);
    assert_eq!(feature_named("t05"), None);
    assert_eq!(feature_named("-t05"), None);
    assert_eq!(
        feature_named("standalone-s2-x.log"),
        Some(("standalone", 2))
    );
    assert_eq!(feature_named("standalone-t2"), None);
    assert_eq!(feature_named("473-s2"), None);
}

// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn another_feature_s_start_holds_the_number_while_its_task_is_open_whatever_its_age() {
    let base = TempDir::new("guard-sweep-open-elsewhere");
    let git = base.join("clone/.git");
    std::fs::create_dir_all(&git).unwrap();
    let specs = base.join("clone/specs/open/features");
    for (dir, text) in [
        (
            "417-seeds",
            "- [ ] T163 open\n- [x] T164 done\n- [ ] T1650 other\n",
        ),
        ("451-time", "- [ ] T170 ours\n"),
    ] {
        std::fs::create_dir_all(specs.join(dir)).unwrap();
        std::fs::write(specs.join(dir).join("tasks.md"), text).unwrap();
    }
    let starts = git.join("task-starts.jsonl");
    std::fs::write(
        &starts,
        [
            r#"{"feature": "417-seeds", "task": "T163", "utc": "2000-01-01T00:00:00Z"}"#,
            r#"{"feature": "417-seeds", "task": "T164", "utc": "2000-01-01T00:00:00Z"}"#,
            r#"{"feature": "417-seeds", "task": "T165", "utc": "2000-01-01T00:00:00Z"}"#,
            r#"{"feature": "451-time", "task": "T170", "utc": "2000-01-01T00:00:00Z"}"#,
            r#"{"feature": "999-gone", "task": "T171", "utc": "2000-01-01T00:00:00Z"}"#,
            r#"{"feature": "417-seeds", "task": "T172", "utc": "2000-01-01T00:00:00Z"}"#,
            r#"{"unstart": {"feature": "417-seeds", "task": "T172"}, "utc": "2000-01-01T00:00:01Z"}"#,
            "not json",
        ]
        .join("\n"),
    )
    .unwrap();
    // open elsewhere: held; ticked elsewhere, a T1650 for a T165, our own feature's, unstarted: not; no tasks.md to read: held
    assert_eq!(
        open_elsewhere(&starts, "451", &[163, 164, 165, 170, 171, 172]),
        [163, 171]
    );
    assert!(open_elsewhere(&base.join("none.jsonl"), "451", &[163]).is_empty());
}

// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn every_open_number_of_another_feature_holds_whether_started_or_not() {
    let base = TempDir::new("guard-sweep-open-unstarted");
    let git = base.join("clone/.git");
    std::fs::create_dir_all(&git).unwrap();
    let specs = base.join("clone/specs/open/features");
    for (dir, file, text) in [
        // 451: its moved boxes ticked in tasks-done.md, one open of its own
        (
            "451-time",
            "tasks-done.md",
            "- [x] T22 Withdrawn 2026-11-27: moved to 462 as 451 T22\n- [x] T40 landed\n",
        ),
        ("451-time", "tasks.md", "- [ ] T537 open\n"),
        // 462: a moved task keeps its 451 id, open here
        (
            "462-backlog",
            "tasks.md",
            "- [ ] T22 (451 T22) moved\n- [X] T23 done\n",
        ),
        // 461: open, never started; an old feature's bold zero-padded id; a box with no id
        (
            "461-lane",
            "tasks.md",
            "- [ ] T50 open\n  - [ ] **T007** old form\n- [ ] GM review\n- [x] T60 done\n",
        ),
    ] {
        std::fs::create_dir_all(specs.join(dir)).unwrap();
        std::fs::write(specs.join(dir).join(file), text).unwrap();
    }
    // no start at all: task-starts.jsonl holds nothing
    let starts = git.join("task-starts.jsonl");
    std::fs::write(&starts, "").unwrap();
    // 451 lands: 461's open T50 and T7 and 462's open T22 hold; ticked T60 and T23, and 451's own, do not
    assert_eq!(
        open_elsewhere(&starts, "451", &[7, 22, 23, 40, 50, 60, 537]),
        [7, 22, 50]
    );
    // 462 lands its moved T22: 451's ticked line moved to it holds nothing; 451's open T537 holds, by name or number
    assert_eq!(open_elsewhere(&starts, "462", &[22, 537]), [537]);
    assert_eq!(open_elsewhere(&starts, "462-backlog", &[22, 537]), [537]);
    // 461 lands: 462's open T22 holds it, whatever 451 ticked
    assert_eq!(open_elsewhere(&starts, "461", &[22, 40, 50]), [22]);
}

// The GitHub credential file, and a directory holding it, are never an entry of any plan: here a landed task's scratch directory
// holding one (a dummy) is left while its neighbor goes.
// Asserts DISK_SWEPT_BY_AGE.live_kept.
#[test]
fn the_credential_file_and_a_directory_holding_it_are_never_swept() {
    let (base, c) = world();
    let git = c.clones.join("clone/.git");
    put(&base, &git.join(CREDENTIALS), 9);
    put(&base, &git.join("t204").join(CREDENTIALS), 9);
    put(&base, &git.join("t31/land.log"), 9);
    assert!(credentials_kept(&git.join(CREDENTIALS)));
    assert!(credentials_kept(&git.join("t204")));
    assert!(credentials_kept(&git));
    assert!(!credentials_kept(&git.join("t31")));
    let planned: Vec<PathBuf> = landed_leftovers(&c, &git, &[204, 31])
        .into_iter()
        .map(|i| i.path)
        .collect();
    assert_eq!(planned, vec![git.join("t31")]);
    assert!(git.join("t204").join(CREDENTIALS).exists());
}

// The file is found however deep an entry holds it, as a scratch clone's `.git` does: the entry is in no plan, and a removal handed one
// planned before the file came leaves it. A neighbor whose file only has a name like it still goes.
// Asserts DISK_SWEPT_BY_AGE.live_kept.
#[test]
fn an_entry_holding_the_credential_file_deeper_is_never_planned() {
    let (base, c) = world();
    let git = c.clones.join("clone/.git");
    let deep = git.join("t204/clone/.git").join(CREDENTIALS);
    put(&base, &deep, 9);
    put(&base, &git.join("t31/a/b/github-credentials.md"), 9);
    let planned = landed_leftovers(&c, &git, &[204, 31]);
    let paths: Vec<&Path> = planned.iter().map(|i| i.path.as_path()).collect();
    assert_eq!(paths, [git.join("t31")]);
    assert!(remove(&planned[0]));
    assert!(!git.join("t31").exists());
}

// Asserts DISK_SWEPT_BY_AGE.live_kept.
#[test]
fn a_removal_leaves_an_entry_the_credential_file_came_to_after_the_plan() {
    let (base, c) = world();
    let entry = c.clones.join("clone/.git/t204");
    let deep = entry.join("clone/.git").join(CREDENTIALS);
    put(&base, &deep, 9);
    let planned = Item {
        path: entry,
        bytes: 0,
        why: "planned before the file came",
    };
    assert!(!remove(&planned));
    assert!(deep.exists());
}

// A directory that cannot be read may hold the file, so its entry is kept.
// Asserts DISK_SWEPT_BY_AGE.live_kept.
#[test]
fn an_entry_with_an_unreadable_directory_is_kept() {
    let (base, c) = world();
    let entry = c.clones.join("clone/.git/t204");
    let locked = entry.join("a/locked");
    put(&base, &locked.join("f"), 9);
    assert!(!credentials_kept(&entry));
    std::fs::set_permissions(&locked, PermissionsExt::from_mode(0o000)).unwrap();
    let kept = credentials_kept(&entry);
    std::fs::set_permissions(&locked, PermissionsExt::from_mode(0o755)).unwrap();
    assert!(kept);
}

// The coordinator's entry in the registry of the common directory `common`, which is what makes a tree read as the develop branch
// layout.
fn name_coordinator(common: &Path, tree: &Path) {
    l7r_text::builder_pool::write(
        common,
        &[l7r_text::builder_pool::Tree {
            tree: tree.to_path_buf(),
            feature: String::new(),
            tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        }],
    )
    .unwrap();
}

// In the develop branch layout the trees stand under the main checkout's `.worktrees/`, each `.git` a file naming the mirror's common
// directory: their dead stores go as a clone's do, and their scratch is the mirror's git directory's, read once.
// Asserts DISK_SWEPT_BY_AGE.snapshots_by_age.
// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn in_the_develop_branch_layout_the_worktrees_leftovers_are_swept() {
    let (base, c) = world();
    let top = &*base;
    let own = c.mirror.join(".worktrees");
    for role in ["coordinator", "b1"] {
        std::fs::create_dir_all(own.join(role)).unwrap();
        std::fs::write(
            own.join(role).join(".git"),
            format!("gitdir: ../../.git/worktrees/{role}\n"),
        )
        .unwrap();
    }
    name_coordinator(&c.mirror.join(".git"), &own.join("coordinator"));
    put(top, &own.join("b1/.gencache/rolls/x"), 30);
    put(top, &own.join("b1/.gencache/rust/x"), 30);
    put(top, &own.join("coordinator/.gencache/h10/x"), 30);
    put(top, &c.mirror.join(".git/review-snapshot/u--old/x"), 9);
    assert_eq!(
        names(&dead_stores(&c, ago(3)), top),
        [
            "diagram/.worktrees/b1/.gencache/rolls",
            "diagram/.worktrees/coordinator/.gencache/h10"
        ]
    );
    // the trees' `.git` files are no git directories of their own: the mirror's, once
    assert_eq!(
        names(&snapshots(&c, ago(7)), top),
        ["diagram/.git/review-snapshot/u--old"]
    );
}

// In the develop branch layout `task-starts.jsonl` is in the main checkout's git directory, whose parent is the main checkout. The
// open boxes are not read there but in the coordinator's tree, which holds the live `specs/`.
// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn in_the_develop_branch_layout_the_open_boxes_are_the_coordinator_s() {
    let base = TempDir::new("guard-sweep-open-layout");
    let git = base.join("diagram/.git");
    std::fs::create_dir_all(&git).unwrap();
    let coordinator = base.join("diagram/.worktrees/coordinator");
    name_coordinator(&git, &coordinator);
    // the main checkout's specs lag: 417's T163 ticked there, open in the coordinator's tree
    for (tree, text) in [
        (base.join("diagram"), "- [x] T163 done\n"),
        (coordinator.clone(), "- [ ] T163 open\n"),
    ] {
        let dir = tree.join("specs/open/features/417-seeds");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("tasks.md"), text).unwrap();
    }
    let starts = git.join("task-starts.jsonl");
    std::fs::write(&starts, "").unwrap();
    assert_eq!(open_elsewhere(&starts, "451", &[163]), [163]);
    // no coordinator's entry: the common directory's parent
    std::fs::remove_file(git.join(l7r_text::builder_pool::FILE)).unwrap();
    assert!(open_elsewhere(&starts, "451", &[163]).is_empty());
}

// A number open in a feature of the new spec layout holds as one in the old layout does, and its feature is read, never held as
// unreadable.
// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn an_open_number_of_a_moved_feature_holds() {
    let base = TempDir::new("guard-sweep-open-moved");
    let git = base.join("clone/.git");
    std::fs::create_dir_all(&git).unwrap();
    let homes = base.join("clone/specs/open/features");
    for (dir, text) in [
        ("417-seeds", "- [ ] T163 open\n- [x] T164 done\n"),
        ("451-time", "- [ ] T170 ours\n"),
    ] {
        std::fs::create_dir_all(homes.join(dir)).unwrap();
        std::fs::write(homes.join(dir).join("tasks.md"), text).unwrap();
    }
    let starts = git.join("task-starts.jsonl");
    let start = r#"{"feature": "417-seeds", "task": "T164", "utc": "2000-01-01T00:00:00Z"}"#;
    std::fs::write(&starts, start).unwrap();
    assert_eq!(open_elsewhere(&starts, "451", &[163, 164, 170]), [163]);
}
