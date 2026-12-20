// 470 T27: a task no queue line names is checked against EVERY held tree by the paths its box line names, and a READY entry
// against a held tree whose task no queue line names. On 2026-12-01/02 features 467 to 474 had no queues, so the overlap rule
// (T297) held nothing back: six 467 shell-walk tasks and T37/T38 edited `rust/guard/shared/records/src/tree*` in parallel, and 5 of the
// night's 8 regressions came from that crate (467 T40, T45, T50, T52, T53).

use super::*;
use crate::builder_queue::policy::held::{named, named_in, Crates};

const FAITHFUL: &str = "## Review history\n\n- 2026-12-01, round 1: FAITHFUL.\n";

#[test]
fn an_unlisted_task_whose_paths_a_held_tree_touches_is_held_back() {
    let (_dir, clone) = world("held", "");
    answered(&clone);
    put(
        &clone.join("specs/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    put(
        &clone.join("specs/9101-open/tasks.md"),
        "- [ ] T12 [bugfix] the walk, rust/guard/shared/records/src/tree/walk.rs\n- [ ] T13 [bugfix] the shell walk (rust/guard/shared/records/src/tree*)\n- [ ] T14 [bugfix] a doc, docs/guards.md\n- [ ] T15 plain work naming no path\n- [ ] T16 the brief's tree, rust/gate/crates/task/src/builder_tree.rs\n- [ ] T17 a sibling crate, rust/guard/shared2/src/x.rs\n",
    );
    put(
        &clone.join("specs/462-efficiency-backlog/queue.txt"),
        "T533 fix crates=rust/gate/crates/task files=-\nT301 fix crates=rust/guard/shared files=-\n",
    );
    let at = |b: &str| {
        clone
            .join(".worktrees")
            .join(b)
            .to_string_lossy()
            .into_owned()
    };
    l7r_base::builder_pool::write(
        &clone.join(".git"),
        &[
            tree(&at("b0"), "461", &["T76"]),
            tree(&at("b1"), "9101", &["T12"]),
            tree(&at("b2"), "462", &["T533"]),
            tree(&at("b3"), "", &[]),
        ],
    )
    .unwrap();
    let r = ranked(&clone, "");
    let all = names(&r.work);
    // T13 shares the crate rust/guard/shared/records with T12's tree, T16 the crate rust/gate/crates/task with T533's entry in flight
    for gone in ["9101 T13", "9101 T16", "9101 T12"] {
        assert!(!all.contains(&gone.to_owned()), "{gone}: {all:?}");
    }
    // a doc, a line naming no path and a crate that only begins with the same letters overlap nothing
    for kept in ["9101 T14", "9101 T15", "9101 T17"] {
        assert!(all.contains(&kept.to_owned()), "{kept}: {all:?}");
    }
    // the READY entry T301 (crates=rust/guard/shared) is held back by 9101 T12's tree, which no queue line names
    assert!(!all.contains(&"462 T301".to_owned()), "{all:?}");
    // 470 T68: each held back is said, with the tree it overlaps
    let why = |n: &str| r.passed.iter().find(|p| p.name == n).map(|p| p.why.clone());
    assert_eq!(
        why("9101 T13").as_deref(),
        // 494 T67: its line's own path, so how a path named as evidence is freed is said; a queue entry's is its crates=
        Some("overlaps 9101 T12's held tree at rust/guard/shared/records, a path its line names (there as evidence, not a file to edit: rewording the line to name no held path frees it)")
    );
    assert_eq!(
        why("462 T301").as_deref(),
        Some("overlaps 9101 T12's held tree at rust/guard/shared")
    );
    assert!(
        why("9101 T14").is_none() && why("9101 T12").is_none(),
        "{:?}",
        r.passed
    );
    // T12's tree released: T13 and T301 are offered again
    l7r_base::builder_pool::write(
        &clone.join(".git"),
        &[
            tree(&at("b0"), "461", &["T76"]),
            tree(&at("b2"), "462", &["T533"]),
        ],
    )
    .unwrap();
    let all = names(&ranked(&clone, "").work);
    for back in ["9101 T13", "9101 T12", "462 T301"] {
        assert!(all.contains(&back.to_owned()), "{back}: {all:?}");
    }
}

#[test]
fn a_line_s_paths_are_its_crates_and_its_other_repository_paths() {
    assert_eq!(
        named("- [ ] T1 fix (rust/guard/shared/records/src/tree*), `docs/guards.md`; rust/gate/crates/task/tests/a.rs and scripts/x.sh/ and the rest"),
        [
            "rust/guard/shared/records",
            "docs/guards.md",
            "rust/gate/crates/task",
            "scripts/x.sh"
        ]
    );
    assert!(named("- [ ] T2 no path at all, rust/ alone").is_empty());
    assert_eq!(
        named("- [ ] T3 docs/records/measurements/*/x.md"),
        ["docs/records/measurements"]
    );
    // f138: a possessive and a line number are no part of a path
    assert_eq!(
        named("- [ ] T4 docs/process/container.md's rule, `docs/guidance/engine/performance.md`'s table, tests/gate/test_map_vocabulary.py:44 and scripts/gates/codeid.py\u{2019}s"),
        [
            "docs/process/container.md",
            "docs/guidance/engine/performance.md",
            "tests/gate/test_map_vocabulary.py",
            "scripts/gates/codeid.py"
        ]
    );
    // a `rust/` path above any crate's `src/` or `tests/` stands as written
    assert_eq!(
        named("- [ ] T6 rust/Cargo.toml and rust/guard/shared"),
        ["rust/Cargo.toml", "rust/guard/shared"]
    );
    // without the clone's crates read, a Rust name names nothing
    assert!(named("- [ ] T5 shared::tree's walk, tree/quoted.rs").is_empty());
}

// 497 T41: on 2026-12-20 the run list's first task, 497 T34, was passed over for 496 T12's tree "at docs/tooling", each line's kind.
#[test]
fn a_line_s_bracketed_labels_name_no_path() {
    for labels in [
        "[kind: docs/tooling]",
        "[bugfix] [kind: docs/map] [procedure: docs/x]",
        "(moved from 477 T241) [benefit: 40 min/day, docs/records/measurements/2026-12-16/test-speed/]",
        "a line quoting `[kind: docs/tooling]`, then",
    ] {
        assert_eq!(
            named(&format!("- [ ] T1 {labels} scripts/x.sh")),
            ["scripts/x.sh"],
            "{labels}"
        );
    }
    // a bracket that is no label, or never closes, keeps its paths
    for kept in [
        "[docs/a.md]",
        "[see docs/a.md]",
        "x[kind: docs/a.md]",
        "[: docs/a.md]",
        "[kind: docs/a.md",
    ] {
        assert_eq!(named(&format!("- [ ] T1 {kept}")), ["docs/a.md"], "{kept}");
    }
}

#[test]
fn two_tasks_of_one_kind_that_share_no_path_do_not_overlap() {
    let (_dir, clone) = world("held-kind", "");
    answered(&clone);
    put(
        &clone.join("specs/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    put(
        &clone.join("specs/9101-open/tasks.md"),
        "- [ ] T12 [kind: docs/tooling] a guide, docs/a.md\n- [ ] T34 [kind: docs/tooling] another, docs/b.md\n- [ ] T35 [kind: docs/tooling] the first again, docs/a.md\n",
    );
    let b1 = clone.join(".worktrees/b1").to_string_lossy().into_owned();
    l7r_base::builder_pool::write(&clone.join(".git"), &[tree(&b1, "9101", &["T12"])]).unwrap();
    let all = names(&ranked(&clone, "").work);
    assert!(all.contains(&"9101 T34".to_owned()), "{all:?}");
    assert!(!all.contains(&"9101 T35".to_owned()), "{all:?}");
}

// A clone whose `rust/` holds the shared crate, the task crate, a workspace, four crates each called `c`, a build's `target/`
// and a hidden directory.
fn crates_world(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("held-{tag}"));
    let clone = dir.join("c");
    put(
        &clone.join("rust/guard/shared/Cargo.toml"),
        "[package]\nname = \"l7r_shared\"\n\n[dependencies]\nname = \"not this\"\n",
    );
    for f in ["tree.rs", "tree/quoted.rs", "tree/bind.rs", "lib.rs"] {
        put(&clone.join("rust/guard/shared/src").join(f), "");
    }
    put(
        &clone.join("rust/gate/crates/task/Cargo.toml"),
        "[package]\nname = \"l7r-gate-task\"\n",
    );
    put(&clone.join("rust/gate/crates/task/src/builder_tree.rs"), "");
    put(&clone.join("rust/gate/crates/task/src/tree.rs"), "");
    put(
        &clone.join("rust/Cargo.toml"),
        "[workspace]\nmembers = []\n",
    );
    for n in ["p1", "p2", "p3", "p4"] {
        put(&clone.join(format!("rust/{n}/c/Cargo.toml")), "");
        put(&clone.join(format!("rust/{n}/c/src/lib.rs")), "");
    }
    put(&clone.join("rust/target/debug/x/src/quoted.rs"), "");
    put(&clone.join("rust/.hidden/src/quoted.rs"), "");
    (dir, clone)
}

#[test]
fn a_line_s_rust_names_are_the_crates_they_name() {
    let (_dir, clone) = crates_world("names");
    let crates = Crates::read(&clone);
    let shared = ["rust/guard/shared"];
    let both = ["rust/gate/crates/task", "rust/guard/shared"];
    // 467 T14's, T37's and T19's own shapes (f137): a module path, a relative file, a bare file
    let t14 =
        "- [ ] T14 (462 T134) shared::tree's walk reads the `<` and `>` of a `[[ ... ]]` test";
    assert_eq!(named_in(t14, &crates), shared);
    let t37 =
        "- [ ] T37 shared::tree's nesting quote scan (tree/quoted.rs nested_spans, Nest::sub)";
    assert_eq!(named_in(t37, &crates), shared);
    assert_eq!(
        named_in("- [ ] T19 bind.rs replaced() drops it", &crates),
        shared
    );
    // a build's target and a hidden directory are never read
    assert_eq!(named_in("- [ ] T9 quoted.rs", &crates), shared);
    // a crate by its package's name, with or without its prefix, or by its directory's
    assert_eq!(
        named_in("- [ ] T1 crate::gate_task::x and l7r_shared::tree", &crates),
        both
    );
    assert_eq!(
        named_in("- [ ] T2 task::builder_tree, tree/bind.rs", &crates),
        both
    );
    // a module path no crate is called by, read as its file
    assert_eq!(named_in("- [ ] T3 tree::quoted", &crates), shared);
    assert_eq!(named_in("- [ ] T3 src::tree and tree.rs", &crates), both);
    // a name too common, or naming nothing, names no crate
    let none =
        "- [ ] T6 lib.rs, c::lib, c::crate, c::, crate::self, std::fs, /abs/x.rs, a.rs, debug::x";
    assert!(named_in(none, &crates).is_empty());
    // a clone with no rust/ reads no crates
    assert!(named_in(t14, &Crates::read(&clone.join("none"))).is_empty());
}

// 494 T40: the shared crate split into pieces, `lane` a directory of a gate crate's too.
#[test]
fn an_old_line_s_shared_module_is_the_piece_that_holds_it() {
    let dir = TempDir::new("held-pieces");
    let clone = dir.join("c");
    for (at, name, files) in [
        (
            "guard/shared/records",
            "l7r_records",
            &["tree.rs", "tree/quoted.rs"][..],
        ),
        (
            "guard/shared/lane",
            "l7r_lane",
            &["tiers.rs", "lane_log.rs"][..],
        ),
        (
            "guard/shared/queue",
            "l7r_queue",
            &["guards/set_down_hooks.rs"][..],
        ),
        (
            "gate/crates/lane",
            "l7r_gate_lane",
            &["tree.rs", "tiers.rs"][..],
        ),
    ] {
        let at = clone.join("rust").join(at);
        put(
            &at.join("Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\n"),
        );
        for f in files {
            put(&at.join("src").join(f), "");
        }
    }
    let crates = Crates::read(&clone);
    for (word, want) in [
        ("shared::tree's", "rust/guard/shared/records"),
        ("l7r_shared::tree::quoted", "rust/guard/shared/records"),
        ("crate::shared::tiers", "rust/guard/shared/lane"),
        ("shared::guards::set_down_hooks", "rust/guard/shared/queue"),
        ("l7r_lane::lane_log", "rust/guard/shared/lane"),
        // the gate's crate is the one a line calls `lane`
        ("lane::run", "rust/gate/crates/lane"),
    ] {
        let line = format!("- [ ] T1 {word} reads it");
        assert_eq!(named_in(&line, &crates), [want], "{word}");
    }
    for word in ["shared::no_such", "shared::guards", "shared::"] {
        let line = format!("- [ ] T1 {word} reads it");
        assert!(named_in(&line, &crates).is_empty(), "{word}");
    }
}

#[test]
fn an_unlisted_task_naming_its_crate_by_a_rust_name_is_held_back() {
    let (_dir, clone) = world("held-rust", "");
    answered(&clone);
    let (_crates, built) = crates_world("ranked");
    std::fs::rename(built.join("rust"), clone.join("rust")).unwrap();
    put(
        &clone.join("specs/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    put(
        &clone.join("specs/9101-open/tasks.md"),
        "- [ ] T14 (462 T134) shared::tree's walk reads the `<` and `>` of a test\n- [ ] T37 shared::tree's nesting quote scan (tree/quoted.rs nested_spans)\n- [ ] T15 plain work naming no path\n",
    );
    let at = |b: &str| {
        clone
            .join(".worktrees")
            .join(b)
            .to_string_lossy()
            .into_owned()
    };
    l7r_base::builder_pool::write(&clone.join(".git"), &[tree(&at("b1"), "9101", &["T14"])])
        .unwrap();
    let all = names(&ranked(&clone, "").work);
    // red on 0f4218b702's rule: neither line names a repository path, so T37 was offered beside T14's tree on the same crate
    assert!(!all.contains(&"9101 T37".to_owned()), "{all:?}");
    assert!(all.contains(&"9101 T15".to_owned()), "{all:?}");
}

// 470 T35 (tier review f137 on 470 T27): a held tree whose task lines name no path and no Rust name the crates resolve is read by
// the crates its brief named (`make builder-brief CRATE=`, kept on its registry entry), so work on those crates is held back.
#[test]
fn a_held_tree_whose_line_names_nothing_is_read_by_its_brief_s_crates() {
    let (_dir, clone) = world("held-brief", "");
    answered(&clone);
    put(
        &clone.join("specs/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    put(
        &clone.join("specs/9101-open/tasks.md"),
        "- [ ] T12 [bugfix] the walk, rust/guard/shared/records/src/tree/walk.rs\n- [ ] T14 a doc, docs/guards.md\n- [ ] T15 plain work naming no path\n",
    );
    let common = clone.join(".git");
    let b1 = clone.join(".worktrees/b1");
    l7r_base::builder_pool::write(&common, &[tree(&b1.to_string_lossy(), "9101", &["T15"])])
        .unwrap();
    // red on 0f4218b702's rule: T15's line names nothing, so T12 was offered beside its tree
    let crates = ["rust/guard/shared".to_owned()];
    l7r_base::builder_pool::set_crates(&common, &b1, &crates).unwrap();
    let all = names(&ranked(&clone, "").work);
    assert!(!all.contains(&"9101 T12".to_owned()), "{all:?}");
    assert!(all.contains(&"9101 T14".to_owned()), "{all:?}");
    // with no crates kept, the line is all there is again
    l7r_base::builder_pool::set_crates(&common, &b1, &[]).unwrap();
    let all = names(&ranked(&clone, "").work);
    assert!(all.contains(&"9101 T12".to_owned()), "{all:?}");
}

// GUARD_EDIT_OK: feature 477 T643 - a task whose hand-in its feature's open tooling fix would refuse is passed over
// 477 T643: a task of a feature whose round-arbiter tooling fix is open on origin/main is passed over, said with the fix - its
// hand-in's tick would be refused for it - while the task whose line cites the fix's trigger builds it and is offered; once a
// hand-in settles the fix on `staging`, where a handout is applied, the rest is offered again. WHY: on 2026-12-16 477's builders
// held the trees on tasks whose hand-ins ask:lane-551-dead-attempt refused, its own task 477 T625 given none.
#[test]
fn a_task_whose_hand_in_its_feature_s_open_tooling_fix_refuses_is_passed_over() {
    let (_dir, clone) = world("fix-wait", "");
    answered(&clone);
    let git = |args: &[&str]| {
        let ran = l7r_base::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&clone)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args),
        )
        .unwrap();
        assert!(ran.status.success(), "{args:?}");
    };
    put(
        &clone.join("specs/9102-fixed/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    put(
        &clone.join("specs/9102-fixed/tasks.md"),
        "- [ ] T1 plain work\n- [ ] T2 the round arbiter's fix (ask:x-stuck)\n",
    );
    let open =
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end the attempt\"}\n";
    put(&clone.join("specs/9102-fixed/arbiter.jsonl"), open);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "ruled"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let r = ranked(&clone, "");
    let all = names(&r.work);
    assert!(all.contains(&"9102 T2".to_owned()), "{all:?}");
    assert!(!all.contains(&"9102 T1".to_owned()), "{all:?}");
    let why = r
        .passed
        .iter()
        .find(|p| p.name == "9102 T1")
        .map(|p| p.why.clone());
    assert!(
        why.as_deref()
            .is_some_and(|w| w.contains("ask:x-stuck (open, not yet made)")),
        "{why:?}"
    );
    // `staging` holding the fix open too: T1 still waits
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let all = names(&ranked(&clone, "").work);
    assert!(!all.contains(&"9102 T1".to_owned()), "{all:?}");
    // T2's hand-in settled the fix on staging: T1's tick is refused no more there
    put(
        &clone.join("specs/9102-fixed/arbiter.jsonl"),
        &format!(
            "{open}{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"task\": \"9102 T2\"}}\n"
        ),
    );
    git(&["commit", "-qam", "handed in"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let all = names(&ranked(&clone, "").work);
    assert!(all.contains(&"9102 T1".to_owned()), "{all:?}");
}
