// No tool lands recording none of its runs; `tests/hooks/test-check-tool-signals.sh` is the end-to-end suite.

use std::path::Path;

use super::cli;
use crate::checks::scratch;

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn clean() -> karo_os::tempdir::TempDir {
    let r = scratch("signals");
    put(&r, ".claude/settings.json", "{\"hooks\":{\"PreToolUse\":[{\"hooks\":[{\"command\":\"scripts/hooks/foo-hooks.sh pretool\"}]}]}}\n");
    // the targets stand in a file the Makefile includes (S1813)
    put(&r, "Makefile", "include $(MAKE_PARTS)x.mk\n");
    put(&r, "scripts/make/x.mk", "done: lint\nlint:\n\t@python3 scripts/tools/lint.py\nquick:\n\t@true\ntick:\n\t@$(MAKE) sub\nsub:\n\t@true\n");
    put(
        &r,
        "scripts/hooks/foo-hooks.sh",
        "guard_log foo blocked x\n",
    );
    put(
        &r,
        "scripts/gates/gatey.py",
        "import usage_log\nif __name__ == \"__main__\":\n    usage_log.exited(\"gatey\", 0)\n",
    );
    put(&r, "scripts/gates/plain.txt", "not a check\n");
    put(&r, "scripts/tools/lint.py", "# TOOL_RECORD: its run\n");
    put(
        &r,
        "rust/gate/crates/checks/tool-registry.json",
        "{\"tools\":{\"gatey\":{\"kind\":\"check\",\"what\":\"x\"}}}\n",
    );
    r
}

fn ask(root: &Path) -> super::Outcome {
    cli(&[], root)
}

// Asserts CHECK_PROVEN_TO_FIRE.accepts_something.
#[test]
fn a_clean_repository_passes_and_a_silent_tool_is_named_with_its_fix() {
    let r = clean();
    assert_eq!(ask(&r).code, 0);
    put(&r, "scripts/hooks/foo-hooks.sh", "exit 0\n");
    let got = ask(&r);
    assert!(
        got.code == 1
            && got
                .stderr
                .contains("scripts/hooks/foo-hooks.sh: records none of its runs")
            && got.stderr.contains("TOOL_RECORD")
    );
    let r = clean();
    put(&r, "scripts/tools/lint.py", "print(1)\n");
    assert!(ask(&r)
        .stderr
        .contains("scripts/tools/lint.py: records none"));
    let r = clean();
    put(&r, "scripts/tools/other.py", "print(1)\n");
    assert_eq!(ask(&r).code, 0);
}

// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
#[test]
fn a_call_the_registry_lacks_and_an_entry_nothing_records_are_refused() {
    let r = clean();
    put(
        &r,
        "scripts/tools/step.py",
        "import usage_log\nusage_log.record(root, \"stray\", \"step\", \"changed\")\n",
    );
    assert!(ask(&r)
        .stderr
        .contains("records `stray`, which rust/gate/crates/checks/tool-registry.json lacks"));
    let r = clean();
    put(
        &r,
        "rust/gate/src/x.rs",
        "// usage_log\nconst USAGE_LOG_TOOL: &str = \"compiled\";\n",
    );
    assert!(ask(&r).stderr.contains("records `compiled`"));
    // the constant alone is a record: a file that never says `usage_log` is read too (S2186)
    let r = clean();
    put(
        &r,
        "rust/gate/src/x.rs",
        "const USAGE_LOG_TOOL: &str = \"bare\";\n",
    );
    assert!(ask(&r).stderr.contains("records `bare`"));
    // so is one in any directory of `rust/`, the compiler's output left out
    let r = clean();
    let names = "const USAGE_LOG_TOOL: &str = \"anywhere\";\n";
    put(&r, "rust/target/debug/x.rs", names);
    assert_eq!(ask(&r).code, 0);
    put(&r, "rust/new/src/x.rs", names);
    assert!(ask(&r).stderr.contains("records `anywhere`"));
    let r = clean();
    put(
        &r,
        "rust/gate/crates/checks/tool-registry.json",
        "{\"tools\":{\"gatey\":{},\"ghost\":{}}}\n",
    );
    assert!(ask(&r)
        .stderr
        .contains("`ghost` is registered but no code records it"));
    // a check the project lists is recorded by its name there
    let r = clean();
    put(&r, ".settings/project/checks.toml", "own = \"echo\"\n");
    assert!(ask(&r).stderr.contains("checks.toml: records `check-own`"));
    put(&r, ".settings/project/checks.toml", "own = 3\n");
    assert!(ask(&r).stderr.contains("cannot be read"));
    let elsewhere = clean();
    let arg = vec!["--root".to_owned(), elsewhere.display().to_string()];
    assert_eq!(cli(&arg, Path::new("/nonexistent")).code, 0);
}

// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
#[test]
fn a_clean_run_says_how_much_it_judged_and_a_run_that_judged_nothing_is_refused() {
    let r = clean();
    let said = ask(&r).stdout;
    assert!(said.contains("3 tool file(s)") && said.contains("the 1 name(s) recorded"));
    // no gate script, no hook wired, no script an entry target names, and an empty registry: nothing is wrong, and nothing was read
    let r = scratch("signals-none");
    put(&r, ".claude/settings.json", "{}\n");
    put(&r, "Makefile", "done:\n\t@true\n");
    let got = ask(&r);
    assert_eq!(got.code, 1);
    assert!(got
        .stderr
        .contains("judged 0 tool file(s) and 0 recorded name(s)"));
}

// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
#[test]
fn an_inventory_it_cannot_read_fails_the_check_as_the_python_import_failed_it() {
    // each of these files is one the inventory is read from
    for (rel, text) in [
        (".claude/settings.json", "not json"),
        ("Makefile", ""),
        ("rust/gate/crates/checks/tool-registry.json", "[1]"),
    ] {
        let r = clean();
        if text.is_empty() {
            std::fs::remove_file(r.join(rel)).unwrap();
        } else {
            put(&r, rel, text);
        }
        let got = ask(&r);
        assert!(got.code == 1 && got.stderr.starts_with("check-tool-signals: "));
    }
}

// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
#[test]
fn a_run_recorded_through_the_gates_command_counts_and_names_its_tool() {
    // a check records by `karo-gate log usage`, in whatever language calls it
    let r = clean();
    put(
        &r,
        "scripts/gates/gatey.py",
        "# `karo-gate log usage`\nsubprocess.run([gate, \"log\", \"usage\", \"--tool\", \"gatey\", \"--kind\", \"check\"])\n",
    );
    assert_eq!(ask(&r).code, 0);
    put(
        &r,
        "scripts/tools/s.sh",
        "\"$G/karo-gate.sh\" log usage --tool shelly --kind step --outcome changed\n",
    );
    assert!(ask(&r).stderr.contains("records `shelly`"));
    // a Rust test module's fixtures record nothing
    let r = clean();
    put(
        &r,
        "rust/gate/src/x/tests.rs",
        "// usage_log\nconst USAGE_LOG_TOOL: &str = \"fixture\";\n",
    );
    assert_eq!(ask(&r).code, 0);
    // nor does a file of its `tests/` directory, where a quoted log can name a tool
    put(
        &r,
        "rust/gate/src/x/tests/located.rs",
        "const SAID: &str = \"`karo-gate.sh log usage --tool quoted`\";\n",
    );
    assert_eq!(ask(&r).code, 0);
}

// Asserts CHECK_PROVEN_TO_FIRE.accepts_something.
#[test]
fn another_programs_tool_flag_is_no_usage_log_call() {
    // the Makefile's `callgrind:` help names `valgrind --tool=callgrind`, which records nothing; a bare `--tool` counts only on a line
    // that names the usage log
    let r = clean();
    put(
        &r,
        "Makefile",
        "done: lint\nlint:\n\t@python3 scripts/tools/lint.py\nquick:\n\t@true\ntick:\n\t@$(MAKE) sub\nsub:\n\t@true\n\
         idle:\n\t@\"$G/karo-gate.sh\" log usage --tool gatey --kind target --outcome passed\n\
         callgrind: ## a gate tool under valgrind --tool=callgrind\n\t@true\n",
    );
    let got = ask(&r);
    assert_eq!(got.code, 0, "{}", got.stderr);
    // nor is a `"--tool"` pair in a file that never names the usage log
    put(
        &r,
        "rust/gate/src/v.rs",
        "run([\"valgrind\", \"--tool\", \"massif\"]);\n",
    );
    assert_eq!(ask(&r).code, 0);
}
