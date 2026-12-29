// The project's programs, by a list of its own with small shell commands behind it.

use std::fmt::Write as _;

use karo_gate_core::ci::fixtures::put;
use serde_json::json;

use super::*;

// The list at `root`: each name with the shell script it starts, which reads the object asked with on its input.
pub(in crate::arbiter) fn lists(root: &Path, programs: &[(&str, &str)]) {
    let mut list = String::new();
    for (name, script) in programs {
        put(root, &format!(".git/listed/{name}.sh"), script);
        let _ = writeln!(list, "{name} = \"sh .git/listed/{name}.sh\"");
    }
    put(root, ".settings/project/bundles.toml", &list);
}

// Would catch a program that failed or was never started taken for one with nothing to add.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_program_is_asked_by_its_name_and_one_that_fails_is_an_error() {
    let root = crate::checks::scratch("arbiter-project");
    let on = json!({"subject": "x"});
    assert_eq!(asked(&root, "question", &on), Ok(None), "no list");
    lists(
        &root,
        &[
            ("subject-files", "cat; echo; echo b"),
            ("question", "echo '  '"),
            ("round-cause", "echo no >&2; exit 3"),
        ],
    );
    assert_eq!(asked(&root, "unit-files", &on), Ok(None), "not listed");
    assert_eq!(lines(&root, "unit-files", &on), Ok(Vec::new()));
    assert_eq!(
        lines(&root, "subject-files", &on),
        Ok(vec!["{\"subject\":\"x\"}".to_owned(), "b".to_owned()])
    );
    assert_eq!(section(&root, "question", &on), Ok(None));
    let failed = asked(&root, "round-cause", &on).unwrap_err();
    let held = failed.starts_with("the project's `round-cause`") && failed.ends_with(": no");
    assert!(held, "{failed}");
    put(
        &root,
        ".settings/project/bundles.toml",
        "question = \"no-such-program-karo\"\n",
    );
    assert!(section(&root, "question", &on)
        .unwrap_err()
        .contains("could not be started"));
    put(&root, ".settings/project/bundles.toml", "question =");
    assert!(asked(&root, "question", &on)
        .unwrap_err()
        .contains("cannot be read"));
}
