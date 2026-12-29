// A task is checked against EVERY held tree by the paths its box line names, so that no two tasks edit one crate in parallel.

use super::*;
use crate::builder_queue::policy::awaits::{awaits, Awaits};
use crate::builder_queue::policy::held::{named, named_in, Crates};

const FAITHFUL: &str = "## Review history\n\n- 2026-12-01, round 1: FAITHFUL.\n";

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn an_unlisted_task_whose_paths_a_held_tree_touches_is_held_back() {
    let (_dir, clone) = world("held", "");
    answered(&clone);
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), "- [ ] T12 [bugfix] [touches: rust/guard/shared/records/src/tree/walk.rs] the walk\n- [ ] T13 [bugfix] [touches: rust/guard/shared/records/src/tree*] the shell walk\n- [ ] T14 [bugfix] [touches: docs/guards.md] a doc\n- [ ] T15 plain work naming no path\n- [ ] T16 [touches: rust/gate/crates/task/src/builder_tree.rs] the brief's tree\n- [ ] T17 [touches: rust/guard/shared2/src/x.rs] a sibling crate\n");
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/462-efficiency-backlog"), "- [ ] T533 [touches: rust/gate/crates/task/src/a.rs] a command\n- [ ] T301 [touches: rust/guard/shared/] the shared crates\n");
    let at = |b: &str| {
        clone
            .join(".worktrees")
            .join(b)
            .to_string_lossy()
            .into_owned()
    };
    karo_text::builder_pool::write(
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
    // T13 shares the crate rust/guard/shared/records with T12's tree, T16 the crate rust/gate/crates/task with T533's
    // tree
    for gone in ["9101 T13", "9101 T16", "9101 T12"] {
        assert!(!all.contains(&gone.to_owned()), "{gone}: {all:?}");
    }
    // a doc, a line naming no path and a crate that only begins with the same letters overlap nothing
    for kept in ["9101 T14", "9101 T15", "9101 T17"] {
        assert!(all.contains(&kept.to_owned()), "{kept}: {all:?}");
    }
    // 462 T301 names the folder that holds T12's crate
    assert!(!all.contains(&"462 T301".to_owned()), "{all:?}");
    // each held back is said, with the tree it overlaps
    let why = |n: &str| r.passed.iter().find(|p| p.name == n).map(|p| p.why.clone());
    assert_eq!(
        why("9101 T13").as_deref(),
        // the path comes from the task's own line, so the reason says how to free a path named only as evidence
        Some("overlaps 9101 T12's held tree at rust/guard/shared/records, a path its line names (there as evidence, not a file to edit: rewording the line to name no held path frees it)")
    );
    assert_eq!(
        why("462 T301").as_deref(),
        Some("overlaps 9101 T12's held tree at rust/guard/shared, a path its line names (there as evidence, not a file to edit: rewording the line to name no held path frees it)")
    );
    // and read back to the task that holds it
    for n in ["9101 T13", "462 T301"] {
        let on = awaits("9101", &why(n).unwrap());
        assert_eq!(on, Awaits::Tasks(vec!["9101 T12".to_owned()]), "{n}");
    }
    assert!(
        why("9101 T14").is_none() && why("9101 T12").is_none(),
        "{:?}",
        r.passed
    );
    // T12's tree released: T13 and T301 are offered again
    karo_text::builder_pool::write(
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

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_line_s_paths_are_its_crates_and_its_other_repository_paths() {
    karo_project::testkit::shop();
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
        named("- [ ] T2 the types (ledgers/buildings/types.json)"),
        ["ledgers/buildings/types.json"]
    );
    // a setting by either of its folder's names is one path
    assert_eq!(
        named("- [ ] T7 .settings/knobs.json/ and docs/settings/knobs.json"),
        [".settings/knobs.json"]
    );
    // a dated measurement is cited, never edited; any other record is a file as the rest are
    assert_eq!(
        named("- [ ] T3 docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-21/test-census/tests.tsv, .tooling/logs/guard-messages.tsv and F451/measurements/2026-12-21/x.md and specs/open/features/451-x/measurements/2026-12-21/x.md"),
        [".tooling/logs/guard-messages.tsv"]
    );
    // a hidden folder keeps the dot its name opens with, whatever quotes it; an ellipsis before a path is no part of it
    assert_eq!(
        named("- [ ] T3 (`.claude/agents/builder.md`), .tooling/affects.json's rows and ...docs/guards.md."),
        [
            ".claude/agents/builder.md",
            ".tooling/affects.json",
            "docs/guards.md"
        ]
    );
    // a possessive and a line number are no part of a path
    assert_eq!(
        named("- [ ] T4 docs/process/container.md's rule, `docs/process/performance-checklist.md`'s table, tests/gate/test_map_vocabulary.py:44 and scripts/gates/codeid.py\u{2019}s"),
        [
            "docs/process/container.md",
            "docs/process/performance-checklist.md",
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

// A line's bracketed labels name no path: two lines of the kind `docs/tooling` would otherwise overlap at `docs/tooling`.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_line_s_bracketed_labels_name_no_path() {
    for labels in [
        "[kind: docs/tooling]",
        "[bugfix] [kind: docs/map] [procedure: docs/x]",
        "(moved from 477 T241) [benefit: 40 min/day, F491/measurements/2026-12-16/test-speed/]",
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

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn two_tasks_of_one_kind_that_share_no_path_do_not_overlap() {
    let (_dir, clone) = world("held-kind", "");
    answered(&clone);
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), "- [ ] T12 [kind: docs/tooling] [touches: docs/a.md] a guide\n- [ ] T34 [kind: docs/tooling] [touches: docs/b.md] another\n- [ ] T35 [kind: docs/tooling] [touches: docs/a.md] the first again\n");
    let b1 = clone.join(".worktrees/b1").to_string_lossy().into_owned();
    karo_text::builder_pool::write(&clone.join(".git"), &[tree(&b1, "9101", &["T12"])]).unwrap();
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
        "[package]\nname = \"karo_shared\"\n\n[dependencies]\nname = \"not this\"\n",
    );
    for f in ["tree.rs", "tree/quoted.rs", "tree/bind.rs", "lib.rs"] {
        put(&clone.join("rust/guard/shared/src").join(f), "");
    }
    put(
        &clone.join("rust/gate/crates/task/Cargo.toml"),
        "[package]\nname = \"karo-gate-task\"\n",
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

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_line_s_rust_names_are_the_crates_they_name() {
    karo_project::testkit::shop();
    let (_dir, clone) = crates_world("names");
    let crates = Crates::read(&clone);
    let shared = ["rust/guard/shared"];
    let both = ["rust/gate/crates/task", "rust/guard/shared"];
    // a module path, a relative file, a bare file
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
        named_in(
            "- [ ] T1 crate::gate_task::x and karo_shared::tree",
            &crates
        ),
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

// An old line's `shared::<module>` names the piece of the split shared crate that holds the module. `lane` is the directory name of
// both a shared piece and a gate crate.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn an_old_line_s_shared_module_is_the_piece_that_holds_it() {
    let dir = TempDir::new("held-pieces");
    let clone = dir.join("c");
    for (at, name, files) in [
        (
            "guard/shared/records",
            "karo_records",
            &["tree.rs", "tree/quoted.rs"][..],
        ),
        (
            "guard/shared/lane",
            "karo_lane",
            &["tiers.rs", "lane_log.rs"][..],
        ),
        (
            "guard/shared/set_down",
            "karo_set_down",
            &["guards/set_down_hooks.rs"][..],
        ),
        (
            "gate/crates/lane",
            "karo_gate_lane",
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
        ("karo_shared::tree::quoted", "rust/guard/shared/records"),
        ("crate::shared::tiers", "rust/guard/shared/lane"),
        (
            "shared::guards::set_down_hooks",
            "rust/guard/shared/set_down",
        ),
        ("karo_lane::lane_log", "rust/guard/shared/lane"),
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

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn an_unlisted_task_naming_its_crate_by_a_rust_name_is_held_back() {
    let (_dir, clone) = world("held-rust", "");
    answered(&clone);
    let (_crates, built) = crates_world("ranked");
    std::fs::rename(built.join("rust"), clone.join("rust")).unwrap();
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), "- [ ] T14 [touches: shared::tree] the walk reads the `<` and `>` of a test\n- [ ] T37 [touches: tree/quoted.rs] the nesting quote scan\n- [ ] T15 plain work naming no path\n");
    let at = |b: &str| {
        clone
            .join(".worktrees")
            .join(b)
            .to_string_lossy()
            .into_owned()
    };
    karo_text::builder_pool::write(&clone.join(".git"), &[tree(&at("b1"), "9101", &["T14"])])
        .unwrap();
    let all = names(&ranked(&clone, "").work);
    // neither task's `touches` names a repository path: only the crate behind their Rust names shows that T37 clashes with T14's tree
    assert!(!all.contains(&"9101 T37".to_owned()), "{all:?}");
    assert!(all.contains(&"9101 T15".to_owned()), "{all:?}");
}

// A held tree whose task lines name no path and no Rust name the crates resolve is read by the crates its brief named (`make
// builder-brief CRATE=`, kept on its registry entry), so work on those crates is held back.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_held_tree_whose_line_names_nothing_is_read_by_its_brief_s_crates() {
    let (_dir, clone) = world("held-brief", "");
    answered(&clone);
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), "- [ ] T12 [bugfix] [touches: rust/guard/shared/records/src/tree/walk.rs] the walk\n- [ ] T14 [touches: docs/guards.md] a doc\n- [ ] T15 plain work naming no path\n");
    let common = clone.join(".git");
    let b1 = clone.join(".worktrees/b1");
    karo_text::builder_pool::write(&common, &[tree(&b1.to_string_lossy(), "9101", &["T15"])])
        .unwrap();
    // T15's line names nothing: only its brief's crates show that T12 clashes with its tree
    let crates = ["rust/guard/shared".to_owned()];
    karo_text::builder_pool::set_crates(&common, &b1, &crates).unwrap();
    let all = names(&ranked(&clone, "").work);
    assert!(!all.contains(&"9101 T12".to_owned()), "{all:?}");
    assert!(all.contains(&"9101 T14".to_owned()), "{all:?}");
    // with no crates kept, the line is all there is
    karo_text::builder_pool::set_crates(&common, &b1, &[]).unwrap();
    let all = names(&ranked(&clone, "").work);
    assert!(all.contains(&"9101 T12".to_owned()), "{all:?}");
}

// A `[blocking]` or `[detection]` task must not be left out of every offer because its line and a held tree's each cite a file of
// the same crate, which neither edits. Here both cite the checks crate.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn an_unlisted_blocking_or_detection_task_is_never_held_back_by_a_path_its_line_cites() {
    let (_dir, clone) = world("held-blocking", "");
    answered(&clone);
    for f in [
        "checks/Cargo.toml",
        "checks/src/checks/documents/regex_scans.rs",
        "checks/src/checks/documents/item_labels.rs",
        "measure_lane/Cargo.toml",
    ] {
        put(&clone.join("rust/gate/crates").join(f), "");
    }
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    let cites = "[touches: rust/gate/crates/measure_lane/src/measure/slot_tell/contents.rs, rust/gate/crates/checks/src/checks/documents/regex_scans.rs] a scan";
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), &format!("- [ ] T24 [touches: rust/gate/crates/checks/src/checks/documents/item_labels.rs] slow tests\n- [ ] T49 [blocking] {cites}\n- [ ] T50 [detection] {cites}\n- [ ] T51 [bugfix] {cites}\n"));
    let at = clone.join(".worktrees/b2").to_string_lossy().into_owned();
    karo_text::builder_pool::write(&clone.join(".git"), &[tree(&at, "9101", &["T24"])]).unwrap();
    let r = ranked(&clone, "");
    let all = names(&r.work);
    for kept in ["9101 T49", "9101 T50"] {
        assert!(all.contains(&kept.to_owned()), "{kept}: {all:?}");
    }
    // a task of no such class is held back
    let why = |n: &str| {
        r.passed
            .iter()
            .find(|p| p.name == n)
            .map(|p| p.why.as_str())
    };
    let said = why("9101 T51").unwrap_or_default();
    assert!(
        said.starts_with("overlaps 9101 T24's held tree at rust/gate/crates/checks"),
        "{said}"
    );
}

// A task that is a file of its own is held to what it says it touches, never to a path its prose gives as an example.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_task_file_s_touches_are_its_paths_and_its_prose_names_none() {
    let line = |touches: &str| {
        format!("- [ ] T12 [bugfix] [touches: {touches}] as in rust/gate/crates/plan/src/x.rs")
    };
    let paths = named(&line("rust/guard/shared/records/src/a.rs, docs/guards.md"));
    assert_eq!(paths, ["rust/guard/shared/records", "docs/guards.md"]);
    assert!(named(&line("none")).is_empty());
    // a feature's file by its number, in what it touches and in a line's prose
    assert_eq!(named(&line("F498/plan.md")), ["F498/plan.md"]);
    assert_eq!(
        named("- [ ] T1 `F498/plan.md:4` and F498.T2"),
        ["F498/plan.md"]
    );
}

// The page of the procedure a task is tagged with is followed, not edited: close-outs run beside each other. Another procedure's page,
// or the page in the line of a task not tagged with it, is still a file.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_task_s_own_procedure_page_names_no_file() {
    let says = "the close-out of 526 T48, by docs/process/procedures/close-out.md, and docs/a.md";
    let of = |tag: &str| named(&format!("- [ ] T1 [kind: docs/tooling] {tag}{says}"));
    assert_eq!(of("[procedure: close-out] "), ["docs/a.md"]);
    let both = ["docs/process/procedures/close-out.md", "docs/a.md"];
    assert_eq!(of("[procedure: verdict-apply] "), both);
    assert_eq!(of(""), both);
}

// A clone where 9101 T12's tree works in a crate under `folder`, a folder of crates that is a crate itself as `rust/gate` and
// `rust/guard` are; the names of the work offered beside it.
fn offered_beside(folder: &str) -> Vec<String> {
    let (_dir, clone) = world("held-folder", "");
    answered(&clone);
    for at in [folder.to_owned(), format!("{folder}/deep/inner")] {
        put(&clone.join(at).join("Cargo.toml"), "");
    }
    put(
        &clone.join("specs/open/features/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/9101-open"), &format!("- [ ] T12 [touches: {folder}/deep/inner/src/a.rs] the work\n- [ ] T13 no other caller (git grep over {folder})\n- [ ] T14 [touches: {folder}/src/main.rs] the leaf\n- [ ] T15 [touches: {folder}/deep/inner/src/b.rs] the same crate\n- [ ] T16 [touches: {folder}] a search\n"));
    let b1 = clone.join(".worktrees/b1").to_string_lossy().into_owned();
    karo_text::builder_pool::write(&clone.join(".git"), &[tree(&b1, "9101", &["T12"])]).unwrap();
    names(&ranked(&clone, "").work)
}

// Catches a task held behind every tree under `rust/gate` because its line says a search ran there.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_search_over_rust_gate_holds_no_task_behind_a_tree_under_it() {
    let all = offered_beside("rust/gate");
    for kept in ["9101 T13", "9101 T14", "9101 T16"] {
        assert!(all.contains(&kept.to_owned()), "{kept}: {all:?}");
    }
    assert!(!all.contains(&"9101 T15".to_owned()), "{all:?}");
}

// The same of `rust/guard`.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_search_over_rust_guard_holds_no_task_behind_a_tree_under_it() {
    let all = offered_beside("rust/guard");
    for kept in ["9101 T13", "9101 T14", "9101 T16"] {
        assert!(all.contains(&kept.to_owned()), "{kept}: {all:?}");
    }
    assert!(!all.contains(&"9101 T15".to_owned()), "{all:?}");
}

// A folder of crates that is no crate names nothing either, and a crate that holds others still meets itself: by its files and by its
// Rust name.
// Asserts POOL_TREES_KEPT_BUSY.overlap_by_crate.
#[test]
fn a_crate_that_holds_others_is_its_own_src_alone() {
    let dir = TempDir::new("held-alone");
    let clone = dir.join("c");
    for (at, name) in [
        ("rust/guard", "karo_guard"),
        ("rust/guard/shared/queue", "karo_queue"),
    ] {
        let toml = format!("[package]\nname = \"{name}\"\n");
        put(&clone.join(at).join("Cargo.toml"), &toml);
    }
    let crates = Crates::read(&clone);
    assert!(named_in("- [ ] T1 rust/guard/shared/ and rust/guard", &crates).is_empty());
    let own = ["rust/guard/src"];
    assert_eq!(named_in("- [ ] T2 rust/guard/tests/a.rs", &crates), own);
    assert_eq!(named_in("- [ ] T3 karo_guard::main", &crates), own);
    // a crate that holds none, named bare, is still the crate
    let leaf = ["rust/guard/shared/queue"];
    assert_eq!(named_in("- [ ] T4 rust/guard/shared/queue", &crates), leaf);
}
