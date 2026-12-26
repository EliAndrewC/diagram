// The red's end-to-end tests, few because each needs a repository of its own: what only git and `make` show. Every rule around them
// is its decider's, tested on outcomes beside it (`onto`, `hunks`, `candidate::step`, `bisect::gate`, `out::step`); each test here
// says why no description stands in for it.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use serde_json::json;

use super::super::super::super::Lane;
use super::super::bisect::chains::menders_in;
use super::super::bisect::gate;
use super::super::bisect::step::Point;
use super::super::*;

// A clone whose base holds the feature's spec directory and a `make done` that passes; `f.txt` then written `x` by `e`, `y`, `z`,
// with `r1` (made at `y`) and `r2` (made at `z`) each its deletion, the stand-in of an ejection's revert.
struct World {
    _dir: l7r_os::tempdir::TempDir,
    root: PathBuf,
    common: PathBuf,
    base: String,
    e: String,
    y: String,
    r1: String,
}

fn at(root: &Path, rel: &str, text: &str) -> String {
    commit(root, rel, text);
    git(root, &["rev-parse", "HEAD"])
}

fn gone(root: &Path, from: &str) -> String {
    git(root, &["checkout", "-q", "--detach", from]);
    git(root, &["rm", "-q", "f.txt"]);
    git(root, &["commit", "-qm", "revert"]);
    git(root, &["rev-parse", "HEAD"])
}

fn world(tag: &str) -> World {
    let dir = l7r_os::tempdir::TempDir::new(tag);
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    commit(
        &root,
        "specs/open/features/461-x/tasks.md",
        "- [ ] T01 one\n",
    );
    let base = at(&root, "Makefile", "done:\n\t@true\n");
    // e's record file beside its code: a revert of e alone puts it back as the tree has it
    put(&root, "specs/open/features/461-x/notes.md", "n\n");
    let e = at(&root, "f.txt", "x\n");
    let y = at(&root, "f.txt", "y\n");
    let r1 = gone(&root, &y);
    git(&root, &["checkout", "-q", "--detach", &y]);
    let z = at(&root, "f.txt", "z\n");
    gone(&root, &z);
    git(&root, &["checkout", "-q", "--detach", &base]);
    let common = root.join(".git");
    World {
        _dir: dir,
        root,
        common,
        base,
        e,
        y,
        r1,
    }
}

fn lane(w: &World) -> Lane<'_> {
    Lane {
        common: &w.common,
        now: &|| 0.0,
        env: &|_| None,
        moved: Box::leak(Box::default()),
    }
}

fn hand_in(commit: &str) -> HandIn {
    HandIn {
        feature: "461".to_owned(),
        tasks: vec!["T01".to_owned()],
        commit: commit.to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

// The tree put back clean and checked out at `to`.
fn reset(w: &World, to: &str) {
    clean(&w.root);
    git(&w.root, &["checkout", "-q", "--detach", to]);
}

// A tasks.md where git's own merge would lay a box twice: `[b0, main, filing, change]`, `main` holding T27 mid-file. `filing` (T26
// appended at `b0`) then `change` (T27 appended after it), picked onto `main`, are git's clean merge laying T27 at the end again.
fn boxed_twice(w: &World) -> [String; 4] {
    let rel = "specs/open/features/461-x/tasks.md";
    git(&w.root, &["checkout", "-q", "--detach", &w.base]);
    let b0 = at(&w.root, rel, "- [ ] T01 one\n- [ ] T02 two\n");
    let boxed = "- [ ] T27 three\n      research: rendering\n";
    let main = at(
        &w.root,
        rel,
        &format!("- [ ] T01 one\n{boxed}- [ ] T02 two\n"),
    );
    git(&w.root, &["checkout", "-q", "--detach", &b0]);
    let filed = "- [ ] T01 one\n- [ ] T02 two\n- [ ] T26 four\n";
    let filing = at(&w.root, rel, filed);
    let change = at(&w.root, rel, &format!("{filed}{boxed}"));
    [b0, main, filing, change]
}

// T27's count in `rel` at batch `id`'s candidate ref.
fn t27_at(w: &World, id: &str) -> usize {
    let tip = git(&w.root, &["rev-parse", &ref_of(id)]);
    let text = git(
        &w.root,
        &["show", &format!("{tip}:specs/open/features/461-x/tasks.md")],
    );
    text.matches("T27").count()
}

// Ten numbered lines, line 1 and line 9 as given.
fn ten(one: &str, nine: &str) -> String {
    (1..=10)
        .map(|i| match i {
            1 => format!("{one}\n"),
            9 => format!("{nine}\n"),
            _ => format!("{i}\n"),
        })
        .collect()
}

// A crate's file, its fix-up mending lines 1 and 9 where the set rewrote line 9, so that one of its hunks applies and the other
// does not, and the tree's `make rust-compiles` as `rule` gives it: the fix-up's sha, and the set's.
fn crate_carry(w: &World, rule: &str) -> (String, String) {
    reset(w, &w.y);
    put(&w.root, "rust/c/Cargo.toml", "[package]\nname = \"c\"\n");
    put(&w.root, "rust/c/src/lib.rs", &ten("1", "9"));
    put(&w.root, "notes.txt", "n\n");
    put(
        &w.root,
        "Makefile",
        &format!("done:\n\t@true\nrust-compiles:\n\t{rule}\n"),
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the base"]);
    let b = git(&w.root, &["rev-parse", "HEAD"]);
    put(&w.root, "rust/c/src/lib.rs", &ten("1 mended", "9 mended"));
    put(&w.root, "notes.txt", "n mended\n");
    git(&w.root, &["commit", "-qam", "the fix-up"]);
    let fix = git(&w.root, &["rev-parse", "HEAD"]);
    reset(w, &b);
    put(&w.root, "rust/c/src/lib.rs", &ten("1", "9 theirs"));
    git(&w.root, &["commit", "-qam", "the set"]);
    (fix, git(&w.root, &["rev-parse", "HEAD"]))
}

// The first commit of `root`, holding `rel` as `text`.
fn commit_first(root: &Path, rel: &str, text: &str) -> String {
    put(root, rel, text);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the base"]);
    git(root, &["rev-parse", "HEAD"])
}

// A tip brought onto main by each of its ways: git's merge stopped and finished by the archive's rule, main's copies of the tip's
// changes taken by their steps, and a file git cannot merge settled by the taking's rules, one that no rule settles left clean on
// the tip. End to end because each way is git's merge or another crate's rule over real merges, which no outcome stands in for
// (`onto`'s decider orders them).
#[test]
fn a_tip_is_brought_onto_main_by_the_archive_s_rule_main_s_copies_and_the_taking_s_rules() {
    by_the_archive_s_rule();
    by_main_s_copies();
    by_the_taking_s_rules();
}

// A prefix brought onto main where main's tick and the prefix's each numbered an archive part alike, so that the merge stops on the
// archive's index and note alone, is finished by the archive's rule, the prefix's part renumbered after main's.
fn by_the_archive_s_rule() {
    let dir = l7r_os::tempdir::TempDir::new("lane-red-archive");
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let d = root.join("specs/open/features/461-x");
    let tick = |t: &str| {
        put(
            &d,
            "tasks-done.md",
            &format!("# 461-x - ticked\n\n- [x] {t} ticked\n"),
        );
        l7r_records::features::archive::fold(&d, true).unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", &format!("{t} ticked")]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let base = tick("T1");
    tick("T240");
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", &base]);
    let tip = tick("T92");
    // the lane's tree stands at origin/main when a prefix is brought onto it
    git(
        &root,
        &["checkout", "-q", "--detach", "refs/remotes/origin/main"],
    );
    assert!(onto_main(&root, &tip));
    assert!(d.join("archive/tasks-done/003-T92-T92.md").exists());
    assert_eq!(git(&root, &["rev-parse", "HEAD^1"]), tip);
}

// A candidate whose main holds a copy of a change the tip holds and has built on since is brought onto main, the tip's own side
// kept. Git's one merge would stop in the line both sides changed, and the batch would be filed as unmerged.
fn by_main_s_copies() {
    let dir = l7r_os::tempdir::TempDir::new("lane-red-copies");
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let commit = |rel: &str, text: &str, subject: &str| {
        put(&root, rel, text);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", subject]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let base = commit("code.rs", "one\n", "the base");
    commit("ejected.rs", "e\n", "T1: ejected");
    let change = commit("code.rs", "two\n", "T2: landed");
    let tip = commit("code.rs", "three\n", "T3: built on it");
    git(&root, &["checkout", "-q", "--detach", &base]);
    assert!(l7r_gate_land_carry::pick_copy(&root, &change)
        .unwrap()
        .is_some());
    let main = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", &main]);
    assert!(onto_main(&root, &tip));
    assert_eq!(
        git(&root, &["rev-list", "--parents", "-n1", "HEAD"])
            .split_once(' ')
            .unwrap()
            .1,
        format!("{tip} {main}")
    );
    assert_eq!(git(&root, &["diff", "--name-only", &tip, "HEAD"]), "");
}

// A main that added an entry to an ident's list of untested tests where the tip took its neighbors out is brought on by the
// taking's rules; a file no rule settles still stops, the tree left clean on the tip.
fn by_the_taking_s_rules() {
    let dir = l7r_os::tempdir::TempDir::new("lane-red-rules");
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let at = "docs/process/FLOW_RULE/ident.json";
    let json = |files: &[&str]| {
        let list: Vec<String> = files
            .iter()
            .map(|f| format!("    {{\"tests\": \"{f}\", \"why\": \"plumbing\"}}"))
            .collect();
        format!(
            "{{\n  \"untested_by_design\": [\n{}\n  ]\n}}\n",
            list.join(",\n")
        )
    };
    // each its own subject: two commits of one author, second and subject read as copies (`take_main/copies.rs`)
    let commit = |subject: &str, from: &str, rel: &str, text: &str| {
        git(&root, &["checkout", "-q", "--detach", from]);
        put(&root, rel, text);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", subject]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let base = commit_first(&root, at, &json(&["a.rs", "b.rs", "c.rs"]));
    let tip = commit("the tip", &base, at, &json(&["a.rs"]));
    let main = commit(
        "main's own",
        &base,
        at,
        &json(&["a.rs", "b.rs", "seams.rs", "c.rs"]),
    );
    assert!(onto_main(&root, &tip));
    let parents = git(&root, &["rev-list", "--parents", "-n1", "HEAD"]);
    assert_eq!(parents.split_once(' ').unwrap().1, format!("{tip} {main}"));
    let merged = std::fs::read_to_string(root.join(at)).unwrap();
    assert_eq!(merged, json(&["a.rs", "seams.rs"]));
    // code both sides changed differently: no rule settles it
    let tip = commit("the tip's code", &base, "code.rs", "two\n");
    commit("main's code", &base, "code.rs", "three\n");
    assert!(!onto_main(&root, &tip));
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), tip);
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

// A prefix gated alone: a span's revert that does not pick at the prefix taken as its change's revert, and one that picks taken as
// it is, each gated green with the reverts on its `run` line; a `make done` red in f.txt's coverage read as its unit, and the same
// red where the fix-up fixed that unit no red prefix. End to end because the spans are git's picks and reverts, and the red units
// `make done`'s output read by `attribute` (`bisect::gate`'s decider orders them).
#[test]
fn a_prefix_gated_alone_applies_its_spans_and_reads_make_done_s_red() {
    let w = world("lane-red-gate");
    let l = lane(&w);
    let h = hand_in(&w.e);
    let todo = [&h];
    // the batch's red, its output none yet
    let mut sought = crate::run::bare::redden(&[], &[]);
    sought.attempt = w.common.join("whole.log").to_string_lossy().into_owned();
    // no session's environment reaches the test
    assert_eq!((l.env)("L7R_EVENTS_DIR"), None);
    // the line y wrote is taken out by r1 after it: git's blame names r1 the commit that mends y
    let point = |sha: &String| Point {
        sha: sha.clone(),
        change: None,
        merge: false,
    };
    let chain = [point(&w.y), point(&w.r1)];
    assert_eq!(menders_in(&w.root)(&chain, 0), [1]);
    // at e: r1 does not pick, e's revert does; the gate runs, green
    reset(&w, &w.e);
    let span = (0, w.e.clone(), 1, w.r1.clone());
    assert_eq!(
        gate(
            &l,
            "lane-1",
            &w.root,
            &todo,
            &[span.clone()],
            &w.e,
            (1, 1),
            (&[], &sought)
        ),
        Ok(true)
    );
    let run = crate::log::read(&w.common).to_vec().pop().unwrap();
    assert_eq!(run["reverted"], json!([w.r1]));
    // at y: r1 itself picks; the gate runs, green
    reset(&w, &w.y);
    assert_eq!(
        gate(
            &l,
            "lane-1",
            &w.root,
            &todo,
            &[span],
            &w.y,
            (1, 1),
            (&[], &sought)
        ),
        Ok(true)
    );
    let red = "done:\n\t@echo 'f.txt - lines no test reaches: 1'; exit 1\n";
    // red in f.txt's coverage: its unit on the run line, and no fix-up's
    reset(&w, &w.e);
    put(&w.root, "Makefile", red);
    assert_eq!(
        gate(
            &l,
            "lane-1",
            &w.root,
            &todo,
            &[],
            &w.e,
            (1, 2),
            (&[], &sought)
        ),
        Ok(false)
    );
    let run = crate::log::read(&w.common).to_vec().pop().unwrap();
    let units: Vec<String> = serde_json::from_value(run["red"].clone()).unwrap();
    assert_eq!(units.len(), 1, "{run}");
    assert!(units[0].ends_with("f.txt cover-run"), "{units:?}");
    // the same red where the fix-up fixed that unit: no red prefix
    reset(&w, &w.e);
    put(&w.root, "Makefile", red);
    assert_eq!(
        gate(
            &l,
            "lane-1",
            &w.root,
            &todo,
            &[],
            &w.e,
            (1, 3),
            (&units, &sought)
        ),
        Ok(true)
    );
    // red in the batch's own test is a red prefix, in another test alone none
    let failing = |test: &str| format!("thread '{test}' panicked at gate/x/src/{test}.rs:1:1:");
    std::fs::write(&sought.attempt, failing("the_batch_s")).unwrap();
    for (n, test, green) in [(4, "the_batch_s", false), (5, "cured_later", true)] {
        reset(&w, &w.e);
        let red = format!("done:\n\t@echo \"{}\"; exit 1\n", failing(test));
        put(&w.root, "Makefile", &red);
        let came = gate(
            &l,
            "lane-1",
            &w.root,
            &todo,
            &[],
            &w.e,
            (1, n),
            (&[], &sought),
        );
        assert_eq!(came, Ok(green), "{test}");
    }
}

// The cut's candidate takes an ejection again: a `revert` line whose `to` does not pick at the cut takes its change out by `git
// revert` alone, its record put back; one whose `commits` pick goes through `land`'s `pick_copy`, which does not lay again a box
// the cut holds. End to end because a revert alone and a copy's box are git's and `pick_copy`'s work on real trees
// (`candidate::step` orders them).
#[test]
fn the_cut_s_candidate_takes_an_ejection_again_by_a_revert_alone_or_a_copy() {
    let w = world("lane-red-reform");
    let l = lane(&w);
    let line = |id: &str, fields: serde_json::Value| {
        let mut v = fields;
        v["batch"] = json!(id);
        v["branch"] = json!(ref_of(id));
        crate::log::append(&w.common, "2026-11-29T00:00:00Z", "revert", &v).unwrap();
    };
    // at e: e's line, with no `commits`, its `to` r1 - which does not pick at e, so e is reverted alone
    line("lane-2", json!({"reverted": w.e, "to": w.r1}));
    assert_eq!(reform(&l, "lane-2", &w.root, &w.e), Ok(()));
    let formed = git(&w.root, &["rev-parse", &ref_of("lane-2")]);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{formed}^")]), w.e);
    assert!(!w.root.join("f.txt").exists());
    assert!(w.root.join("specs/open/features/461-x/notes.md").exists());
    // at a cut holding T27 mid-file: the line's `commits` picked by `pick_copy`, T27 laid once
    let [b0, main, filing, change] = boxed_twice(&w);
    line(
        "lane-7",
        json!({"reverted": b0, "commits": [filing, change]}),
    );
    assert_eq!(reform(&l, "lane-7", &w.root, &main), Ok(()));
    assert_eq!(t27_at(&w, "lane-7"), 1);
}

// The fix-up taken hunk by hunk: of a file both changed, the fix-up's hunk HEAD's side does not touch rides and the conflicting one
// is HEAD's; a file both added, one the fix-up deleted that HEAD changed, and one HEAD lacks stay HEAD's; a carry that does not
// compile is not committed, and one that compiles rides, its crates checked once each; a bisection's prefix that lacks the fix-up
// takes it. End to end because the take is `git merge-file`'s over real blobs and the check `make rust-compiles` (`hunks`' decider
// orders them).
#[test]
fn the_fix_up_rides_with_each_hunk_that_applies_and_compiles() {
    let w = world("lane-red-hunks");
    reset(&w, &w.y);
    put(&w.root, "m.txt", &ten("1", "9"));
    put(&w.root, "del.txt", "d\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the base"]);
    let b = git(&w.root, &["rev-parse", "HEAD"]);
    put(&w.root, "m.txt", &ten("1 mended", "9 mended"));
    put(&w.root, "both.txt", "fix\n");
    put(&w.root, "f.txt", "mended\n");
    git(&w.root, &["rm", "-q", "del.txt"]);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the fix-up"]);
    let fix = git(&w.root, &["rev-parse", "HEAD"]);
    reset(&w, &b);
    put(&w.root, "m.txt", &ten("1", "9 theirs"));
    put(&w.root, "both.txt", "head\n");
    put(&w.root, "del.txt", "d changed\n");
    git(&w.root, &["rm", "-q", "f.txt"]);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the set"]);
    let set = git(&w.root, &["rev-parse", "HEAD"]);
    assert!(hunks::carry_leaving(&w.root, &fix, &[]));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD^"]), set);
    let read = |p: &str| std::fs::read_to_string(w.root.join(p)).unwrap();
    assert_eq!(read("m.txt"), ten("1 mended", "9 theirs"));
    assert_eq!(read("both.txt"), "head\n");
    assert_eq!(read("del.txt"), "d changed\n");
    assert!(!w.root.join("f.txt").exists());
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
    let (fix, set) = crate_carry(&w, "@exit 1");
    assert!(!hunks::carry_leaving(&w.root, &fix, &[]));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD"]), set);
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
    let (fix, set) = crate_carry(&w, "@printf '%s\\n' '$(CRATE)' >> ../checked");
    assert!(hunks::carry_leaving(&w.root, &fix, &[]));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD^"]), set);
    let checked = std::fs::read_to_string(w.root.join("../checked")).unwrap();
    assert_eq!(checked, "rust/c\n");
    // the bisection's prefix takes the fix-up once - none where the prefix holds it or the batch has none
    reset(&w, &w.y);
    let fix = at(&w.root, "fixed.txt", "fixed\n");
    super::super::bisect::ride(&w.root, Some(&fix));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD"]), fix);
    reset(&w, &w.y);
    super::super::bisect::ride(&w.root, None);
    assert_eq!(git(&w.root, &["rev-parse", "HEAD"]), w.y);
    at(&w.root, "prefix.txt", "p\n");
    super::super::bisect::ride(&w.root, Some(&fix));
    assert_eq!(git(&w.root, &["show", "HEAD:fixed.txt"]), "fixed");
    // a prefix without the change that made `n/` (held out, or later in the chain) takes the fix-up without the file it adds there,
    // though its pick goes through; one that holds the change takes it whole
    reset(&w, &w.y);
    let maker = at(&w.root, "n/made.txt", "made\n");
    put(&w.root, "n/fixed.txt", "fixed\n");
    let fix = at(&w.root, "g.txt", "g\n");
    reset(&w, &w.y);
    super::super::bisect::ride(&w.root, Some(&fix));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD^"]), w.y);
    let laid = |of: &str| {
        git(
            &w.root,
            &["show", "--no-renames", "--format=", "--name-only", of],
        )
    };
    assert_eq!(laid("HEAD"), "g.txt");
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
    reset(&w, &maker);
    at(&w.root, "beside.txt", "b\n");
    super::super::bisect::ride(&w.root, Some(&fix));
    assert_eq!(laid("HEAD"), "g.txt\nn/fixed.txt");
    // a path left out that HEAD holds stays HEAD's, the rest of the fix-up rides in one commit
    reset(&w, &w.y);
    put(&w.root, "f.txt", "left\n");
    let fix = at(&w.root, "kept.txt", "kept\n");
    reset(&w, &w.y);
    assert!(hunks::carry_leaving(&w.root, &fix, &["f.txt".to_owned()]));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD^"]), w.y);
    assert_eq!(git(&w.root, &["show", "HEAD:f.txt"]), "y");
    assert_eq!(git(&w.root, &["show", "HEAD:kept.txt"]), "kept");
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
}

// A hold-out made whole. Where the chain before the held change does not merge clean with `origin/main`, every commit past main is
// picked onto main; a merge whose second parent holds the held change leaves with it, and the filing after it stays. End to end
// because the reader's chain is git's `rev-list` over real merges, its start a bringing onto main and its picks `pick_copy`'s
// (`out::step`'s decider orders them, `out`'s readings are tested on git's answers).
#[test]
fn a_hold_out_whose_chain_stops_on_main_is_picked_onto_main_and_a_merge_bringing_the_held_change_leaves(
) {
    let w = world("lane-red-hold-out-chain");
    let l = lane(&w);
    let on = |from: &str, rel: &str, text: &str| {
        git(&w.root, &["checkout", "-q", "--detach", from]);
        at(&w.root, rel, text)
    };
    let merged = |from: &str, with: &str, text: &str| {
        git(&w.root, &["checkout", "-q", "--detach", from]);
        let args = ["merge", "-q", "-s", "ours", "--no-ff", "--no-commit", with];
        git(&w.root, &args);
        at(&w.root, "p.txt", text)
    };
    on(&w.base, "p.txt", "main\n");
    // a subject of its own, so it is read as no copy of the chain's
    git(&w.root, &["commit", "-q", "--amend", "-m", "main's"]);
    let main = git(&w.root, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", "refs/remotes/origin/main", &main]);
    let out = |id: &str, tip: &str, held: &str| {
        git(&w.common, &["update-ref", &ref_of(id), tip]);
        let held = [held.to_owned()];
        let made = super::super::super::out::hold_out(&l, id, &w.root, &held, None).unwrap();
        let files = git(&w.root, &["ls-tree", "--name-only", &ref_of(id)]);
        (made.built_on, files)
    };
    let chain = on(&w.base, "p.txt", "chain\n");
    let held = on(&chain, "h.txt", "held\n");
    let taken = merged(&held, &main, "both\n");
    let last = on(&taken, "z.txt", "z\n");
    let (built_on, files) = out("lane-1", &last, &held);
    assert_eq!(built_on, [chain, taken]);
    assert!(files.contains("z.txt") && !files.contains("h.txt"));
    // `held` reached through a merge's second parent alone
    let first = on(&main, "a.txt", "a\n");
    let brought = merged(&first, &held, "brought\n");
    let last = on(&brought, "z.txt", "z\n");
    let (built_on, files) = out("lane-2", &last, &held);
    assert_eq!(built_on, [brought]);
    assert!(files.contains("a.txt") && files.contains("z.txt") && !files.contains("h.txt"));
    let said = git(&w.root, &["show", &format!("{}:p.txt", ref_of("lane-2"))]);
    assert_eq!(said, "main");
    // the batch's fix-up whose pick goes through leaves out the file it adds into the directory the held change made, and keeps the
    // rest of its change
    let made = on(&main, "n/T02.txt", "held\n");
    put(&w.root, "n/fixed.txt", "fixed\n");
    put(&w.root, "g.txt", "g\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the fix-up"]);
    let fix_tip = git(&w.root, &["rev-parse", "HEAD"]);
    git(&w.common, &["update-ref", &ref_of("lane-3"), &fix_tip]);
    let held = [made];
    let out = super::super::super::out::hold_out(&l, "lane-3", &w.root, &held, Some(&fix_tip));
    assert_eq!(out.map(|m| m.dropped), Ok(false));
    let files = git(
        &w.root,
        &["ls-tree", "-r", "--name-only", &ref_of("lane-3")],
    );
    assert!(
        files.contains("g.txt") && !files.lines().any(|f| f.starts_with("n/")),
        "{files}"
    );
}

// The base alone asked for a red of a feature whose first work is in the batch, so that main holds no spec directory of it: its run
// is made and filed under the name the candidate's ref holds. End to end because that name is read from git's own listing.
#[test]
fn a_base_with_no_directory_of_the_feature_is_asked_under_the_candidate_s_name() {
    let w = world("lane-red-new-feature");
    let l = lane(&w);
    let made = at(
        &w.root,
        "specs/open/features/470-n/tasks.md",
        "- [ ] T01 one\n",
    );
    git(&w.root, &["update-ref", &ref_of("lane-9"), &made]);
    reset(&w, &w.base);
    assert!(!w.root.join("specs/open/features/470-n").exists());
    assert!(spec_named(&w.root, "lane-9", "471").is_err());
    let h = HandIn {
        feature: "470".to_owned(),
        ..hand_in(&made)
    };
    let red = super::red_of(&[]);
    let (at, none) = ((0, 1), (&[][..], &red));
    let green = gate(&l, "lane-9", &w.root, &[&h], &[], &w.base, at, none);
    assert_eq!(green, Ok(true));
}
