// The handouts kept on real `git`: the clone's HEAD is a merge, or what `staging` lacks is counted by content off a `develop` start.
// The repository that the other handouts stand on is described in memory (`told`) and starts no `git`; it holds no such count.

use l7r_gate_core::ci::fixtures::{commit, git};

use super::{handed_filed, handed_unfiled, STAGING};
use crate::builder_tree::run;
use crate::builder_tree::tests::develop::at_develop;
use crate::world::{common_of, env, layout_world, pool_of, words};

// The stand-in for the gate binary's `land` doors on a real clone: `--file-beside <sha>` moves `staging` to that sha.
fn filing_door(dir: &std::path::Path) -> Vec<String> {
    let script = dir.join("land-doors");
    l7r_gate_core::write_executable(
        &script,
        &format!("#!/bin/sh\ngit update-ref {STAGING} \"$3\"; echo \"file-staged: filed $3\"\n"),
    );
    vec![script.to_string_lossy().into_owned(), "land".to_owned()]
}

// Stands on real `git`: `rev-list --parents` and `diff-tree --stdin` count what `staging` lacks (`task_base`'s `lacked.rs`).
#[test]
fn at_staged_a_handout_waits_on_staging_not_on_origin_main() {
    let (dir, root) = layout_world("pool-filed");
    let mut e = env(&dir);
    e.origin = true;
    e.staged = true;
    // the world's guard-wrapper commit is the clone's own, origin/main lacks it - and so does staging, made at origin/main
    git(&root, &["update-ref", STAGING, "refs/remotes/origin/main"]);
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("the clone's HEAD holds 1 commit(s) refs/heads/staging lacks")
            && said
                .stderr
                .contains("file them: make file-staged MSG=\"<subject>\" in "),
        "{}",
        said.stderr
    );
    assert!(pool_of(&root).is_empty());
    // the refusal is every take's, so it is recorded against staging's and origin/main's tips for the pool-idle Stop
    let common = common_of(&root);
    let kept = l7r_lane::clone_refused::standing(&common).unwrap();
    assert!(kept.said.contains("make file-staged"), "{kept:?}");
    // filed onto staging (as make file-staged leaves it): ahead of origin/main, and handed out all the same
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
    // the tree made cold ran no guard wrapper of the clone's (`world`): none is built in it
    assert!(!dir.join("repo/.worktrees/b1.guard-built").exists());
    // the take that passed the check cleared the record
    assert!(!l7r_lane::clone_refused::path(&common).exists());
    // no staging to read
    git(&root, &["update-ref", "-d", STAGING]);
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr.contains("refs/heads/staging cannot be read in")
            && said.stderr.contains("make tiers-init in the clone"),
        "{}",
        said.stderr
    );
}

// A `sync-in` merges `origin/main` into the clone as a commit `staging` lacks. At a `develop` start such a merge is no refusal, or
// every brief would wait on a `make file-staged` run by hand: the tree is handed out and the clone's HEAD filed onto `staging` from
// it (`land --file-beside`, the stand-in here). A commit of the clone's own leaves the HEAD unfiled, named with `make
// file-staged`, and the tree is handed out all the same.
// Stands on real `git`: the clone's HEAD is a merge.
#[test]
fn at_staged_the_sync_s_merge_of_main_is_filed_by_the_handout_not_refused() {
    let (dir, root) = layout_world("pool-sync-merge");
    let e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        land: filing_door(&dir),
        ..at_develop(&dir)
    };
    // staging at the clone's HEAD, develop with it; main gains a tick and staging a hand-in; the sync merges main into the clone
    let filed = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/develop", &filed]);
    commit(&root, "scripts/ticked.py", "ticked = 1\n");
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", &filed]);
    commit(&root, "scripts/handed.py", "handed = 1\n");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(
        &root,
        &["merge", "-q", "--no-edit", "refs/remotes/origin/main"],
    );
    let synced = git(&root, &["rev-parse", "HEAD"]);
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
    assert!(
        said.stderr
            .contains(&format!("file-staged: filed {synced}")),
        "{}",
        said.stderr
    );
    assert_eq!(git(&root, &["rev-parse", STAGING]), synced);
    // a commit of the clone's own under the sync's merge: handed out at the tip, one commit named, nothing filed
    commit(&root, "scripts/own.py", "own = 1\n");
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    handed_unfiled(&said);
    assert!(said.stderr.contains("scripts/own.py"), "{}", said.stderr);
    assert!(!l7r_lane::clone_refused::path(&common_of(&root)).exists());
    assert_eq!(git(&root, &["rev-parse", STAGING]), synced);
}

// At `hand-in-base` `staged` with `start-base` `origin`, a setting that `make tiers` allows, a held spec draft, which `make
// file-staged` cannot file, would refuse every handout until its review ends. So a commit wholly inside spec directories is left
// out of the count, while a merge and any other commit still count.
// Stands on real `git`: it merges two drafts, and counts by content.
#[test]
fn at_staged_from_origin_a_held_spec_draft_refuses_no_handout() {
    let (dir, root) = layout_world("pool-held-origin");
    let mut e = env(&dir);
    e.origin = true;
    e.staged = true;
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let filed = git(&root, &["rev-parse", "HEAD"]);
    // the held draft alone: handed out
    commit(
        &root,
        "specs/open/features/467-held/spec.md",
        "# 467 draft\n",
    );
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
    // a second draft on a side line merged in: the merge counts, both drafts do not
    let draft = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", &filed]);
    commit(
        &root,
        "specs/open/features/468-held/spec.md",
        "# 468 draft\n",
    );
    let side = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", &draft]);
    git(&root, &["merge", "-q", "--no-edit", &side]);
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("the clone's HEAD holds 1 commit(s) refs/heads/staging lacks"),
        "{}",
        said.stderr
    );
    // a tooling commit beside the draft counts, the draft still left out
    git(&root, &["reset", "-q", "--hard", &draft]);
    commit(&root, "scripts/tool.py", "tool = 1\n");
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("the clone's HEAD holds 1 commit(s) refs/heads/staging lacks"),
        "{}",
        said.stderr
    );
}

// `builder-tree file-head`: files the HEAD once, then has nothing to file; a second one beside a first at work does nothing; a lock that
// cannot be opened is said. Catches two filings of one HEAD racing for `staging`.
// Stands on real `git`: its lock is the kernel's.
#[test]
fn the_filing_s_command_files_once_and_one_at_a_time() {
    let (dir, root) = layout_world("pool-file-head");
    let e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        land: filing_door(&dir),
        ..at_develop(&dir)
    };
    for r in ["refs/heads/develop", STAGING, "refs/remotes/origin/main"] {
        git(&root, &["update-ref", r, "HEAD"]);
    }
    commit(&root, "specs/open/features/463-y/plan.md", "# 463\n");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let before = git(&root, &["rev-parse", STAGING]);
    let ask = || run(&words(&["file-head"]), &root, &e);
    let lock = common_of(&root).join(crate::builder_tree::filing::LOCK);
    let held = l7r_os::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    let said = ask();
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert!(said
        .stdout
        .contains("another filing of the clone's HEAD is under way"));
    assert_eq!(git(&root, &["rev-parse", STAGING]), before);
    l7r_os::tool::flock_released(&held);
    let said = ask();
    assert!(
        said.stdout.contains(&format!("file-staged: filed {head}")),
        "{}",
        said.stdout
    );
    assert_eq!(git(&root, &["rev-parse", STAGING]), head);
    assert!(ask()
        .stdout
        .contains("staging holds the clone's HEAD already"));
    std::fs::remove_file(&lock).unwrap();
    std::fs::create_dir(&lock).unwrap();
    let said = ask();
    assert_eq!(said.code, 1);
    assert!(
        said.stderr.contains("l7r-file-head.lock: "),
        "{}",
        said.stderr
    );
}
