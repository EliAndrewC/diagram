// The selection over a fixture tree: each kind of a hook's own source selects its suite, and a source no suite owns selects none.

use std::path::Path;

use super::super::Tree;
use super::{cli, module_dirs, select};

fn put(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const ROSTER: [&str; 5] = [
    "pool-idle-hooks.sh",
    "gate-hooks.sh",
    "entry-gate.sh",
    "karo-gate.sh",
    "parts.sh",
];

fn tree(tag: &str) -> karo_os::tempdir::TempDir {
    let root = karo_os::tempdir::TempDir::new(&format!("guard-own-{tag}"));
    for (file, text) in [
        (
            "tests/hooks/test-pool-idle-hooks.sh",
            "case \"$HERE/fixtures/idle.json\"\n",
        ),
        (
            "tests/hooks/test-gate-hooks.sh",
            ". \"$HERE/guard-cases.sh\"\n",
        ),
        (
            "tests/hooks/test-entry-gate.sh",
            "\"$ROOT/scripts/gates/karo-gate.sh\"\n",
        ),
        ("tests/hooks/test-karo-gate.1.sh", "echo\n"),
        ("tests/hooks/test-karo-gate.2.sh", "echo\n"),
        ("tests/hooks/test-parts.1.sh", "echo\n"),
        ("scripts/gates/entry-gate.sh", ". \"$X/lib/record.sh\"\n"),
    ] {
        put(&root, file, text);
    }
    root
}

fn roster() -> Vec<String> {
    ROSTER.iter().map(|g| (*g).to_owned()).collect()
}

fn ask(root: &Path, changed: &[&str]) -> Vec<String> {
    let changed: Vec<String> = changed.iter().map(|c| (*c).to_owned()).collect();
    select(&Tree::at(root), &changed, &roster())
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_guards_module_its_shim_and_its_suite_select_it_alone() {
    let root = tree("module");
    for own in [
        "rust/guard/src/guards/pool_idle_hooks.rs",
        "rust/guard/src/guards/pool_idle_hooks/rules.rs",
        "rust/guard/shared/hooks/src/guards/pool_idle_hooks.rs",
        "rust/guard/shared/queue/src/guards/pool_idle_hooks.rs",
        "rust/guard/src/guards/pool_idle_rule.txt",
        "rust/guard/run_state/src/guards/pool_idle_hooks.rs",
        "rust/guard/command_rules/src/guards/pool_idle_hooks.rs",
        "rust/guard/upkeep/src/guards/pool_idle_hooks/rules.rs",
        "rust/guard/builders/src/guards/pool_idle_hooks/rules.rs",
        "rust/guard/session/src/guards/pool_idle_hooks/rules.rs",
        "rust/guard/questions/src/guards/pool_idle_hooks.rs",
        "rust/guard/tree_rules/src/guards/pool_idle_hooks.rs",
        "tests/hooks/pool-idle-hooks.sh",
        "tests/hooks/test-pool-idle-hooks.sh",
        "tests/hooks/fixtures/idle.json",
    ] {
        assert_eq!(ask(&root, &[own]), ["pool-idle-hooks.sh"], "{own}");
    }
    let project = module_dirs().last().unwrap();
    let module = format!("{project}pool_idle_hooks.rs");
    assert_eq!(ask(&root, &[&module]), ["pool-idle-hooks.sh"]);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_script_its_shards_and_a_helper_it_names_select_it() {
    let root = tree("script");
    assert_eq!(
        ask(&root, &["scripts/gates/entry-gate.sh"]),
        ["entry-gate.sh"]
    );
    assert_eq!(
        ask(&root, &["scripts/gates/lib/record.sh"]),
        ["entry-gate.sh"]
    );
    assert_eq!(
        ask(&root, &["tests/hooks/test-karo-gate.2.sh"]),
        ["karo-gate.sh"]
    );
    assert_eq!(ask(&root, &["tests/hooks/test-parts.1.sh"]), ["parts.sh"]);
    assert_eq!(
        ask(&root, &["tests/hooks/guard-cases.sh"]),
        ["gate-hooks.sh"]
    );
    // a roster hook another suite names selects only its own suite: the launcher is named by nearly every suite
    assert_eq!(
        ask(&root, &["scripts/gates/karo-gate.sh"]),
        ["karo-gate.sh"]
    );
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn the_harness_selects_every_suite_and_a_stranger_none() {
    let root = tree("harness");
    assert_eq!(ask(&root, &["tests/hooks/hookrun.sh"]).len(), ROSTER.len());
    assert_eq!(
        ask(&root, &["tests/hooks/guard-shim.sh"]).len(),
        ROSTER.len()
    );
    for stranger in [
        "rust/gate/crates/lane_runner/src/runner/check.rs",
        "rust/guard/src/guards.rs",
        "rust/guard/shared/lane/src/tiers.rs",
        "Makefile",
        "specs/open/features/461-landing-lane/tasks.md",
        "tests/hooks/test-unknown-hooks.sh",
        "tests/hooks/test-parts.x.sh",
        "rust/guard/src/guards/",
    ] {
        assert!(ask(&root, &[stranger]).is_empty(), "{stranger}");
    }
    // gate_write_hooks.rs selects gate-hooks too: an over-run, the safe side
    assert_eq!(
        ask(&root, &["rust/guard/src/guards/gate_hooks.rs"]),
        ["gate-hooks.sh"]
    );
    assert_eq!(
        ask(&root, &["rust/guard/src/guards/gate_write_hooks.rs"]),
        ["gate-hooks.sh"]
    );
}

#[test]
fn the_command_line_reads_the_paths_from_a_file() {
    let root = tree("cli");
    put(
        &root,
        "changed",
        "tests/hooks/test-parts.1.sh\n\nscripts/gates/entry-gate.sh\n",
    );
    let file = root.join("changed").to_string_lossy().into_owned();
    let said = cli(&Tree::at(&root), &file, &roster());
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (0, "entry-gate.sh\nparts.sh\n")
    );
    let none = cli(&Tree::at(&root), "/no/such/list", &roster());
    assert_eq!(none.code, 2);
    assert!(none.stderr.contains("/no/such/list"));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_python_hook_s_suite_selects_it() {
    let root = tree("python");
    let guards = vec!["record-lint.py".to_owned(), "parts.sh".to_owned()];
    let changed = vec!["tests/hooks/test-record-lint.sh".to_owned()];
    assert_eq!(
        select(&Tree::at(&root), &changed, &guards),
        ["record-lint.py"]
    );
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_change_to_a_source_the_suites_key_holds_selects_it() {
    // the tier writes the hooks stamp only where no suite whose key moved went unrun, so a suite is selected by every shell source its
    // key holds - a helper reached through another helper, and for sync-with-main.sh (held to scripts/ and the Makefile, which its suite
    // copies into its fixtures) any scripts/ file, but not another suite's
    let root = tree("key");
    put(
        &root,
        "scripts/gates/lib/record.sh",
        ". \"$X/lib/deeper.sh\"\n",
    );
    put(&root, "scripts/gates/lib/deeper.sh", "echo\n");
    put(&root, "scripts/sync-with-main.sh", "echo\n");
    put(&root, "tests/hooks/test-sync-with-main.sh", "echo\n");
    put(&root, "scripts/land-tooling.sh", "echo\n");
    put(&root, "Makefile", "land:\n");
    let guards: Vec<String> = ["entry-gate.sh", "sync-with-main.sh", "parts.sh"]
        .map(str::to_owned)
        .to_vec();
    let pick = |changed: &[&str]| {
        select(
            &Tree::at(&root),
            &changed.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>(),
            &guards,
        )
    };
    assert_eq!(
        pick(&["scripts/gates/lib/deeper.sh"]),
        ["entry-gate.sh", "sync-with-main.sh"]
    );
    assert_eq!(pick(&["scripts/land-tooling.sh"]), ["sync-with-main.sh"]);
    assert_eq!(pick(&["Makefile"]), ["sync-with-main.sh"]);
    assert!(pick(&["tests/hooks/test-parts.1.sh"]) == ["parts.sh"]);
    assert!(pick(&["tests/hooks/test-entry-gate.sh"]) == ["entry-gate.sh"]);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_shared_module_selects_the_guards_whose_modules_read_it() {
    // a shared module counts as the own source of every guard whose module reads it directly; a reader through another shared module is
    // left to the crates' own tests (the closure would select nearly every guard)
    let root = tree("shared");
    for (file, text) in [
        (
            "rust/guard/src/guards/pool_idle_hooks.rs",
            "use karo_tree_walk::tree::program::{bound_literals};\n",
        ),
        (
            "rust/guard/src/guards/gate_hooks/run.rs",
            "use karo_text::env;\nuse karo_os::spawn;\nuse karo_check_rounds::checks::rounds;\nuse karo_event_log::agents;\n",
        ),
        (
            "rust/guard/shared/queue/src/guards/parts.rs",
            "let p = crate::handout::root();\n",
        ),
        (
            "rust/guard/src/guards/entry_gate.rs",
            "// karo_tree_walk::tree, a mention in a comment\nuse karo_lane::tiers;\n",
        ),
        (
            "rust/guard/shared/tree_walk/src/tree.rs",
            "pub mod program;\n",
        ),
        (
            "rust/guard/shared/tree_walk/src/tree/program.rs",
            "use crate::spelled::words;\n",
        ),
        ("rust/guard/shared/text/src/spelled.rs", "use super::x;\n"),
        (
            "rust/guard/shared/queue/src/handout.rs",
            "pub fn root() {}\n",
        ),
        (
            "rust/guard/src/guards/pool_idle_hooks/tests.rs",
            "use karo_base::usage;\n",
        ),
        // a file of a guard's directory that is no Rust is not read
        (
            "rust/guard/src/guards/pool_idle_hooks/notes.md",
            "use karo_text::spelled;\n",
        ),
    ] {
        put(&root, file, text);
    }
    assert_eq!(
        ask(&root, &["rust/guard/shared/tree_walk/src/tree/program.rs"]),
        ["pool-idle-hooks.sh"]
    );
    assert_eq!(
        ask(&root, &["rust/guard/shared/os/src/spawn/run.rs"]),
        ["gate-hooks.sh"]
    );
    // a reader through `karo_check_rounds` and one through `karo_event_log` select too
    for split in [
        "rust/guard/shared/check_rounds/src/checks/rounds.rs",
        "rust/guard/shared/event_log/src/agents.rs",
    ] {
        assert_eq!(ask(&root, &[split]), ["gate-hooks.sh"], "{split}");
    }
    // a guard of one of the shared crates reads its own crate's module as crate::
    assert_eq!(
        ask(&root, &["rust/guard/shared/queue/src/handout.rs"]),
        ["parts.sh"]
    );
    assert_eq!(
        ask(&root, &["rust/guard/shared/lane/src/tiers.rs"]),
        ["entry-gate.sh"]
    );
    // a module's own tests, the crate's root, a module reached only through another, and a read in a guard's tests select none
    for stranger in [
        "rust/guard/shared/text/src/spelled.rs",
        "rust/guard/shared/tree_walk/src/tree/tests.rs",
        "rust/guard/shared/tree_walk/src/tree/tests/commands.rs",
        "rust/guard/shared/base/src/lib.rs",
        "rust/guard/shared/base/src/usage.rs",
    ] {
        assert!(ask(&root, &[stranger]).is_empty(), "{stranger}");
    }
}
