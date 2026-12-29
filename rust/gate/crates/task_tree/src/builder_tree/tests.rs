// The builder pool on a repository described in memory (`told`) and its worktrees: a tree handed out warm, a landed tree's edits no hold, a cold tree made
// only when none is free, the cap, the release that never fails a landing, the drop and the adoption.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_gate_core::write_executable;
use karo_text::builder_pool;

use super::{run, Env};

mod light;
pub(crate) use crate::told::layout_world;
pub(crate) use crate::world::{common_of, coordinator_entry, env, pool_of, words};

// Asserts BUILDER_TREES_FROM_POOL.made_by_pool.
// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
#[test]
fn a_tree_is_made_cold_handed_out_again_warm_and_survives_its_landing() {
    let (dir, root) = layout_world("pool-take");
    let e = env(&dir);
    // none in the pool: one made, held, said to be cold
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    let b1 = dir.join("repo/.worktrees/b1");
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(first.stdout, format!("{}\n", b1.display()));
    assert!(
        first.stderr.contains("is NEW and held by 9001 T01: COLD"),
        "{}",
        first.stderr
    );
    assert_eq!(pool_of(&root)[0].holder(), "9001 T01");
    assert!(!common_of(&root).join("builder-pool.lock").exists());
    // asked again by its task, from the tree itself: the same tree
    let again = run(&words(&["take", "T01", "9001"]), &b1, &e);
    assert_eq!(
        (again.code, again.stdout.as_str()),
        (0, first.stdout.as_str())
    );
    assert!(again.stderr.contains("9001 T01 already holds it"));
    // the builder's work, carried to the clone and landed there: the tree still holds the same edits, uncommitted
    put(&b1, "scripts/a.py", "x = 2\n");
    put(&b1, "scripts/new.py", "y = 1\n");
    put(&root, "scripts/a.py", "x = 2\n");
    put(&root, "scripts/new.py", "y = 1\n");
    commit(&root, "scripts/landed.py", "z = 1\n");
    std::fs::create_dir_all(e.cache.join("b1/tool")).unwrap();
    let landed = run(&words(&["landed", "9001", "T01", "T02"]), &root, &e);
    assert_eq!(landed.code, 0);
    assert!(landed.stdout.contains("is free (9001 T01 released), the tree and its build cache left in place, at the clone's HEAD"), "{}", landed.stdout);
    assert!(b1.join("scripts/landed.py").exists() && e.cache.join("b1/tool").is_dir());
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    // a task that holds none: quiet
    let none = run(&words(&["release", "T07"]), &root, &e);
    assert_eq!(
        (none.code, none.stdout.as_str()),
        (0, "builder-tree: T07 holds no pool tree\n")
    );
    // the next task gets the same tree, warm, at develop's new tip
    commit(&root, "scripts/later.py", "w = 1\n");
    crate::world::develops(&root);
    let next = run(
        &words(&["take", "T02,T03", "specs/open/features/9001-x/"]),
        &root,
        &e,
    );
    assert_eq!(next.stdout, first.stdout);
    assert!(
        next.stderr
            .contains("held by 9001 T02,T03, at develop's tip")
            && next.stderr.contains("warm"),
        "{}",
        next.stderr
    );
    assert!(b1.join("scripts/later.py").exists());
    assert_eq!(pool_of(&root).len(), 1);
    let listed = run(&words(&["list"]), &root, &e);
    assert!(
        listed.stdout.starts_with("builder-trees: 1 of 2 (the cap)"),
        "{}",
        listed.stdout
    );
    assert!(
        listed
            .stdout
            .contains(".worktrees/b1  9001 T02,T03  since 2026-11-26T12:00:00Z  cache ")
            && !listed
                .stdout
                .contains("T02,T03  since 2026-11-26T12:00:00Z  cache none"),
        "{}",
        listed.stdout
    );
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert_eq!(log.lines().count(), 3, "{log}");
    // each line names the builder count the pool ran at, so that a later report reads that and not what the knob says by then
    assert!(log.lines().all(|l| l.contains("\"builders\":3")), "{log}");
}

// Asserts BUILDER_TREES_FROM_POOL.made_by_pool.
#[test]
fn a_discard_takes_a_free_tree_over_its_work_and_no_cold_one_is_made_past_it() {
    let (dir, root) = layout_world("pool-held");
    let mut e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    run(&words(&["take", "T01", "9001"]), &root, &e);
    for n in 0..7 {
        put(&b1, &format!("scripts/w{n}.py"), "unlanded\n");
    }
    put(&b1, "scripts/a.py", "x = 3\n");
    let freed = run(&words(&["release", "T01", "9001"]), &root, &e);
    assert!(freed.stdout.contains("left as it is, holding uncommitted work that is not in the clone's HEAD (scripts/a.py, ") && freed.stdout.contains(" and 3 more)"), "{}", freed.stdout);
    // the discard needs its reason, then takes the tree over the work, pinning none of it (without a discard it is pinned:
    // `tests/pin.rs`)
    e.discard = "no".to_owned();
    assert!(run(&words(&["take", "T02", "9001"]), &root, &e)
        .stderr
        .contains("DISCARD needs a reason"));
    e.discard = "the probe is done".to_owned();
    let taken = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    assert!(
        std::fs::read_to_string(common_of(&root).join("builder-pool.log"))
            .unwrap()
            .contains("\"event\":\"discard\"")
    );
    assert_eq!(git(&root, &["for-each-ref", "refs/karo/keep"]), "");
    assert!(!dir.join("repo/.worktrees/b2").exists());
    // a lock file left under another name than the pool's own holds no turn
    put(&common_of(&root), "builder-pool.lock", "");
    e.discard.clear();
    // a second tree while the first is held, then the cap, naming who holds each
    let second = run(&words(&["take", "T03", "9001"]), &root, &e);
    assert_eq!(
        second.stdout,
        format!("{}\n", dir.join("repo/.worktrees/b2").display())
    );
    let full = run(&words(&["take", "T04", "9001"]), &root, &e);
    assert_eq!(full.code, 2);
    assert!(
        full.stderr.contains("at its cap of 2")
            && full
                .stderr
                .contains(".worktrees/b1  held by 9001 T02 since")
            && full.stderr.contains(".worktrees/b2  held by 9001 T03"),
        "{}",
        full.stderr
    );
    // a feature that is not the holder's releases nothing; a tree gone from disk is named, never handed out
    assert!(run(&words(&["release", "T03", "77"]), &root, &e)
        .stdout
        .contains("holds no pool tree"));
    run(&words(&["release", "T02 T03"]), &root, &e);
    std::fs::rename(dir.join("repo/.worktrees/b1"), dir.join("moved")).unwrap();
    let gone = run(&words(&["take", "T05", "9001"]), &root, &e);
    assert_eq!(
        gone.stdout,
        format!("{}\n", dir.join("repo/.worktrees/b2").display())
    );
    assert!(
        gone.stderr
            .contains(".worktrees/b1 is in the pool and gone from disk - make builder-tree-drop"),
        "{}",
        gone.stderr
    );
    assert!(run(&words(&["list"]), &root, &e)
        .stdout
        .contains("cache none  GONE from disk"));
    run(&words(&["release", "T05"]), &root, &e);
    assert_eq!(pool_of(&root).iter().filter(|t| t.free()).count(), 2);
}

// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
#[test]
fn a_tree_goes_only_by_the_drop_with_its_cache_and_its_reason() {
    let (dir, root) = layout_world("pool-drop");
    let mut e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    let b1_text = b1.to_string_lossy().into_owned();
    run(&words(&["take", "T01", "9001"]), &root, &e);
    std::fs::create_dir_all(e.cache.join("b1/debug")).unwrap();
    assert!(run(&words(&["drop", &b1_text]), &root, &e)
        .stderr
        .contains("REASON needs two words"));
    e.reason = "the pool shrinks".to_owned();
    assert!(run(&words(&["drop", "/nowhere"]), &root, &e)
        .stderr
        .contains("is not a pool tree"));
    let held = run(&words(&["drop", &b1_text]), &root, &e);
    assert!(
        held.stderr
            .contains("is held by 9001 T01 - make builder-tree-release T=T01 first"),
        "{}",
        held.stderr
    );
    run(&words(&["release", "T01"]), &root, &e);
    put(&b1, "scripts/probe.py", "p\n");
    let done = run(&words(&["drop", &b1_text]), &root, &e);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(
        done.stdout.contains("are removed (the pool shrinks)")
            && done
                .stdout
                .contains("uncommitted work went with it: scripts/probe.py"),
        "{}",
        done.stdout
    );
    assert!(!b1.exists() && !e.cache.join("b1").exists() && pool_of(&root).is_empty());
    // one already gone from disk drops too
    run(&words(&["take", "T02", "9001"]), &root, &e);
    run(&words(&["release", "T02"]), &root, &e);
    std::fs::remove_dir_all(&b1).unwrap();
    let late = run(&words(&["drop", &b1_text]), &root, &e);
    assert!(
        late.code == 0 && !late.stdout.contains("uncommitted work") && pool_of(&root).is_empty()
    );
}

// Asserts BUILDER_TREES_FROM_POOL.made_by_pool.
#[test]
fn a_tree_made_before_the_pool_is_adopted_under_its_own_name() {
    let (dir, root) = layout_world("pool-adopt");
    let e = env(&dir);
    let old = dir.join("repo/.worktrees/t269");
    let old_text = old.to_string_lossy().into_owned();
    for name in [
        "repo/.worktrees/t269",
        "repo/.worktrees/review",
        "repo/.worktrees/t270",
        "repo/.worktrees/t271",
    ] {
        git(
            &root,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &dir.join(name).to_string_lossy(),
                "HEAD",
            ],
        );
    }
    for not in [
        root.to_string_lossy().into_owned(),
        dir.join("repo/.worktrees/review")
            .to_string_lossy()
            .into_owned(),
        "/nowhere".to_owned(),
    ] {
        let said = run(&words(&["adopt", &not]), &root, &e);
        assert!(
            said.code == 2 && said.stderr.contains("is not a builder's worktree"),
            "{}",
            said.stderr
        );
    }
    let held = run(&words(&["adopt", &old_text, "T285", "451"]), &root, &e);
    assert_eq!(held.stdout, format!("builder-tree-adopt: {old_text} joins the pool under its own name (451 T285), its build cache as it is\n"));
    assert!(run(&words(&["adopt", &old_text]), &root, &e)
        .stderr
        .contains("already in the pool"));
    let free = run(
        &words(&["adopt", &dir.join("repo/.worktrees/t270").to_string_lossy()]),
        &root,
        &e,
    );
    assert!(free.stdout.contains("(free)"), "{}", free.stdout);
    assert!(run(
        &words(&["adopt", &dir.join("repo/.worktrees/t271").to_string_lossy()]),
        &root,
        &e
    )
    .stderr
    .contains("at its cap of 2"));
    // the adopted free tree is the one handed out
    assert_eq!(
        run(&words(&["take", "T09", "9001"]), &root, &e).stdout,
        format!("{}\n", dir.join("repo/.worktrees/t270").display())
    );
}

#[test]
fn what_cannot_be_done_says_so_and_a_landing_s_release_never_fails() {
    let (dir, root) = layout_world("pool-fail");
    let e = env(&dir);
    let outside = dir.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    // `GIT_CEILING_DIRECTORIES` is not needed: the fixture's scratch is under no repository
    let lost = run(&words(&["take", "T01", "9001"]), &outside, &e);
    assert_eq!(
        (lost.code, lost.stderr.as_str()),
        (2, "builder-tree: not in a git repository\n")
    );
    let landing = run(&words(&["landed", "9001", "T01"]), &outside, &e);
    assert_eq!(landing.code, 0);
    assert!(landing
        .stderr
        .starts_with("builder-tree: the release failed - the landing stands:"));
    for bad in [
        &["take"][..],
        &["release"],
        &["landed", "9001"],
        &["drop"],
        &["adopt"],
        &["nonsense"],
        &[],
    ] {
        let said = run(&words(bad), &root, &e).stderr;
        assert!(said.starts_with("usage: karo-gate builder-tree"), "{bad:?}");
    }
    assert!(super::cli(&[], &root).stderr.starts_with("usage:"));
    // a hold names its feature, so every hold is one the handout's freeing step reads
    let old = dir
        .join("repo/.worktrees/old")
        .to_string_lossy()
        .into_owned();
    for unnamed in [&["take", "T01"][..], &["adopt", &old, "T01"]] {
        let no = run(&words(unnamed), &root, &e);
        assert_eq!((no.code, no.stderr.as_str()), (2, super::NO_FEATURE));
    }
    assert!(pool_of(&root).is_empty());
    assert_eq!(super::size_word(""), "?");
    assert_eq!(super::size_word("8.1G\t/x\n"), "8.1G");
    let made = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(made.code, 0, "{}", made.stderr);
    // the registry unwritable: a release says so and fails, a landing's says so and does not
    let registry = common_of(&root).join("builder-pool.json");
    let kept = std::fs::read_to_string(&registry).unwrap();
    let block = |on: bool| {
        let tmp = common_of(&root).join("builder-pool.json.tmp");
        if on {
            std::fs::create_dir_all(tmp.join("x")).unwrap();
        } else {
            std::fs::remove_dir_all(tmp).unwrap();
        }
    };
    block(true);
    let failed = run(&words(&["release", "T01"]), &root, &e);
    assert!(
        failed.code == 1 && failed.stderr.contains("builder-pool.json"),
        "{}",
        failed.stderr
    );
    let stands = run(&words(&["landed", "9001", "T01"]), &root, &e);
    assert_eq!(stands.code, 0);
    assert!(
        stands
            .stderr
            .starts_with("builder-tree: the release failed - the landing stands: builder-tree: "),
        "{}",
        stands.stderr
    );
    block(false);
    std::fs::write(&registry, kept).unwrap();
    // git cannot make the next tree where its place is taken by a registered path's twin: the trees' directory read-only
    let lock_dir = |mode: u32| {
        std::fs::set_permissions(
            dir.join("repo/.worktrees"),
            std::fs::Permissions::from_mode(mode),
        )
        .unwrap();
    };
    lock_dir(0o555);
    let refused = run(&words(&["take", "T02", "9001"]), &root, &e);
    lock_dir(0o755);
    assert!(
        refused.code == 2 && refused.stderr.contains("git worktree add could not make"),
        "{}",
        refused.stderr
    );
}

#[test]
fn a_tree_whose_tasks_are_ticked_under_it_stays_held_across_a_handout() {
    // a ticked task's builder may still be working in its tree, so a handout does not free it, or that builder's hand-in would find
    // no pool tree. A held tree is freed only by its builder's make builder-done or by make builder-tree-release; the handout names
    // it with that release and leaves it held
    let (dir, root) = layout_world("pool-landed");
    let e = env(&dir);
    // T09 is ticked in the fixture's tasks.md, as a land-batch, a hand tick or a moot tick leaves it while its builder works
    let first = run(&words(&["take", "T09", "9001"]), &root, &e);
    put(
        &root,
        "specs/open/features/9001-x/tasks-done.md",
        "- [X] T08 archived\n",
    );
    // the archive split into parts: T08 is read there
    karo_records::features::archive::fold(&root.join("specs/open/features/9001-x"), true).unwrap();
    assert!(!root
        .join("specs/open/features/9001-x/tasks-done.md")
        .exists());
    let again = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(
        again.stdout,
        format!("{}\n", dir.join("repo/.worktrees/b2").display())
    );
    assert!(again.stderr.contains(&format!("builder-tree: {} is held by 9001 T09, whose tasks are all ticked: left held - its builder's make builder-done frees it, or make builder-tree-release T=T09 F=9001 once that builder has ended\n", first.stdout.trim())), "{}", again.stderr);
    assert_eq!(pool_of(&root)[0].holder(), "9001 T09");
    // the release the line names frees it
    let freed = run(&words(&["release", "T09", "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    // an archived task's tree is named and held alike, and the freed tree is the next handout's
    let other = run(&words(&["release", "T02", "9001"]), &root, &e);
    assert_eq!(other.code, 0, "{}", other.stderr);
    let b2 = run(&words(&["take", "T08", "9001"]), &root, &e);
    assert_eq!(b2.stdout, first.stdout);
    let next = run(&words(&["take", "T03", "9001"]), &root, &e);
    assert_eq!(
        next.stdout,
        format!("{}\n", dir.join("repo/.worktrees/b2").display())
    );
    assert!(
        next.stderr
            .contains("is held by 9001 T08, whose tasks are all ticked: left held"),
        "{}",
        next.stderr
    );
    // a held tree gone from disk is released as gone, never called at the clone's HEAD
    std::fs::remove_dir_all(dir.join("repo/.worktrees/b2")).unwrap();
    let gone = run(&words(&["release", "T03", "9001"]), &root, &e);
    assert_eq!(gone.code, 0, "{}", gone.stderr);
    assert!(gone.stdout.contains("GONE from disk"), "{}", gone.stdout);
    assert!(pool_of(&root)[1].free());
}

#[test]
fn a_handout_asks_for_the_clone_s_sampler_and_never_fails_on_it() {
    let (dir, root) = layout_world("pool-sampler");
    let mut e = env(&dir);
    // the gate's `measure sampler start`, stood in for: it says where it ran, on standard error, and fails
    let stub = dir.join("sampler-start");
    write_executable(
        &stub,
        "#!/bin/sh\necho \"sampler: asked with $* in $(pwd)\" >&2\nexit 1\n",
    );
    e.sampler = words(&[&stub.to_string_lossy(), "measure", "sampler", "start"]);
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    let said = format!(
        "sampler: asked with measure sampler start in {}\n",
        root.display()
    );
    assert_eq!(first.code, 0);
    assert!(first.stderr.ends_with(&said), "{}", first.stderr);
    // a handout that is refused asks for none
    let none = run(&words(&["take", "T02", ""]), &root, &e);
    assert_eq!((none.code, none.stderr.contains("sampler:")), (2, false));
    // a program that is not there: said, and the handout stands
    e.sampler = words(&["/no/such/gate"]);
    let again = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(again.code, 0);
    let not_asked = "the memory sampler was not asked for (/no/such/gate: ";
    assert!(again.stderr.contains(not_asked));
    // the words: the gate binary's own `measure sampler start`; none at the knob's 0 or with no binary known
    let gate = || Some(std::path::PathBuf::from("/x/karo-gate"));
    let asked = super::sampler_words(gate(), "");
    assert_eq!(
        asked,
        words(&["/x/karo-gate", "measure", "sampler", "start"])
    );
    assert_eq!(super::sampler_words(gate(), "1"), asked);
    assert!(super::sampler_words(gate(), "0").is_empty());
    assert!(super::sampler_words(None, "").is_empty());
    // the apply's words: the gate binary's no-commit carry; none with no binary known
    assert_eq!(
        super::apply_words(gate()),
        words(&["/x/karo-gate", "land", "--carry", "--no-commit"])
    );
    assert!(super::apply_words(None).is_empty());
    // the land doors' words
    assert_eq!(super::land_words(gate()), words(&["/x/karo-gate", "land"]));
    assert!(super::land_words(None).is_empty());
    let apart = ["setsid", "/x/karo-gate", "builder-tree", "file-head"];
    assert_eq!(super::env::beside_words(gate()), words(&apart));
    assert!(super::env::beside_words(None).is_empty());
    // the task program, which every handout runs as, has neither verb: each goes through the launcher
    let task = || Some(std::path::PathBuf::from("/x/karo-gate-task"));
    for asked in [
        super::sampler_words(task(), ""),
        super::land_words(task()),
        super::apply_words(task()),
    ] {
        assert!(asked[0].ends_with("/scripts/gates/karo-gate.sh"));
    }
}

#[test]
fn a_warm_handout_drops_the_tree_s_rendered_messages_and_its_greens() {
    // the wordings a guard's suite rendered in an earlier hold (`<git dir>/hooks-test/messages`) go at the next handout, or `make
    // guard-messages` would name some that the new HEAD does not render
    let (dir, root) = layout_world("pool-messages");
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    assert_eq!(run(&words(&["take", "T01", "9001-x"]), &root, &e).code, 0);
    let own = super::tree_git_dir(&b1).unwrap();
    let store = own.join("hooks-test/messages");
    // the greens of the task before stand for nothing the next one hands in, which would read each of them
    put(&own, "builder-green", "0123abcd rust/gate/crates/core\n");
    put(
        &store,
        "escalation-hooks.sh.jsonl",
        "{\"key\": \"a01405381091d548\"}\n",
    );
    assert_eq!(run(&words(&["release", "T01", "9001"]), &root, &e).code, 0);
    assert_eq!(run(&words(&["take", "T02", "9001-x"]), &root, &e).code, 0);
    assert!(!store.join("escalation-hooks.sh.jsonl").exists());
    assert!(!own.join("builder-green").exists());
}

// The handout reads the clone's switch record: one that does not parse is refused, no tree handed out.
#[test]
fn the_handout_reads_the_clone_s_record_and_refuses_one_that_does_not_parse() {
    let (dir, root) = layout_world("pool-knobs");
    let common = common_of(&root).to_string_lossy().into_owned();
    let record = |body: &str| {
        karo_os::testkit::knobs::write(&root, &body);
    };
    // no record, and outside a repository: the defaults, and nothing refused
    assert_eq!(super::knobs(&common), "");
    assert_eq!(super::knobs(""), "");
    record("{\"review-tier\": {\"state\": \"builder\"}}");
    assert_eq!(super::knobs(&common), "");
    record("{");
    let given = super::knobs(&common);
    assert!(given.contains("MALFORMED"), "{given}");
    // the handout says it and hands nothing out; with the knob back, it hands a tree out
    let mut e = env(&dir);
    e.knobs = given.clone();
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    assert_eq!(
        said.stderr,
        format!("builder-tree: refused - no tree handed out: {given}\n")
    );
    assert!(pool_of(&root).is_empty());
    e.knobs = String::new();
    assert_eq!(run(&words(&["take", "T01", "9001"]), &root, &e).code, 0);
    // the process's own reading: this test's working directory is a tree of some clone or none, and either way it reads
    let live = Env::live();
    assert!(live.knobs.is_empty() || live.knobs.contains("make tiers SET="));
}

// Catches a scratch repository read as one of the tiers, one with the branch read as without it, and a layout that lost `staging` read as
// a scratch repository: its handout is to refuse, not to read the clone's own files unsaid.
#[test]
fn a_repository_of_the_layout_or_with_staging_files_onto_it() {
    let (_layout, root) = layout_world("pool-files-onto");
    assert!(super::env::staged(&root));
    let plain = crate::told::repo("pool-files-plain");
    assert!(!super::env::staged(plain.path()));
    let head = git(plain.path(), &["rev-parse", "HEAD"]);
    git(plain.path(), &["update-ref", "refs/heads/staging", &head]);
    assert!(super::env::staged(plain.path()));
}

mod back;
mod branch;
mod built_times;
mod check;
mod close_out;
mod count;
mod credentials;
mod designated;
mod develop;
mod filed;
mod git_settings;
mod gone;
mod grow;
mod grown;
mod hooks_path;
mod lane;
mod launched;
mod layout;
mod left_out;
mod memuse;
mod occupied;
mod overlapping;
mod park;
mod pause;
mod pids;
mod pin;
mod rehanded;
mod repaired;
mod role;
mod shed;
mod staging_start;
mod turn;
mod unstarted;

// A batch's fix-up is handed out at the batch's ref (`take ... at=<ref>`), in a cold tree and in a warm one alike, and builds on no
// done commit: those of the batch's tasks wait on the lane, and applied over the batch they would stand twice. A ref that names no
// commit hands nothing out.
#[test]
fn a_fix_up_s_tree_is_handed_out_at_the_batch_s_ref_and_builds_on_no_done_commit() {
    let (dir, root) = layout_world("at-batch");
    let mut e = env(&dir);
    // an apply program that never ends verified: any handout that builds on a done commit is refused
    e.apply = vec!["false".to_owned()];
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let made = |m: &str| git(&root, &["commit-tree", &tree_of, "-p", "HEAD", "-m", m]);
    let done = made("9001 T01: its change");
    git(&root, &["update-ref", "refs/karo/done/9001-T01", &done]);
    let batch = made("the batch as carried");
    let at = "refs/karo/batch/9001-1";
    git(&root, &["update-ref", at, &batch]);
    let take = |last: &str| run(&words(&["take", "T01", "9001", last]), &root, &e);
    // no such ref: refused, nothing held
    let none = take("at=refs/karo/batch/9001-9");
    assert_eq!(none.code, 2);
    assert!(none
        .stderr
        .contains("refs/karo/batch/9001-9 names no commit in"));
    assert!(pool_of(&root).is_empty());
    // cold, at the ref: the new tree stands at the batch's commit
    let cold = take("at=refs/karo/batch/9001-1");
    assert_eq!(cold.code, 0, "{}", cold.stderr);
    let tree = PathBuf::from(cold.stdout.trim());
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), batch);
    let stands = format!(
        "builder-tree: it stands at {at}, the batch as the lane carried it ({})\n",
        &batch[..10]
    );
    assert!(cold.stderr.contains(&stands), "{}", cold.stderr);
    // warm, at the ref: brought there from the clone's HEAD its release left it at
    run(&words(&["release", "T01", "9001"]), &root, &e);
    assert_ne!(git(&tree, &["rev-parse", "HEAD"]), batch);
    // the same take at the clone's HEAD builds on T01's done commit, and is refused where that apply fails
    let plain = take("");
    assert_eq!(plain.code, 2, "{}", plain.stderr);
    assert!(plain.stderr.contains("could not build on"));
    let warm = take("at=refs/karo/batch/9001-1");
    assert_eq!(warm.code, 0, "{}", warm.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), batch);
    let held = format!(
        "is held by 9001 T01, at {at}, the batch as the lane carried it ({}), its build cache kept: warm",
        &batch[..10]
    );
    assert!(warm.stderr.contains(&held), "{}", warm.stderr);
    assert!(!warm.stderr.contains("builds on"), "{}", warm.stderr);
}

#[test]
fn a_handout_leaves_the_clone_and_every_pool_tree_with_git_s_large_tree_settings() {
    // cold, the clone's config gets each setting and the new tree reads it; warm, a setting taken off the clone is put back, and
    // one still held is not written twice
    let (dir, root) = layout_world("pool-large");
    let e = env(&dir);
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let b1 = dir.join("repo/.worktrees/b1");
    for (key, value) in super::large::SETTINGS {
        assert_eq!(git(&root, &["config", "--local", "--get", key]), value);
        assert_eq!(git(&b1, &["config", "--get", key]), value);
    }
    // no watcher: this container's git has none to run
    let fsmonitor = karo_gate_core::spawn::output(std::process::Command::new("git").args([
        "-C",
        &b1.to_string_lossy(),
        "config",
        "--get",
        "core.fsmonitor",
    ]))
    .unwrap();
    assert_eq!(fsmonitor.status.code(), Some(1));
    let released = run(&words(&["release", "T01"]), &root, &e);
    assert_eq!(released.code, 0, "{}", released.stdout);
    git(
        &root,
        &["config", "--local", "--unset", "core.untrackedCache"],
    );
    let warm = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(warm.stdout, first.stdout, "{}", warm.stderr);
    assert_eq!(
        git(&b1, &["config", "--get", "core.untrackedCache"]),
        "true"
    );
    assert_eq!(
        git(
            &root,
            &["config", "--local", "--get-all", "feature.manyFiles"]
        ),
        "true"
    );
}

// Catches git's own fault that leaves a filing's index behind: a `git status` that read the index before a commit changed it, held here
// by a slow filter, writes its old copy back at its end, and an earlier version of the file stands staged (S2024). Under the pool's
// settings git sees that the index has moved and writes nothing.
#[test]
fn a_status_under_the_pool_s_settings_never_writes_back_an_index_it_read_before_a_commit() {
    let dir = karo_os::tempdir::TempDir::new("pool-late-status");
    let (root, begun, go) = (
        dir.path().join("r"),
        dir.path().join("begun"),
        dir.path().join("go"),
    );
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q"]);
    super::large::set(&root);
    git(&root, &["config", "user.name", "t"]);
    git(&root, &["config", "user.email", "t@t"]);
    std::fs::write(root.join(".gitattributes"), "*.slow filter=slow\n").unwrap();
    std::fs::write(root.join("a.slow"), "x\n").unwrap();
    std::fs::write(root.join("note.md"), "one\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "one"]);
    // the filter says it has begun, then waits: the status has read the index by then, and writes it once let go
    let (b, g) = (begun.display(), go.display());
    let slow = format!("sh -c ': > {b}; n=0; while [ ! -e {g} ] && [ $n -lt 600 ]; do sleep 0.05; n=$((n+1)); done; cat'");
    git(&root, &["config", "filter.slow.clean", &slow]);
    let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    let file = std::fs::File::options()
        .write(true)
        .open(root.join("a.slow"))
        .unwrap();
    file.set_modified(old).unwrap();
    let at = root.clone();
    let status = std::thread::spawn(move || {
        karo_gate_core::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&at)
                .args(["status", "--short"])
                .env("GIT_OPTIONAL_LOCKS", "1"),
        )
    });
    let by = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !begun.exists() && std::time::Instant::now() < by {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(begun.exists());
    std::fs::write(root.join("note.md"), "two\n").unwrap();
    let blob = git(&root, &["hash-object", "-w", "note.md"]);
    git(
        &root,
        &[
            "update-index",
            "--cacheinfo",
            &format!("100644,{blob},note.md"),
        ],
    );
    let tree = git(&root, &["write-tree"]);
    let made = git(&root, &["commit-tree", &tree, "-p", "HEAD", "-m", "two"]);
    git(&root, &["update-ref", "HEAD", &made]);
    std::fs::write(&go, "").unwrap();
    assert!(status.join().unwrap().unwrap().status.success());
    assert_eq!(git(&root, &["diff", "--cached", "--name-only"]), "");
}

// A staged integrate repair's handout stands at `staging` (`at=refs/heads/staging`), builds on no done commit, since for a revert
// that would be the failing change itself, and runs the land crate's `--keep` door in the tree, its conflict left and said. A door
// that refuses, or a keep of no form, hands nothing out and holds nothing, cold or warm.
#[test]
fn a_staged_repair_s_tree_stands_at_staging_and_keeps_its_merge_or_revert_in_conflict() {
    let (dir, root) = layout_world("keep-staged");
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let made = |m: &str| git(&root, &["commit-tree", &tree_of, "-p", "HEAD", "-m", m]);
    let done = made("9001 T01: the failing change");
    git(&root, &["update-ref", "refs/karo/done/9001-T01", &done]);
    let staging = made("staging's tip");
    git(&root, &["update-ref", "refs/heads/staging", &staging]);
    let main = "a".repeat(40);
    let e = |code: i32| Env {
        // an apply that never ends verified: a handout that built on T01's done commit would be refused
        apply: vec!["false".to_owned()],
        land: crate::told::keeping(code),
        ..env(&dir)
    };
    let take = |t: &str, f: &str, keep: &str, e: &Env| {
        run(
            &words(&["take", t, f, "at=refs/heads/staging", keep]),
            &root,
            e,
        )
    };
    // a refusing door, cold: nothing handed out, nothing held
    let no = take("r1", "main", &format!("keep=merge:{main}"), &e(2));
    assert_eq!(no.code, 2, "{}", no.stderr);
    assert!(
        no.stderr
            .contains("the repair's merge of aaaaaaaaaa could not be applied in"),
        "{}",
        no.stderr
    );
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    // a main conflict, warm: at staging, the door asked to merge main, its paths said
    let r = take("r1", "main", &format!("keep=merge:{main}"), &e(3));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = PathBuf::from(r.stdout.trim());
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging);
    assert_eq!(dir.kept(), format!("--keep merge {main}"));
    assert!(
        r.stderr
            .contains(&format!("at refs/heads/staging's tip ({})", &staging[..10])),
        "{}",
        r.stderr
    );
    assert!(r.stderr.contains("builder-tree: keep: said\nbuilder-tree: left unmerged for the builder: rust/lib.rs (resolve each"), "{}", r.stderr);
    assert_eq!(pool_of(&root)[0].holder(), "main r1");
    run(&words(&["release", "r1", "main"]), &root, &e(0));
    // a revert, the failing change's own task: no build on its done commit, the door asked to revert it
    let r = take("T01", "9001", &format!("keep=revert:{done}"), &e(0));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(dir.kept(), format!("--keep revert {done}"));
    assert!(!r.stderr.contains("builds on"), "{}", r.stderr);
    assert!(
        r.stderr.contains("builder-tree: keep: said\n"),
        "{}",
        r.stderr
    );
    run(&words(&["release", "T01", "9001"]), &root, &e(0));
    // a keep of no form: refused, the hold released
    let odd = take("T01", "9001", "keep=revert", &e(0));
    assert_eq!(odd.code, 2);
    assert!(
        odd.stderr.contains("keep=revert is no form"),
        "{}",
        odd.stderr
    );
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    // a red merge's: at staging, nothing kept, nothing built on
    let red = run(
        &words(&["take", "r2", "main", "at=refs/heads/staging"]),
        &root,
        &e(2),
    );
    assert_eq!(red.code, 0, "{}", red.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging);
}

// A git that did not start is said as that, and refused; no repository is said as that, and only the caller refuses it.
#[test]
fn a_git_that_did_not_start_is_never_read_as_no_repository() {
    let gone = super::NoPool::NoStart("Bad address (os error 14) (started 3 times)".to_owned());
    let said = gone.refusal("task-add").unwrap();
    assert_eq!(
        said.stderr,
        "task-add: git did not start (Bad address (os error 14) (started 3 times)) - run it again\n"
    );
    assert_eq!(said.code, 2);
    assert!(super::NoPool::NotARepo.refusal("task-add").is_none());
    // a directory outside the one repository this thread holds
    let _told = crate::told::repo("builder-tree-elsewhere");
    let dir = karo_os::tempdir::TempDir::new("builder-tree-no-repo");
    let none = super::pool(dir.path()).err().unwrap();
    assert_eq!(none.to_string(), "not in a git repository");
    // a start's own error reads as one that did not start
    let start = super::NoPool::from(std::io::Error::other("Bad address"));
    assert_eq!(
        start.to_string(),
        "git did not start (Bad address) - run it again"
    );
}

#[test]
fn a_git_that_cannot_name_the_tree_s_git_dir_is_an_error_never_a_relative_path() {
    // a failed `git rev-parse --absolute-git-dir` read as an empty path would make the handout write its files, and wipe the
    // message store, relative to the process's working directory
    let (_world, root) = layout_world("pool-git-dir-names");
    let dir = karo_gate_core::ci::fixtures::scratch("pool-git-dir-fails");
    for tree in [dir.path().to_path_buf(), dir.path().join("gone")] {
        let said = super::tree_git_dir(&tree).unwrap_err();
        let want = format!(
            "git could not name {}'s git directory (exit status: 128): fatal: ",
            tree.display()
        );
        assert_eq!(said.get(..want.len()), Some(want.as_str()));
    }
    // a pool tree's is its own, absolute
    let named = super::tree_git_dir(&root).unwrap();
    assert_eq!(named, common_of(&root).join("worktrees/coordinator"));
    // and a handout whose tree git cannot name keeps no commit, never one at a relative path
    super::handed_out_at(&dir.path().join("gone"), "head");
    assert!(!Path::new(super::BASE).exists());
}

// Would catch: a cache on the external drive listed with its link's size, nothing, in place of its folder's.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_cache_on_the_external_drive_has_the_size_of_its_folder_there() {
    let dir = karo_os::tempdir::TempDir::new("pool-size-linked");
    let (to, cache) = (dir.join("ext/b1"), dir.join("b1"));
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join("lib"), vec![1_u8; 3 << 20]).unwrap();
    std::os::unix::fs::symlink(&to, &cache).unwrap();
    let size = super::standing::cache_size(&cache);
    assert!(size.starts_with("3."), "{size}");
}
