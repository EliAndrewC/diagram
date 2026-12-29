// Repairs with no task, or no feature, of their own are briefed all the same. A taskless entry is held as one whose `why` is `main` is,
// `T=r<n> F=main`, since a command with an empty `T=` and `F=` cannot run; and `KIND=integrate`, the entry's kind and none of the
// brief's own, names an integrate entry's brief, which is a fix.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::write_executable;

use crate::builder_tree::Env;

use super::{common_of, env, pool_of, run, words, world};

#[test]
fn a_taskless_repair_is_briefed_under_main_with_its_id_its_task() {
    let (dir, root) = world("brief-taskless");
    let change = "8".repeat(40);
    put(
        &common_of(&root),
        "karo-lane/repairs.jsonl",
        &format!("{{\"utc\": \"2026-12-02T03:20:36Z\", \"repair\": \"r1\", \"feature\": \"\", \"tasks\": [], \"kind\": \"fix\", \"ejected\": [\"{change}\"], \"batch\": \"check-589\", \"why\": \"red\", \"units\": [\"hooks-changed\"], \"attempt\": \"/l/a.log\"}}\n"),
    );
    put(
        &common_of(&root),
        "karo-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-12-02T03:20:36Z\", \"event\": \"eject\", \"batch\": \"check-589\", \"change\": \"{change}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"),
    );
    let e = env(&dir);
    let r = run(
        &words(&["r1", "main", "fix", "", "", "", "", "", "r1"]),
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
        "karo-lane/repairs.jsonl",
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
        .all(karo_text::builder_pool::Tree::free));
    let r = run(
        &words(&["r2", "main", "integrate", "", "", "", "", "", "r2"]),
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

// A brief's `CRATE=` is kept on its tree's registry entry, so that the overlap rule reads a held tree whose task lines name no path, as
// T01's here, by the crates its brief named.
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
        karo_text::builder_pool::crates_of(&common, &tree),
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

// Under `F=main` the task is the repair's entry, so a brief that names no `REPAIR=` is briefed for the entry its task names; one whose
// task is no entry's id is told the command to run. Read as a feature, `main` would be refused for a missing directory, naming no
// command that runs.
#[test]
fn f_main_without_repair_is_briefed_for_the_entry_its_task_names() {
    let (dir, root) = world("brief-main-bare");
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let merge = git(
        &root,
        &["commit-tree", &tree_of, "-p", "HEAD", "-m", "took main"],
    );
    git(&root, &["update-ref", "refs/heads/staging", &merge]);
    // the repair's line in the lane's repairs, its merge the fixture's
    put(
        &common_of(&root),
        "karo-lane/repairs.jsonl",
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
    // designated work stands: the line says why the brief is in it
    use karo_lane::pool_hold::designated;
    let d = designated::Designated::default();
    designated::change(&common_of(&root), |was| *was = Some(d)).unwrap();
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
    assert!(log.contains("\"designated\":\"an owed repair\""), "{log}");
    drop(dir);
}

// A repair of develop's own red, or of a spent fix-up's findings (`why` `spent`), stands at `staging`'s tip, as a red merge's does, the
// line saying where it stands. No merge of main onto develop is asked: where main does not merge onto develop's tip, and develop cannot
// move until the repair lands, asking one would refuse every handout, the repair's own among them.
#[test]
fn a_develop_red_s_repair_stands_at_staging_with_no_merge_of_main_onto_develop() {
    for (why, line) in [
        ("develop", "REPAIR r1 (batch check-1313, integrate: develop's own red): your tree stands at staging's tip, which holds develop - fix it on top, green; your hand-in is ONE commit there. Mend small things its output names in these files too, with tests; file only what one pass cannot. Read first: the gate's output /l/check-1313.log\n"),
        ("spent", "REPAIR r1 (batch check-1313, integrate: a spent fix-up's findings): your tree stands at staging's tip, which holds develop - fix it on top, green; your hand-in is ONE commit there. Mend small things its output names in these files too, with tests; file only what one pass cannot. Read first: the tier review's findings in /l/check-1313.log: rust/gate/crates/task test\n"),
        // the hand-ins' red a red merge of main left behind, its code on staging alone
        ("hand-ins", "REPAIR r1 (batch check-1313, integrate: the hand-ins' red behind a red merge of main): your tree stands at staging's tip, which holds the hand-ins - fix it on top, green; your hand-in is ONE commit there. Mend small things its output names in these files too, with tests; file only what one pass cannot. Read first: the gate's output /l/check-1313.log\n"),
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
            "karo-lane/repairs.jsonl",
            &format!("{{\"utc\":\"2026-12-06T01:30:13Z\",\"repair\":\"r1\",\"feature\":\"\",\"tasks\":[],\"kind\":\"integrate\",\"ejected\":[],\"batch\":\"check-1313\",\"why\":\"{why}\",\"units\":[\"rust/gate/crates/task test\"],\"attempt\":\"/l/check-1313.log\"}}\n"),
        );
        // a door that refuses: no handout asks one
        let door = dir.join("doors");
        write_executable(&door, "#!/bin/sh\ncase \"$2\" in\nesac\nexit 2\n");
        let e = Env {
            staged: true,
            land: vec![door.to_string_lossy().into_owned(), "land".to_owned()],
            ..env(&dir)
        };
        let r = run(
            &words(&["r1", "main", "fix", "", "", "", "", "", "r1"]),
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
