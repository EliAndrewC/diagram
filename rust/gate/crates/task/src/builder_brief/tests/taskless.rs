//! 468 T54 (2026-12-02): THE TWO REPAIRS NO BRIEF COULD HAND OUT. r121, a lane repair of a session's hand carry, named no task, and
//! `make builder-next` printed `make builder-brief T= F= KIND=fix REPAIR=r121`, which cannot run; r122, an integrate repair of the
//! red merge that took main into staging, was asked as `KIND=integrate` - the entry's kind - and refused as no kind of the brief's.
//! A taskless entry is held as a `why` `main` entry is, `T=r<n> F=main`; `KIND=integrate` names an integrate entry's brief, a fix.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::write_executable;

use crate::builder_tree::Env;

use super::{common_of, env, pool_of, run, words, world};

#[test]
fn a_taskless_repair_is_briefed_under_main_with_its_id_its_task() {
    let (dir, root) = world("brief-taskless");
    let change = "8".repeat(40);
    put(
        &common_of(&root),
        "l7r-lane/repairs.jsonl",
        &format!("{{\"utc\": \"2026-12-02T03:20:36Z\", \"repair\": \"r1\", \"feature\": \"\", \"tasks\": [], \"kind\": \"fix\", \"ejected\": [\"{change}\"], \"batch\": \"check-589\", \"why\": \"red\", \"units\": [\"hooks-changed\"], \"attempt\": \"/l/a.log\"}}\n"),
    );
    put(
        &common_of(&root),
        "l7r-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-12-02T03:20:36Z\", \"event\": \"eject\", \"batch\": \"check-589\", \"change\": \"{change}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"),
    );
    let e = env(&dir);
    let r = run(
        &words(&["r1", "main", "fix", "", "", "", "", "", "", "r1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("REPAIR r1 (batch check-589"),
        "{}",
        r.stdout
    );
    assert!(!r.stdout.contains("SPECIFY_FEATURE"), "{}", r.stdout);
    assert!(
        r.stdout.contains("`make builder-done T=r1 F=main MSG="),
        "{}",
        r.stdout
    );
    assert!(!r.stderr.contains("departs"), "{}", r.stderr);
    assert_eq!(pool_of(&root)[0].holder(), "main r1");
    drop(dir);
}

#[test]
fn kind_integrate_briefs_an_integrate_repair_as_its_fix() {
    let (dir, root) = world("brief-integrate");
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let merge = git(
        &root,
        &["commit-tree", &tree_of, "-p", "HEAD", "-m", "took main"],
    );
    git(&root, &["update-ref", "refs/heads/staging", &merge]);
    put(
        &common_of(&root),
        "l7r-lane/repairs.jsonl",
        &format!("{{\"utc\": \"2026-12-02T03:27:58Z\", \"repair\": \"r2\", \"feature\": \"\", \"tasks\": [], \"kind\": \"integrate\", \"ejected\": [], \"batch\": \"main-{merge}\", \"why\": \"main\", \"units\": [\"rust-changed\"], \"attempt\": \"/l/b.log\"}}\n"),
    );
    let e = env(&dir);
    // without the entry, KIND=integrate names what to give
    let bare = run(&words(&["r2", "main", "integrate"]), &root, &e, "");
    assert_eq!(bare.code, 2, "{}", bare.stdout);
    assert!(
        bare.stderr.contains("KIND=integrate is a lane repair's kind, briefed only for its entry: give REPAIR=<r<n>>"),
        "{}",
        bare.stderr
    );
    assert!(pool_of(&root)
        .iter()
        .all(l7r_shared::builder_pool::Tree::free));
    let r = run(
        &words(&["r2", "main", "integrate", "", "", "", "", "", "", "r2"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("KIND=fix"), "{}", r.stdout);
    assert_eq!(
        git(&root.with_file_name("b1"), &["rev-parse", "HEAD"]),
        merge
    );
    assert_eq!(pool_of(&root)[0].holder(), "main r2");
    drop(dir);
}

/// 470 T35 (the tier review's f137 on 470 T27): a brief's `CRATE=` kept on its tree's registry entry, so the overlap rule reads a
/// held tree whose task lines name no path by the crates its brief named - T01's line here names none.
#[test]
fn a_brief_s_crates_are_kept_on_its_tree_s_entry() {
    let (dir, root) = world("brief-crates");
    let e = env(&dir);
    let common = common_of(&root);
    let r = run(
        &words(&[
            "T01",
            "9001",
            "fix",
            "",
            "",
            "rust/guard/shared/, rust/gate/crates/task",
        ]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = pool_of(&root)[0].tree.clone();
    assert_eq!(
        l7r_shared::builder_pool::crates_of(&common, &tree),
        ["rust/guard/shared", "rust/gate/crates/task"]
    );
    // a tree no hold names is not recorded, and says so
    let said =
        crate::builder_tree::record_crates(&common, &e, std::path::Path::new("/nowhere"), "rust/x");
    assert!(
        said.contains("the brief's crates are not recorded"),
        "{said}"
    );
    drop(dir);
}

/// 470 T70 (2026-12-02): r152, the bisection's red merge that took main (`why` `main`, `batch` `main-<the merge>`, no feature, no
/// tasks), was asked as `make builder-brief T=r152 F=main KIND=fix` - `make builder-next`'s command with its `REPAIR=r152` cut off -
/// and refused `no specs/main-* in <clone>`, naming no command that runs. Under `F=main` the task IS the entry, so a brief that
/// names no `REPAIR=` is briefed for the entry its task names; one whose task is no entry's id is told the command to run.
#[test]
fn f_main_without_repair_is_briefed_for_the_entry_its_task_names() {
    let (dir, root) = world("brief-main-bare");
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let merge = git(
        &root,
        &["commit-tree", &tree_of, "-p", "HEAD", "-m", "took main"],
    );
    git(&root, &["update-ref", "refs/heads/staging", &merge]);
    // r152's line of the lane's repairs, 2026-12-02, its merge the fixture's
    put(
        &common_of(&root),
        "l7r-lane/repairs.jsonl",
        &format!("{{\"utc\":\"2026-12-02T16:54:46Z\",\"repair\":\"r152\",\"feature\":\"\",\"tasks\":[],\"kind\":\"integrate\",\"ejected\":[],\"batch\":\"main-{merge}\",\"why\":\"main\",\"units\":[\"rust-changed\"],\"attempt\":\"/l/check-718.log\"}}\n"),
    );
    let e = env(&dir);
    // a task under F=main that is no repair entry's id: the command to run, never a missing specs/main-* directory
    let stray = run(&words(&["T01", "main", "fix"]), &root, &e, "");
    assert_eq!(stray.code, 2, "{}", stray.stdout);
    assert!(
        !stray.stderr.contains("no specs/main-*"),
        "{}",
        stray.stderr
    );
    assert!(stray.stderr.contains("builder-brief: refused - F=main holds a lane repair with no feature of its own: T is its entry's id, REPAIR=r<n> alone as make builder-next prints it (or T=r<n> F=main KIND=fix REPAIR=r<n>)"), "{}", stray.stderr);
    assert!(pool_of(&root).is_empty());
    let r = run(&words(&["r152", "main", "fix"]), &root, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("REPAIR r152 (batch main-"),
        "{}",
        r.stdout
    );
    assert_eq!(pool_of(&root)[0].holder(), "main r152");
    // the brief's line of the pool's log names the entry, as REPAIR= would, for make builder-done's repair_of
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"repair\":\"r152\""), "{log}");
    drop(dir);
}

/// 468 T247, red first (2026-12-06 ~01:30Z): check-1313 found develop red alone and filed r266 (`why` `develop`, no task), but every
/// handout - r266's own - was refused, `origin/main` not merging onto develop's tip, while develop could not move until r266 was
/// fixed. A repair of develop's own red, or of a spent fix-up's findings (`why` `spent`), stands at `staging`'s tip, as a red merge's
/// does: no merge of main onto develop asked, the line saying where it stands.
#[test]
fn a_develop_red_s_repair_stands_at_staging_with_no_merge_of_main_onto_develop() {
    for (why, line) in [
        ("develop", "REPAIR r1 (batch check-1313, integrate: develop's own red): your tree stands at staging's tip, which holds develop - fix it on top, green; your hand-in is ONE commit there. Read first: the gate's output /l/check-1313.log\n"),
        ("spent", "REPAIR r1 (batch check-1313, integrate: a spent fix-up's findings): your tree stands at staging's tip, which holds develop - fix it on top, green; your hand-in is ONE commit there. Read first: the tier review's findings in /l/check-1313.log: rust/gate/crates/task test\n"),
        // 477 T79: the hand-ins' red a red merge of main left behind, its code on staging alone
        ("hand-ins", "REPAIR r1 (batch check-1313, integrate: the hand-ins' red behind a red merge of main): your tree stands at staging's tip, which holds the hand-ins - fix it on top, green; your hand-in is ONE commit there. Read first: the gate's output /l/check-1313.log\n"),
    ] {
        let (dir, root) = world("brief-develop-red");
        git(&root, &["update-ref", "refs/heads/develop", "HEAD"]);
        let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
        let staging = git(
            &root,
            &["commit-tree", &tree_of, "-p", "HEAD", "-m", "took main"],
        );
        git(&root, &["update-ref", "refs/heads/staging", &staging]);
        put(
            &common_of(&root),
            "l7r-lane/repairs.jsonl",
            &format!("{{\"utc\":\"2026-12-06T01:30:13Z\",\"repair\":\"r1\",\"feature\":\"\",\"tasks\":[],\"kind\":\"integrate\",\"ejected\":[],\"batch\":\"check-1313\",\"why\":\"{why}\",\"units\":[\"rust/gate/crates/task test\"],\"attempt\":\"/l/check-1313.log\"}}\n"),
        );
        // the land doors as 2026-12-06 met them: main taken, its merge onto develop's tip refused
        let door = dir.join("doors");
        write_executable(&door, "#!/bin/sh\ncase \"$2\" in\n--take-main) echo \"take-main: nothing to take\"; exit 0;;\n--merge-main) echo \"merge-main: stops in rust/gate/crates/rustc/src/rustc/prewarm.rs - aborted\" >&2; exit 3;;\nesac\nexit 2\n");
        let e = Env {
            staged: true,
            develop: true,
            land: vec![door.to_string_lossy().into_owned(), "land".to_owned()],
            ..env(&dir)
        };
        let r = run(
            &words(&["r1", "main", "fix", "", "", "", "", "", "", "r1"]),
            &root,
            &e,
            "",
        );
        assert_eq!(r.code, 0, "{why}: {}", r.stderr);
        assert_eq!(git(&root.with_file_name("b1"), &["rev-parse", "HEAD"]), staging);
        assert!(r.stdout.contains(line), "{}", r.stdout);
        drop(dir);
    }
}
