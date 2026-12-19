// No tool lands recording none of its runs; `tests/hooks/test-check-tool-signals.sh` is the end-to-end suite.

use std::path::Path;

use super::cli;
use crate::checks::scratch;

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn clean() -> l7r_shared::tempdir::TempDir {
    let r = scratch("signals");
    put(&r, ".claude/settings.json", "{\"hooks\":{\"PreToolUse\":[{\"hooks\":[{\"command\":\"scripts/hooks/foo-hooks.sh pretool\"}]}]}}\n");
    put(&r, "Makefile", "done: lint\nlint:\n\t@python3 scripts/tools/lint.py\nquick:\n\t@true\ntick:\n\t@$(MAKE) sub\nsub:\n\t@true\n");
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
        "scripts/tool-registry.json",
        "{\"tools\":{\"gatey\":{\"kind\":\"check\",\"what\":\"x\"}}}\n",
    );
    r
}

fn ask(root: &Path) -> super::Outcome {
    cli(&[], root)
}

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
        .contains("records `stray`, which scripts/tool-registry.json lacks"));
    let r = clean();
    put(
        &r,
        "rust/gate/src/x.rs",
        "// usage_log\nconst USAGE_LOG_TOOL: &str = \"compiled\";\n",
    );
    assert!(ask(&r).stderr.contains("records `compiled`"));
    let r = clean();
    put(
        &r,
        "scripts/tool-registry.json",
        "{\"tools\":{\"gatey\":{},\"ghost\":{}}}\n",
    );
    assert!(ask(&r)
        .stderr
        .contains("`ghost` is registered but no code records it"));
    let elsewhere = clean();
    let arg = vec!["--root".to_owned(), elsewhere.display().to_string()];
    assert_eq!(cli(&arg, Path::new("/nonexistent")).code, 0);
}

#[test]
fn an_inventory_it_cannot_read_fails_the_check_as_the_python_import_failed_it() {
    // feature 449 T120: `check-tool-signals.py` read the inventory through `tool_yield`, which raised on these
    for (rel, text) in [
        (".claude/settings.json", "not json"),
        ("Makefile", ""),
        ("scripts/tool-registry.json", "[1]"),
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

#[test]
fn a_run_recorded_through_the_gates_command_counts_and_names_its_tool() {
    // feature 449 T129: `usage_log.py` left, and a check records by `l7r-gate log usage`
    let r = clean();
    put(
        &r,
        "scripts/gates/gatey.py",
        "# `l7r-gate log usage`\nsubprocess.run([gate, \"log\", \"usage\", \"--tool\", \"gatey\", \"--kind\", \"check\"])\n",
    );
    assert_eq!(ask(&r).code, 0);
    put(
        &r,
        "scripts/tools/s.sh",
        "\"$G/l7r-gate.sh\" log usage --tool shelly --kind step --outcome changed\n",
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
    // 489 T99: nor does a file of its `tests/` directory, as check-3196 read `attribute/tests/located.rs`
    put(
        &r,
        "rust/gate/src/x/tests/located.rs",
        "const SAID: &str = \"`l7r-gate.sh log usage --tool quoted`\";\n",
    );
    assert_eq!(ask(&r).code, 0);
}

#[test]
fn another_programs_tool_flag_is_no_usage_log_call() {
    // 472 T21: the Makefile's `callgrind:` help names `valgrind --tool=callgrind`, which records nothing; a `--tool` counts only
    // on a `log usage` line
    let r = clean();
    put(
        &r,
        "Makefile",
        "done: lint\nlint:\n\t@python3 scripts/tools/lint.py\nquick:\n\t@true\ntick:\n\t@$(MAKE) sub\nsub:\n\t@true\n\
         idle:\n\t@\"$G/l7r-gate.sh\" log usage --tool gatey --kind target --outcome passed\n\
         callgrind: ## a gate tool under valgrind --tool=callgrind\n\t@true\n",
    );
    let got = ask(&r);
    assert_eq!(got.code, 0, "{}", got.stderr);
}
