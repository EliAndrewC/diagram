//! THE FILES THE COORDINATING SESSION KEEPS BY HAND, ONE LIST (461 T255; 462 T626): a feature's `tasks.md` and `request.md`, the
//! reviewer notes (`docs/process/reviewer-notes.md`, out of 449's directory since 479 T01), their coverage ledger
//! (`docs/process/coverage.jsonl`, 479 T02), its coverage-check rulings (`docs/process/coverage-rulings.jsonl`, 479 T18) and
//! the review ledger's month files (`docs/records/review-ledger/<YYYY-MM>[-N].md`, 484 T04). The guard refuses the session's Edit of any other file of
//! the clone (`coordinator_hooks.rs`, which adds the git directory), and `make file-staged` commits only these and the paths its
//! FILES names (`l7r_gate_land`'s `file_staged.rs`): on 2026-12-01 its `git add -u` swept a dispatched spec-amend's half-written 346 spec.md into the session's commit 875c1b0ab6. In the guard's library
//! because both read it and the guard reaches no gate crate.
// GUARD_EDIT_OK: feature 462 T626 - a new operation, the coordinator's kept files the guard and file-staged share

/// Whether the clone's file, by its path's components from the clone's root, is one the coordinating session keeps.
#[must_use]
pub fn kept(parts: &[&str]) -> bool {
    match parts {
        // the review ledger's month files (484 T04, `ledger::folder`)
        ["docs", "records", "review-ledger", name] => crate::ledger::folder::part(name).is_some(),
        _ => matches!(
            parts,
            ["specs", _, "tasks.md" | "request.md"]
                | [
                    "docs",
                    "process",
                    "reviewer-notes.md" | "coverage.jsonl" | "coverage-rulings.jsonl"
                ]
        ),
    }
}

/// [`kept`] for a path as git names it, relative to the clone's root with `/` between its components.
#[must_use]
pub fn kept_path(rel: &str) -> bool {
    kept(&rel.split('/').collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::kept_path;

    #[test]
    fn the_kept_files_and_nothing_beside_them() {
        for rel in [
            "specs/462-x/tasks.md",
            "specs/346-y/request.md",
            "docs/process/reviewer-notes.md",
            "docs/records/review-ledger/2026-12.md",
            "docs/records/review-ledger/2026-12-2.md",
            "docs/process/coverage.jsonl",
            "docs/process/coverage-rulings.jsonl",
        ] {
            assert!(kept_path(rel), "{rel}");
        }
        for rel in [
            "specs/346-y/spec.md",
            "specs/346-y/plan.md",
            "specs/462-x/contracts/tasks.md",
            "specs/450-x/port-talk-gm-goal.md",
            "docs/process/other.md",
            "docs/process/coverage-sources.md",
            "dev/coverage.jsonl",
            "dev/coverage-rulings.jsonl",
            "dev/reviewer-notes.md",
            "tasks.md",
            "docs/process/audits/review-ledger.md",
            "docs/records/review-ledger.md",
            "docs/records/review-ledger/CLAUDE.md",
            "rust/lib.rs",
        ] {
            assert!(!kept_path(rel), "{rel}");
        }
        // the notes' old home (479 T01) holds a pointer now, no longer the session's to write
        assert!(!super::kept(&[
            "specs",
            "449-rust-codebase",
            "port-talk-gm-goal.md"
        ]));
    }
}
