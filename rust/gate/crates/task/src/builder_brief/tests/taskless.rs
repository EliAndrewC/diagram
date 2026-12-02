//! 468 T54 (2026-12-02): THE TWO REPAIRS NO BRIEF COULD HAND OUT. r121, a lane repair of a session's hand carry, named no task, and
//! `make builder-next` printed `make builder-brief T= F= KIND=fix REPAIR=r121`, which cannot run; r122, an integrate repair of the
//! red merge that took main into staging, was asked as `KIND=integrate` - the entry's kind - and refused as no kind of the brief's.
//! A taskless entry is held as a `why` `main` entry is, `T=r<n> F=main`; `KIND=integrate` names an integrate entry's brief, a fix.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{env, pool_of, run, words, world};

#[test]
fn a_taskless_repair_is_briefed_under_main_with_its_id_its_task() {
    let (dir, root) = world("brief-taskless");
    let change = "8".repeat(40);
    put(
        &root,
        ".git/l7r-lane/repairs.jsonl",
        &format!("{{\"utc\": \"2026-12-02T03:20:36Z\", \"repair\": \"r1\", \"feature\": \"\", \"tasks\": [], \"kind\": \"fix\", \"ejected\": [\"{change}\"], \"batch\": \"check-589\", \"why\": \"red\", \"units\": [\"hooks-changed\"], \"attempt\": \"/l/a.log\"}}\n"),
    );
    put(
        &root,
        ".git/l7r-lane/lane.jsonl",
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
        &root,
        ".git/l7r-lane/repairs.jsonl",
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
    assert_eq!(git(&dir.join("repo-b1"), &["rev-parse", "HEAD"]), merge);
    assert_eq!(pool_of(&root)[0].holder(), "main r2");
    drop(dir);
}

/// 470 T35 (the tier review's f137 on 470 T27): a brief's `CRATE=` kept on its tree's registry entry, so the overlap rule reads a
/// held tree whose task lines name no path by the crates its brief named - T01's line here names none.
#[test]
fn a_brief_s_crates_are_kept_on_its_tree_s_entry() {
    let (dir, root) = world("brief-crates");
    let e = env(&dir);
    let common = root.join(".git");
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
