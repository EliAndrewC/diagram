// THE REAL MAKEFILE'S `ledger-owed` RECIPE (484 T43): 484 T04 moved the ledger to a folder and left no space between its path and
// `$(if $(WRITE),--write ...)`, so every `make ledger-owed WRITE=` handed the gate one glued word and failed `unrecognized
// arguments`. Run here with a stub gate script that records each call's words, one bracketed word apiece.

use std::path::Path;

use l7r_gate_core::ci::fixtures::git;
use l7r_gate_core::write_executable;

// `make ledger-owed <vars>` in `root` (the real Makefile, a recording gate stub): its exit and the gate's `reviews` calls.
fn ledger_owed(root: &Path, vars: &[&str]) -> (Option<i32>, Vec<String>) {
    let seen = root.join("seen");
    let _ = std::fs::remove_file(&seen);
    let ran = std::process::Command::new("make")
        .args(["--no-print-directory", "ledger-owed"])
        .args(vars)
        .current_dir(root)
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .env_remove("MAKELEVEL")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .output()
        .unwrap();
    let calls = std::fs::read_to_string(&seen).unwrap_or_default();
    // the Makefile's own goal logging (`log goals ...`) aside
    let called = calls
        .lines()
        .filter(|l| l.starts_with("[reviews]"))
        .map(str::to_owned)
        .collect();
    (ran.status.code(), called)
}

#[test]
fn make_ledger_owed_hands_the_gate_the_ledger_folder_and_write_as_separate_words() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let dir = l7r_base::tempdir::TempDir::new("ledger-owed-recipe");
    let root = dir.path();
    git(root, &["init", "-q", "."]);
    let makefile = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../Makefile");
    std::fs::copy(&makefile, root.join("Makefile")).unwrap();
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    write_executable(
        &root.join("scripts/gates/l7r-gate.sh"),
        &format!(
            "#!/bin/sh\nprintf '[%s]' \"$@\" >> '{}'\necho >> '{}'\nexit 0\n",
            root.join("seen").display(),
            root.join("seen").display()
        ),
    );
    let top = git(root, &["rev-parse", "--show-toplevel"]);
    let ledger = format!("[reviews][ledger-owed][--ledger][{top}/docs/records/review-ledger]");
    // no WRITE=: the listing alone
    assert_eq!(ledger_owed(root, &[]), (Some(0), vec![ledger.clone()]));
    // WRITE=: the folder and --write two words, the note whole
    assert_eq!(
        ledger_owed(root, &["WRITE=a note"]),
        (
            Some(0),
            vec![format!("{ledger}[--write][a note][--by-hand]")]
        )
    );
}
