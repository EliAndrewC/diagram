//! The cache's sweep on a fixture in the develop branch layout (463 T013; step 11's world, 476 T13): a cargo root, the main
//! checkout (`diagram`, its `.git` the one registry, naming the coordinator's tree) with a builder's worktree `b1` registered in it,
//! its `.clones/` holding only the old shape's leftovers with a live reader (`.tools/`, `.session-clones/`), and every entry's age set
//! by hand.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::{plan, variant_of};
use crate::guards::scratch_sweep_hooks::Config;
use crate::shared::tempdir::TempDir;

const DAY: u64 = 86_400;

/// Write `path` and set it and every directory from it up to `top` to `days` ago.
fn put(top: &Path, path: &Path, days: u64) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x").unwrap();
    age(top, path, days);
}

/// A directory with nothing in it, `days` old, as are its parents up to `top`.
fn dir(top: &Path, path: &Path, days: u64) {
    std::fs::create_dir_all(path).unwrap();
    age(top, path, days);
}

fn age(top: &Path, path: &Path, days: u64) {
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

/// A worktree `<mirror>/.worktrees/<name>` registered in the main checkout (`<mirror>/.git/worktrees/<name>/gitdir`): a live tree.
fn tree(c: &Config, name: &str) {
    let admin = c.mirror.join(".git/worktrees").join(name);
    let at = c.mirror.join(".worktrees").join(name);
    std::fs::create_dir_all(&admin).unwrap();
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(admin.join("gitdir"), format!("{}/.git\n", at.display())).unwrap();
}

fn world() -> (TempDir, Config) {
    let base = TempDir::new("guard-sweep-cargo");
    let mut c = Config::from_env(&|_| None, 4242);
    c.cargo = base.join("cargo");
    c.mirror = base.join("diagram");
    c.clones = c.mirror.join(".clones");
    for leftover in [".tools", ".session-clones"] {
        std::fs::create_dir_all(c.clones.join(leftover)).unwrap();
    }
    let coordinator = crate::shared::builder_pool::Tree {
        tree: c.mirror.join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![crate::shared::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    std::fs::create_dir_all(c.mirror.join(".git")).unwrap();
    crate::shared::builder_pool::write(&c.mirror.join(".git"), &[coordinator]).unwrap();
    tree(&c, "b1");
    (base, c)
}

fn names(found: &[(PathBuf, &str)], c: &Config) -> Vec<String> {
    let mut v: Vec<String> = found
        .iter()
        .map(|(p, _)| p.strip_prefix(&c.cargo).unwrap().display().to_string())
        .collect();
    v.sort();
    v
}

fn cutoff() -> SystemTime {
    SystemTime::now() - Duration::from_secs(3 * DAY)
}

#[test]
fn a_gone_tree_s_build_goes_whole_and_a_live_one_loses_only_old_variants() {
    let (_base, c) = world();
    let k = &c.cargo;
    // the mirror's and a registered worktree's, however old, are kept whole
    put(k, &k.join("diagram/l7r-guard.good"), 30);
    put(k, &k.join("b1/debug/x"), 30);
    // a scratch clone's, idle: whole; a fresh one: kept
    put(k, &k.join("gone-scratch/debug/deps/liba-1.rlib"), 9);
    built_from(k, &k.join("gone-scratch"), &k.join("no/such/tree"), 9);
    put(k, &k.join("fresh-scratch/debug/x"), 0);
    // eighteen old variants of one crate in a store: the oldest two go, sixteen kept (451 T158); five fresh ones of another: none
    for (i, d) in (10..28).enumerate() {
        put(
            k,
            &k.join(format!("diagram/debug/deps/libserde-h{i}.rlib")),
            d,
        );
    }
    for i in 0..5 {
        put(
            k,
            &k.join(format!("diagram/debug/deps/libfresh-h{i}.rlib")),
            0,
        );
    }
    // incremental and fingerprint entries are directories; a nested coverage target's store is found too
    for (i, d) in (10..27).enumerate() {
        dir(
            k,
            &k.join(format!(
                "b1/cover-gate/target/debug/incremental/l7r_fixture-h{i}"
            )),
            d,
        );
    }
    // a store deeper than five is not looked for, and a symlink is not followed
    for i in 0..18 {
        put(k, &k.join(format!("b1/a/b/c/d/e/deps/liby-{i}.rlib")), 30);
    }
    std::os::unix::fs::symlink(k.join("gone-scratch"), k.join("link")).unwrap();
    std::os::unix::fs::symlink(
        k.join("gone-scratch"),
        k.join("diagram/debug/deps/libz-1.rlib"),
    )
    .unwrap();
    std::fs::write(k.join("a-file"), "x").unwrap();
    let got = plan(&c, cutoff(), &[], within());
    // the coverage target's seventeen: four kept (473 T04)
    let mut want: Vec<String> = [
        "diagram/debug/deps/libserde-h16.rlib",
        "diagram/debug/deps/libserde-h17.rlib",
        "gone-scratch",
    ]
    .map(str::to_owned)
    .into();
    want.extend(
        (4..17).map(|i| format!("b1/cover-gate/target/debug/incremental/l7r_fixture-h{i}")),
    );
    want.sort();
    assert_eq!(names(&got, &c), want);
    // no cache is no sweep
    let mut blind = Config::from_env(&|_| None, 4242);
    blind.clones = c.clones.clone();
    blind.mirror = c.mirror.clone();
    blind.cargo = c.cargo.join("a-file");
    assert!(plan(&blind, cutoff(), &[], within()).is_empty());
}

/// What at the cache's root is no build directory goes once idle (451 T523): a loose file (444 T17's `fixture-*.profraw`,
/// `fixture.profdata`, cargo's `.rustc_info.json` of a run that used the root as its target), and a shell that holds nothing but
/// cargo's two markers (`tree/`, its profile evicted) - whatever its name, `tree` and `main-tree` no longer built into; never the
/// root's `CACHEDIR.TAG`, a fresh one, a held one, a live tree's shell, or a directory with anything else in it.
#[test]
fn what_at_the_root_is_no_build_directory_goes_once_idle() {
    let (_base, c) = world();
    let k = &c.cargo;
    for f in [
        "fixture-1-2_3.profraw",
        "fixture.profdata",
        ".rustc_info.json",
        "CACHEDIR.TAG",
    ] {
        put(k, &k.join(f), 9);
    }
    put(k, &k.join("fresh.profraw"), 0);
    put(k, &k.join("held.profraw"), 9);
    for shell in ["tree", "main-tree", "old-shell", "b1", "held-shell"] {
        put(k, &k.join(shell).join(".rustc_info.json"), 9);
        put(k, &k.join(shell).join("CACHEDIR.TAG"), 9);
    }
    dir(k, &k.join("empty-shell"), 9);
    put(k, &k.join("fresh-shell/CACHEDIR.TAG"), 0);
    // the guard's kept binary beside the markers is no shell (`diagram-research/`, no profile, no dep-info)
    put(k, &k.join("kept-binary/CACHEDIR.TAG"), 9);
    put(k, &k.join("kept-binary/l7r-guard.good"), 9);
    // a model trial's arm, its checkout under its own name and gone: proven dead by its dep-info
    put(k, &k.join("tree/debug/x"), 9);
    built_from(k, &k.join("tree"), &k.join("no/such/arm/tree"), 9);
    let held = [k.join("held.profraw"), k.join("held-shell/CACHEDIR.TAG")];
    let got = plan(&c, cutoff(), &held, within());
    assert_eq!(
        names(&got, &c),
        ["empty-shell", "main-tree", "old-shell", "tree"]
    );
    // the loose files are `loose`'s since 462 T301 part 4 (a held one left out with every plan's, by `items`)
    assert_eq!(
        names(&super::loose(&c, cutoff()), &c),
        [
            ".rustc_info.json",
            "fixture-1-2_3.profraw",
            "fixture.profdata",
            "held.profraw"
        ]
    );
}

/// 462 T301 part 4: a loose file at the cache's root, and a profile loose at the top of a coverage directory's `target/` (the family
/// directories' `rust-<pid>-<id>.profraw` of 2026-11-11, before 449 T108 gave each crate's run its own `view/`), are planned and taken
/// while a build runs elsewhere - no build reads or writes either, and the cache's share otherwise waited on 28 of 30 samples - but
/// never `CACHEDIR.TAG`, a fresh one, a held one, or anything inside a profile.
#[test]
fn a_loose_file_and_a_stray_profile_go_while_a_build_runs() {
    let (base, mut c) = world();
    let k = c.cargo.clone();
    c.proc = base.join("proc");
    put(&c.proc, &c.proc.join("7/comm"), 0);
    std::fs::write(c.proc.join("7/comm"), "cargo\n").unwrap();
    for f in [
        "fixture-1-2_3.profraw",
        "fixture.profdata",
        "CACHEDIR.TAG",
        "b1/cover-gate/target/rust-1-2_3.profraw",
        "b1/cover-gate/target/debug/deps/x-1.profraw",
        "b1/debug/deps/liba-1.rlib",
    ] {
        put(&k, &k.join(f), 9);
    }
    put(&k, &k.join("b1/cover-guard/target/rust-9-9_9.profraw"), 0);
    let held = k.join("fixture.profdata");
    let _open = File::open(&held).unwrap();
    std::os::unix::fs::symlink(&held, c.proc.join("7/cwd")).unwrap();
    let (items, build) =
        crate::guards::scratch_sweep_hooks::sweep::cache_plan(&c, cutoff(), SystemTime::now(), 0);
    assert_eq!(build.as_deref(), Some("7 cargo"));
    let mut got: Vec<String> = items
        .iter()
        .map(|i| i.path.strip_prefix(&k).unwrap().display().to_string())
        .collect();
    got.sort();
    assert_eq!(
        got,
        [
            "b1/cover-gate/target/rust-1-2_3.profraw",
            "fixture-1-2_3.profraw"
        ]
    );
    assert!(items
        .iter()
        .all(|i| crate::guards::scratch_sweep_hooks::sweep::take(&c, i) && !i.path.exists()));
}

/// A build directory's top dep-info, `<target>/<profile>/<bin>.d`, naming the tree it was built from, `days` old.
fn built_from(top: &Path, target: &Path, tree: &Path, days: u64) {
    let d = target.join("tool/l7r-gate.d");
    put(top, &d, days);
    std::fs::write(
        &d,
        format!(
            // a path outside any tree and a relative one name no tree
            "{}: {}/rust/gate/src/main.rs {}/rust/Cargo.toml /usr/include/x.h rel/rust/a.rs\n",
            target.join("tool/l7r-gate").display(),
            tree.display(),
            tree.display()
        ),
    )
    .unwrap();
    age(top, &d, days);
}

#[test]
fn a_target_is_taken_whole_only_once_proven_dead() {
    let (base, c) = world();
    let k = c.cargo.clone();
    let living = base.join("scratch/t94/rc");
    std::fs::create_dir_all(living.join("rust")).unwrap();
    // rc (2026-11-22's dry run): a scratch clone's checks target, its run record empty, its tree still on disk - kept
    for f in ["rust-checks-run.lock", "debug/x", "cover-gate/x"] {
        put(&k, &k.join("rc").join(f), 9);
    }
    std::fs::write(k.join("rc/rust-checks-run.json"), r#"{"members":[]}"#).unwrap();
    age(&k, &k.join("rc/rust-checks-run.json"), 9);
    built_from(&k, &k.join("rc"), &living, 9);
    // names a current code path builds into, their last tree gone: the hooks suites' and the review snapshot's `clone`, the landing
    // trees' roles (`land`, `tooling`), the lane's head start beside a review (`land-head`, 468 T243) - kept; the model trial's
    // `tree` and `main-tree`, built into by no code since 451 T523 - taken
    let gone = base.join("nowhere");
    for name in ["clone", "land-head", "tree", "main-tree", "land", "tooling"] {
        built_from(
            &k,
            &k.join(name),
            &gone.join(".git/review-snapshot/u").join(name),
            9,
        );
    }
    // no dep-info to read: it cannot be proven dead - kept
    put(&k, &k.join("unknown/debug/x"), 9);
    // head: its one tree gone and no code path names it - taken
    built_from(&k, &k.join("head"), &gone.join("t235/head"), 9);
    // a trial worktree removed by hand just after its build (451 T246's point 2): its build directory goes at the next sweep with no
    // idle wait - keyed to its tree's existence, not its age
    built_from(&k, &k.join("trial-wt"), &gone.join("t300/trial-wt"), 0);
    assert_eq!(
        names(&plan(&c, cutoff(), &[], within()), &c),
        ["head", "main-tree", "tree", "trial-wt"]
    );
}

#[test]
fn an_entry_whose_age_cannot_be_read_is_kept() {
    use std::os::unix::fs::PermissionsExt;
    let (_base, c) = world();
    let k = &c.cargo;
    let store = k.join("b1/debug/incremental");
    for i in 0..18 {
        dir(k, &store.join(format!("c-h{i}/s")), 20);
    }
    let locked = store.join("c-h0/s");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    age(k, &store.join("c-h0"), 20);
    let got = names(&plan(&c, cutoff(), &[], within()), &c);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(!got.iter().any(|g| g.ends_with("c-h0")), "{got:?}");
}

#[test]
fn a_variant_is_its_name_without_the_hash() {
    assert_eq!(variant_of("libserde-ab12.rlib"), "libserde.rlib");
    assert_eq!(variant_of("serde-ab12.d"), "serde.d");
    assert_eq!(variant_of("l7r_gate-0hjj"), "l7r_gate.");
    assert_eq!(variant_of("plain"), "plain.");
    assert_eq!(variant_of(".hidden"), ".hidden.");
    assert_eq!(variant_of("a-b.x-y"), "a-b.x.");
}

#[test]
fn a_registered_worktree_s_name_and_the_tooling_landing_s_are_live_and_a_used_target_is_kept_whole()
{
    let (base, c) = world();
    let k = c.cargo.clone();
    // a worktree of the main checkout made in scratch (`/tmp/t33/wt`): its name's build directory is live; one whose tree is gone is not, nor
    // an admin directory with no gitdir
    let scratch = base.join("scratch/t33/wt");
    std::fs::create_dir_all(&scratch).unwrap();
    let admin = c.mirror.join(".git/worktrees");
    std::fs::create_dir_all(admin.join("wt")).unwrap();
    std::fs::write(
        admin.join("wt/gitdir"),
        format!("{}/.git\n", scratch.display()),
    )
    .unwrap();
    std::fs::create_dir_all(admin.join("gone")).unwrap();
    std::fs::write(
        admin.join("gone/gitdir"),
        format!("{}/.git\n", base.join("nowhere/old").display()),
    )
    .unwrap();
    std::fs::create_dir_all(admin.join("bare")).unwrap();
    for name in ["wt", "old", "land-tooling", "held", "running", "ran"] {
        put(&k, &k.join(format!("{name}/debug/x")), 9);
        built_from(&k, &k.join(name), &base.join("nowhere").join(name), 9);
    }
    // held: a live process's path under it; running: a run record naming this very process; ran: one naming a process gone, deeper
    let me = std::process::id();
    let start = super::started(&c.proc, u64::from(me)).unwrap();
    std::fs::write(
        k.join("running/debug/rust-checks-run.json"),
        serde_json::json!({"members": [{"pid": 0}, {"pid": me, "start": start}]}).to_string(),
    )
    .unwrap();
    std::fs::create_dir_all(k.join("ran/a/b")).unwrap();
    std::fs::write(
        k.join("ran/a/b/rust-checks-run.json"),
        serde_json::json!({"members": [{"pid": me, "start": start + 1}]}).to_string(),
    )
    .unwrap();
    age(&k, &k.join("ran/a/b/rust-checks-run.json"), 9);
    let held = [k.join("held/debug/.cargo-lock")];
    let got = names(&plan(&c, cutoff(), &held, within()), &c);
    assert_eq!(got, ["old", "ran"]);
    // the world's b1 and the scratch wt
    assert_eq!(super::worktrees(&c).len(), 2);
    assert!(super::started(&c.proc, 4_000_000_000).is_none());
}

/// Within the budget: no live tree's profile asked for (451 T245).
fn within() -> super::Budget {
    super::Budget {
        need: 0,
        idle: SystemTime::now(),
    }
}

#[test]
fn past_the_budget_a_profile_taken_whole_lists_none_of_its_variants() {
    let (_base, c) = world();
    let k = &c.cargo;
    // eighteen old variants in a live clone's coverage profile, and in its debug profile, built today
    for (i, d) in (10..28).enumerate() {
        put(k, &k.join(format!("b1/cover-gate/deps/liba-h{i}.rlib")), d);
    }
    for i in 0..18 {
        put(k, &k.join(format!("b1/debug/deps/libb-h{i}.rlib")), 0);
    }
    let all = super::Budget {
        need: u64::MAX,
        idle: SystemTime::now() - Duration::from_secs(DAY),
    };
    let got = names(&plan(&c, SystemTime::now(), &[], all), &c);
    // the idle profile whole, none of its variants beside it; the fresh profile kept, its variants past sixteen pruned
    assert!(got.contains(&"b1/cover-gate".to_owned()), "{got:?}");
    let inside = got.iter().any(|n| n.starts_with("b1/cover-gate/"));
    assert!(!inside, "{got:?}");
    assert_eq!(
        got.iter()
            .filter(|n| n.starts_with("b1/debug/deps/"))
            .count(),
        2
    );
}

/// 463 T013 (FR-008): in the develop branch layout (the main checkout's registry naming the coordinator's tree) the live trees are
/// the main checkout's registered worktrees and its landing trees' roles (`land`, `tooling`, `land-tooling`), so with no clones
/// directory a dead build directory still goes whole.
#[test]
fn in_the_develop_branch_layout_the_main_checkout_names_the_live_trees() {
    let (base, mut c) = world();
    let k = c.cargo.clone();
    c.clones = base.join("no-clones");
    let gone = base.join("nowhere");
    for name in ["b1", "land", "tooling", "land-tooling", "dead"] {
        built_from(&k, &k.join(name), &gone.join(name), 9);
    }
    assert_eq!(names(&plan(&c, cutoff(), &[], within()), &c), ["dead"]);
}

/// THE OLD SHAPE'S ONE CASE, kept until `trees`' clones-directory arm goes (476 T100; step 11's R0 removes the resolver's old arm
/// first): a mirror in no develop branch layout (its registry naming no coordinator) whose clones directory cannot be listed reads
/// no live tree, so no build directory is removed whole - only the old shape reaches it, and it is that arm's only test.
#[test]
fn in_the_old_shape_a_clones_directory_unread_keeps_every_build_directory_whole() {
    let (base, mut c) = world();
    let k = c.cargo.clone();
    c.clones = base.join("no-clones");
    built_from(&k, &k.join("dead"), &base.join("nowhere/dead"), 9);
    crate::shared::builder_pool::write(&c.mirror.join(".git"), &[]).unwrap();
    assert!(names(&plan(&c, cutoff(), &[], within()), &c).is_empty());
}

/// 473 T03: a dead build directory is planned while a build runs elsewhere, and at removal asked again - a worktree of its name
/// registered since the plan, a process holding a path under it, or a process table that cannot be read keeps it.
#[test]
fn a_dead_build_directory_goes_while_a_build_runs_elsewhere_once_still_proven_dead() {
    let (base, mut c) = world();
    let k = c.cargo.clone();
    c.proc = base.join("proc");
    put(&c.proc, &c.proc.join("7/comm"), 0);
    std::fs::write(c.proc.join("7/comm"), "cargo\n").unwrap();
    let gone = base.join("nowhere");
    for name in ["wt", "wt64", "held", "b1"] {
        built_from(&k, &k.join(name), &gone.join(name), 0);
    }
    std::os::unix::fs::symlink(k.join("held/tool/l7r-gate.d"), c.proc.join("7/cwd")).unwrap();
    let held = vec![k.join("held/tool/l7r-gate.d")];
    assert_eq!(names(&super::gone(&c, &held), &c), ["wt", "wt64"]);
    let (items, build) =
        crate::guards::scratch_sweep_hooks::sweep::cache_plan(&c, cutoff(), SystemTime::now(), 0);
    assert_eq!(build.as_deref(), Some("7 cargo"));
    let mut got: Vec<PathBuf> = items.iter().map(|i| i.path.clone()).collect();
    got.sort();
    assert_eq!(got, [k.join("wt"), k.join("wt64")]);
    // wt64's name made live since the plan (a worktree of that name): kept
    tree(&c, "wt64");
    let take = |p: &Path| {
        let i = items.iter().find(|i| i.path == p).unwrap();
        crate::guards::scratch_sweep_hooks::sweep::take(&c, i)
    };
    assert!(take(&k.join("wt")) && !k.join("wt").exists());
    assert!(!take(&k.join("wt64")) && k.join("wt64").exists());
    assert!(!super::still_dead(&c, &k.join("held"), Some(&held)));
    assert!(!super::still_dead(&c, &k.join("wt64"), None));
}

/// 473 T04 (462 T556): a coverage build directory's stores keep each unit's newest FOUR, a crate's units grouped by their kind - its
/// library, its build-script compile and its build-script run each a group of their own, told by the unit's fingerprint (462 T278:
/// at keep 3 one name group took a live `serde_json` build-script run, and keep 2 cost 297.9 s and 62 units) - and every other build
/// directory keeps sixteen (a landing's `debug/` used six `lib-l7r_shared` units within half an hour, 2026-12-01).
#[test]
fn a_coverage_directory_keeps_four_of_each_kind_and_a_debug_profile_sixteen() {
    let (_base, c) = world();
    let k = &c.cargo;
    let cover = k.join("b1/cover-gate/target/debug");
    // three kinds of `serde_json`, five old builds each: a kind's oldest goes from each store, never one of another kind's four
    for (i, d) in (10..15).enumerate() {
        for (kind, file) in [
            ("l", "lib-serde_json"),
            ("b", "build-script-build-script-build"),
            ("r", "run-build-script-build-script-build"),
        ] {
            let unit = format!("serde_json-{kind}{i}");
            put(k, &cover.join(format!(".fingerprint/{unit}/{file}")), d);
            put(
                k,
                &cover.join(format!(".fingerprint/{unit}/{file}.json")),
                d,
            );
            if kind == "l" {
                put(
                    k,
                    &cover.join(format!("deps/libserde_json-{kind}{i}.rlib")),
                    d,
                );
            } else {
                put(k, &cover.join(format!("build/{unit}/output")), d);
            }
        }
    }
    // an incremental directory names no unit: one group a crate, four kept
    for (i, d) in (10..16).enumerate() {
        dir(k, &cover.join(format!("incremental/l7r_gate-i{i}")), d);
    }
    // a debug profile's eighteen: sixteen kept
    for (i, d) in (10..28).enumerate() {
        put(k, &k.join(format!("b1/debug/deps/libserde-h{i}.rlib")), d);
    }
    let got = names(&plan(&c, cutoff(), &[], within()), &c);
    let p = "b1/cover-gate/target/debug";
    let mut want = vec![
        format!("{p}/.fingerprint/serde_json-b4"),
        format!("{p}/.fingerprint/serde_json-l4"),
        format!("{p}/.fingerprint/serde_json-r4"),
        format!("{p}/build/serde_json-b4"),
        format!("{p}/build/serde_json-r4"),
        format!("{p}/deps/libserde_json-l4.rlib"),
        format!("{p}/incremental/l7r_gate-i4"),
        format!("{p}/incremental/l7r_gate-i5"),
        "b1/debug/deps/libserde-h16.rlib".to_owned(),
        "b1/debug/deps/libserde-h17.rlib".to_owned(),
    ];
    want.sort();
    assert_eq!(got, want);
}
