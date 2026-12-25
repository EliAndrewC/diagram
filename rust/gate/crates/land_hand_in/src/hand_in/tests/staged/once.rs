// What a redo does not do again: the formatting of files this run has formatted, and the ledger's rows.

use super::{clear, git, handed, has, landed, moved, put, two, Cell, Seam, STAGING};

// A lost swap's carry does over only what `staging`'s move made new. The formatting hook runs at the one commit that stays, not at the
// scratch commit and not again over files it has formatted, but again where the move changed the work's own file; and the ledger's rows
// are written once.
#[test]
fn a_carry_formats_and_writes_rows_for_nothing_already_done() {
    // Asserts RUST_FORMATTED_ON_COMMIT.staged_formatted.
    super::super::on_git();
    for (path, hooks) in [("rust/other.rs", 1), ("rust/a.rs", 2)] {
        let (dir, root, t01, _t02) = two("staged-once");
        let base = "fn a() {}\n\n\n\n\n\n\n\nfn z() {}\n";
        super::super::commit(&root, "a file", &[("rust/a.rs", base)]);
        git(&root, &["update-ref", STAGING, "HEAD"]);
        git(&t01, &["checkout", "-q", "--detach", STAGING]);
        put(&t01, "rust/a.rs", &base.replace("fn a() {}", "fn b() {}"));
        let ran = dir.join("ran");
        l7r_gate_core::write_executable(
            &root.join(".git/hooks/pre-commit"),
            &format!("#!/bin/sh\necho ran >> {}\n", ran.display()),
        );
        let once = Cell::new(false);
        let (root_, path_) = (root.clone(), path.to_owned());
        let log = root.join(".git/check-passes.jsonl");
        let ran_ = ran.clone();
        let _seam = Seam::set(move || {
            if !once.replace(true) {
                let so_far = std::fs::read_to_string(&ran_).unwrap_or_default();
                moved(&root_, &path_);
                std::fs::write(&ran_, so_far).unwrap();
                let pass = serde_json::json!({"date": "2026-12-24", "check": "spec-fidelity", "agent": "t01", "segment": 0,
                    "subject": "MODE 4: PLAN REVIEW of one task's section - feature 9001-x, task T01 (one)",
                    "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
                std::fs::write(&log, format!("{pass}\n")).unwrap();
            }
        });
        let said = handed(&t01, "staged", &clear);
        landed(&said);
        has(&said.stdout, "1 time(s) after a lost swap");
        let count = std::fs::read_to_string(&ran).unwrap().lines().count();
        assert_eq!(count, hooks, "{path}");
        let names = git(&root, &["show", "--name-only", "--format=", STAGING]);
        assert!(!names.contains("review-ledger"), "{names}");
        let text = git(&root, &["show", &format!("{STAGING}:rust/a.rs")]);
        assert!(text.starts_with("fn b() {}\n"), "{text}");
    }
}
