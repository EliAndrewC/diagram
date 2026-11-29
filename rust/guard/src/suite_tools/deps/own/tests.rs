//! The selection over a fixture tree: each kind of a hook's own source selects its suite, and a source no suite owns selects none.

use std::path::Path;

use super::{cli, select};

fn put(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const ROSTER: [&str; 5] = [
    "pool-idle-hooks.sh",
    "gate-hooks.sh",
    "entry-gate.sh",
    "l7r-gate.sh",
    "parts.sh",
];

fn tree(tag: &str) -> crate::shared::tempdir::TempDir {
    let root = crate::shared::tempdir::TempDir::new(&format!("guard-own-{tag}"));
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
            "\"$ROOT/scripts/gates/l7r-gate.sh\"\n",
        ),
        ("tests/hooks/test-l7r-gate.1.sh", "echo\n"),
        ("tests/hooks/test-l7r-gate.2.sh", "echo\n"),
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
    select(root, &changed, &roster())
}

#[test]
fn a_guards_module_its_shim_and_its_suite_select_it_alone() {
    let root = tree("module");
    for own in [
        "rust/guard/src/guards/pool_idle_hooks.rs",
        "rust/guard/src/guards/pool_idle_hooks/rules.rs",
        "rust/guard/shared/src/guards/pool_idle_hooks.rs",
        "rust/guard/src/guards/pool_idle_rule.txt",
        "tests/hooks/pool-idle-hooks.sh",
        "tests/hooks/test-pool-idle-hooks.sh",
        "tests/hooks/fixtures/idle.json",
    ] {
        assert_eq!(ask(&root, &[own]), ["pool-idle-hooks.sh"], "{own}");
    }
}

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
        ask(&root, &["tests/hooks/test-l7r-gate.2.sh"]),
        ["l7r-gate.sh"]
    );
    assert_eq!(ask(&root, &["tests/hooks/test-parts.1.sh"]), ["parts.sh"]);
    assert_eq!(
        ask(&root, &["tests/hooks/guard-cases.sh"]),
        ["gate-hooks.sh"]
    );
    // a roster hook another suite names selects only its own suite: the launcher is named by nearly every suite
    assert_eq!(ask(&root, &["scripts/gates/l7r-gate.sh"]), ["l7r-gate.sh"]);
}

#[test]
fn the_harness_selects_every_suite_and_a_stranger_none() {
    let root = tree("harness");
    assert_eq!(ask(&root, &["tests/hooks/hookrun.sh"]).len(), ROSTER.len());
    assert_eq!(
        ask(&root, &["tests/hooks/guard-shim.sh"]).len(),
        ROSTER.len()
    );
    for stranger in [
        "rust/gate/crates/lane/src/runner/check.rs",
        "rust/guard/src/guards.rs",
        "rust/guard/shared/src/tiers.rs",
        "Makefile",
        "specs/461-landing-lane/tasks.md",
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
    let said = cli(&root, &file, &roster());
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (0, "entry-gate.sh\nparts.sh\n")
    );
    let none = cli(&root, "/no/such/list", &roster());
    assert_eq!(none.code, 2);
    assert!(none.stderr.contains("/no/such/list"));
}

#[test]
fn a_python_hook_s_suite_selects_it() {
    let root = tree("python");
    let guards = vec!["record-lint.py".to_owned(), "parts.sh".to_owned()];
    let changed = vec!["tests/hooks/test-record-lint.sh".to_owned()];
    assert_eq!(select(&root, &changed, &guards), ["record-lint.py"]);
}
