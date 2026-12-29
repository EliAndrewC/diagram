// The entries that name a file the work touches, on a scratch tree.

use karo_gate_core::ci::fixtures::put;
use karo_os::tempdir::TempDir;

use super::same_files;

// Would catch an attempt under another rule that a script or a file of the work leads to passed over, by its words or by the folder of
// measurements it cites (S1811, left out of S2227's answers); one the answers name, or the task's own, shown; and a name every crate has,
// a longer name, or a task's own record taken for a file of the work.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
#[test]
fn an_entry_that_names_a_file_of_the_work_is_shown() {
    let tree = TempDir::new("same-files");
    let home = "docs/process/A";
    put(&tree, &format!("{home}/history.md"), "## By name (2026-12-01, S1)\n\n`rust/a/split.py` it was.\n\n## By folder (2026-12-02, S2)\n\nIts `measurements/2026-12-02/s2/` hold it.\n\n## Whole path (2026-12-03, S3)\n\nIn docs/process/A/measurements/2026-12-02/s2.\n\n## Not it (2026-12-04, S4)\n\nresplit.py, split.pyc, .split.py and tests.rs; measurements/gone.\n");
    put(
        &tree,
        &format!("{home}/measurements/2026-12-02/s2/split.py"),
        "",
    );
    let of = |files: &[&str], task: &str, said: &str| {
        let files: Vec<String> = files.iter().map(|f| (*f).to_owned()).collect();
        same_files(&tree, &files, (task, said))
    };
    let work = ["b/split.py", "b/tests.rs"];
    let at = |n: usize| format!("docs/process/A/history.md:{n} [split.py]");
    let all = [
        format!("A: Whole path (2026-12-03, S3) {}", at(9)),
        format!("A: By folder (2026-12-02, S2) {}", at(5)),
        format!("A: By name (2026-12-01, S1) {}", at(1)),
    ];
    assert_eq!(of(&work, "S9", ""), all);
    assert_eq!(of(&work, "S3", "another trouble: S2"), all[2..]);
    let none = [
        "b/tests.rs",
        "specs/split.py",
        "docs/process/A/history/split.py",
        "src",
    ];
    assert!(of(&none, "S9", "").is_empty());
}
