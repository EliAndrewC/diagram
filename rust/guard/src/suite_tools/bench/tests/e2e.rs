// A baseline on real programs: the bench asks the tree's `tool-source.sh` for develop's kept guard of a ref and runs what it names.

use std::path::Path;

use serde_json::json;

use super::{answer, base, strings, stub};
use karo_os::log::quiet;

fn exe(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    // written by `install`, never this process: a fake it wrote itself can be "Text file busy" when run
    karo_os::testkit::write_executable(path, &format!("#!/bin/bash\n{body}\n"));
}

#[test]
fn a_baseline_is_the_kept_guard_of_the_ref_and_none_kept_says_which_is() {
    quiet();
    let dir = base("baseline");
    let frozen = json!({"commands": ["one", "two", "echo x > /tmp/a"]});
    std::fs::write(
        dir.join("tests/hooks/fixtures/command-window-2026-01-01.json"),
        frozen.to_string(),
    )
    .unwrap();
    // the kept guard refuses one command and corrects the rest; it is asked for by its guard and event
    let kept = dir.join("kept/karo-guard");
    exe(&kept, "[ \"$*\" = '--only x-hooks PreToolUse' ] || { echo 'no such guard' >&2; exit 1; }; read -r line; case $line in *two*) exit 2;; esac; echo '{\"updatedInput\": 1}'");
    exe(
        &dir.join("scripts/hooks/lib/tool-source.sh"),
        &format!(
            "[ \"$1 $2 $3\" = 'kept-at {} karo-guard' ] || exit 9; [ \"$4\" = held ] || {{ echo 'no kept karo-guard; the nearest kept is abc' >&2; exit 1; }}; echo '{}'",
            dir.display(),
            kept.display()
        ),
    );
    let all = [stub("x-hooks"), stub("gone-hooks")];
    let ask = |words: &[&str]| answer(&dir, &strings(words), &all, &dir.join("projects"));
    let said = ask(&["x", "--against", "held"]).stdout;
    assert!(said.contains("verdict diff against held (develop's kept guard "));
    assert!(said.contains("3 changed") && said.contains("   2  corrected -> silent"));
    assert!(said.contains("   1  blocked -> silent"));
    assert!(said.contains("[corrected -> silent] targets=[] :: one"));
    assert!(said.contains("targets=[Some(\"/tmp/a\")]"));
    let none = ask(&["x", "--against", "older"]);
    assert_eq!(none.code, 1);
    assert_eq!(
        none.stderr,
        "hookbench: no kept karo-guard; the nearest kept is abc\n"
    );
    assert_eq!(
        ask(&["gone", "--against", "held"]).stderr,
        "hookbench: gone-hooks at held did not answer: no such guard\n"
    );
    assert!(!ask(&["x", "--against"]).stdout.contains("verdict diff"));
}
