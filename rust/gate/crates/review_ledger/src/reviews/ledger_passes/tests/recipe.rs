// The real Makefile's `ledger-owed` recipe, run with a stub gate script that records each call's words, one bracketed word apiece. The
// ledger's path and `$(if $(WRITE),--write ...)` stand side by side there, and with no space between them the gate is handed one glued
// word and refuses every write.

use std::path::Path;

use karo_gate_core::ci::fixtures::git;
use karo_gate_core::write_executable;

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

// The test kept on the real programs.
mod e2e {
    use super::*;

    // Kept on real `make`, and the `git` its recipe asks for the tree: how the recipe's words reach the gate is `make`'s own reading.
    #[test]
    fn make_ledger_owed_hands_the_gate_the_ledger_folder_and_write_as_separate_words() {
        // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
        let dir = karo_os::tempdir::TempDir::new("ledger-owed-recipe");
        let root = dir.path();
        git(root, &["init", "-q", "."]);
        let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
        karo_text::makefile::copy(&tree, root);
        std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
        write_executable(
            &root.join("scripts/gates/karo-gate.sh"),
            &format!(
                "#!/bin/sh\nprintf '[%s]' \"$@\" >> '{}'\necho >> '{}'\nexit 0\n",
                root.join("seen").display(),
                root.join("seen").display()
            ),
        );
        let top = git(root, &["rev-parse", "--show-toplevel"]);
        let ledger = format!("[reviews][ledger-owed][--ledger][{top}/.tooling/logs/review-ledger]");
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
        // a session writes its own passes, and with BEFORE= every session's of before that day
        let session = "CLAUDE_CODE_SESSION_ID=s1";
        assert_eq!(
            ledger_owed(root, &["WRITE=a note", session]).1,
            [format!(
                "{ledger}[--write][a note][--by-hand][--session][s1]"
            )]
        );
        assert_eq!(
            ledger_owed(root, &["WRITE=a note", session, "BEFORE=2026-12-22"]).1,
            [format!(
                "{ledger}[--before][2026-12-22][--write][a note][--by-hand]"
            )]
        );
        // a write that names its passes takes them from whichever session ran them, so a cycle resumed by a second session writes the
        // first one's rows too (S1340)
        for (var, flag) in [("SUBJECT", "--subject"), ("AGENT", "--agent")] {
            let named = format!("{var}=CLOSE-OUT 519 T86");
            assert_eq!(
                ledger_owed(root, &["WRITE=a note", session, &named]).1,
                [format!(
                    "{ledger}[--write][a note][--by-hand][{flag}][CLOSE-OUT 519 T86]"
                )]
            );
        }
    }
}
