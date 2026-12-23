// THE FILES THE COORDINATING SESSION KEEPS BY HAND, ONE LIST (461 T255; 462 T626): a feature's `tasks.md` and `request.md` (and
// the `request/<nn>-<heading>.md` parts `make request-split` cuts it into, 477 T294), the
// reviewer notes (`docs/process/reviewer-notes.md` and its parts `docs/process/reviewer-notes/part-<n>.md`, 484 T34; out of 449's
// directory since 479 T01), their coverage ledger
// (`docs/process/coverage.jsonl`, 479 T02), its coverage-check rulings (`docs/process/coverage-rulings.jsonl`, 479 T18) and
// the review ledger's month files (`docs/records/review-ledger/<YYYY-MM>[-N].md`, 484 T04); and since 483 T64 the session's
// own records its filing or a procedure names it the writer of: a feature's builders' queue (`queue.txt`, which `make queue-add`
// appends and its header opens to a plain edit) and a conversion's run figures
// (`docs/process/conversion-figures.md`: the trial's file under `docs/records/measurements/<date>/citation-trials/` and its line
// in `docs/process/audits/citation-trials.md`, since 500 T89 a file of its own under `citation-trials/` there); and since 502 T02 the
// status line's format (`docs/settings/status-line.jinja`), changed on the GM's word to the session with no task. The guard refuses the session's Edit of any other file of
// the clone (`coordinator_hooks.rs`, which adds the git directory), and `make file-staged` commits only these and the paths its
// FILES names (`l7r_gate_land_filing`'s `file_staged.rs`): on 2026-12-01 its `git add -u` swept a dispatched spec-amend's half-written 346 spec.md into the session's commit 875c1b0ab6. In the guard's library
// because both read it and the guard reaches no gate crate.
// GUARD_EDIT_OK: feature 462 T626 - a new operation, the coordinator's kept files the guard and file-staged share

// Whether the clone's file, by its path's components from the clone's root, is one the coordinating session keeps.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.other_writes`
#[must_use]
pub fn kept(parts: &[&str]) -> bool {
    // a feature's file by its place in the feature, in either layout (498 T05)
    let path = l7r_records::features::spec_dir::as_today(&parts.join("/"));
    let parts: Vec<&str> = path.split('/').collect();
    let parts = &parts[..];
    match parts {
        // the review ledger's month files (484 T04, `ledger::folder`)
        ["docs", "records", "review-ledger", name] => {
            l7r_records::ledger::folder::part(name).is_some()
        }
        // the reviewer notes' parts (484 T34)
        ["docs", "process", "reviewer-notes", name] => notes_part(name),
        // a conversion's run figures, the session's by the procedure (483 T64)
        ["docs", "records", "measurements", date, "citation-trials", name] => {
            dated(date)
                && std::path::Path::new(name)
                    .extension()
                    .is_some_and(|e| e == "md")
        }
        // GUARD_EDIT_OK: 500 T89 - a trial's paragraph in a file of its own, the session's as its line in citation-trials.md is
        ["docs", "process", "audits", "citation-trials", name] => std::path::Path::new(name)
            .extension()
            .is_some_and(|e| e == "md"),
        // a split request's parts (477 T294, `make request-split`), the GM's words as request.md is
        ["specs", _, "request", name] => std::path::Path::new(name)
            .extension()
            .is_some_and(|e| e == "md"),
        // GUARD_EDIT_OK: 477 T330 a rolled-over tasks.md's parts (`tasks_parts`), the open boxes as tasks.md holds them
        ["specs", _, "tasks", name] => std::path::Path::new(name)
            .extension()
            .is_some_and(|e| e == "md"),
        _ => matches!(
            parts,
            // a feature's queue lines and recorded rulings, the session's filing's own records (483 T64)
            ["specs", _, "tasks.md" | "request.md" | "queue.txt"]
                | ["docs", "process", "audits", "citation-trials.md"]
                // GUARD_EDIT_OK: 502 T02 - the status line's format, the session's to edit on the GM's word
                | ["docs", "settings", "status-line.jinja"]
                | [
                    "docs",
                    "process",
                    "reviewer-notes.md" | "coverage.jsonl" | "coverage-rulings.jsonl"
                ]
        ),
    }
}

// Whether a file name is one of the reviewer notes' parts, `part-<n>.md` (484 T34: the notes split within the 20,000-byte bar, a
// new note written at the end of the last part).
fn notes_part(name: &str) -> bool {
    name.strip_prefix("part-")
        .and_then(|r| r.strip_suffix(".md"))
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

// Whether a directory name is a date, `<YYYY>-<MM>-<DD>` (483 T64: the measurements' dated folders).
fn dated(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

// [`kept`] for a path as git names it, relative to the clone's root with `/` between its components.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.other_writes`
#[must_use]
pub fn kept_path(rel: &str) -> bool {
    kept(&rel.split('/').collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::kept_path;

    // 477 T330: a tasks.md rolled over into `tasks/` parts is kept in its parts too, its boxes the session's to file there.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn a_rolled_over_tasks_md_s_part_is_kept() {
        assert!(kept_path("specs/477-x/tasks/01-t01-to-t31.md"));
        assert!(!kept_path("specs/477-x/tasks/index.json"));
        assert!(!kept_path("specs/477-x/plan/01-t01.md"));
        // in the new layout too (498 T05)
        assert!(kept_path("specs/open/features/477-x/tasks.md"));
        assert!(kept_path("specs/closed/features/477-x/tasks/01-t01.md"));
        assert!(!kept_path("specs/open/features/477-x/plan/01-t01.md"));
    }

    // 483 T64: the session's own records - a queue line, a conversion's run figures - are kept, each a
    // COORDINATOR_EDIT_OK before (483 T10's run of 2026-12-12..21); a file beside them, or one deeper, is not.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn the_session_s_own_records_are_kept() {
        for rel in [
            "specs/485-x/queue.txt",
            "docs/process/audits/citation-trials.md",
            "docs/process/audits/citation-trials/500-T58.md",
            "docs/records/measurements/2026-12-15/citation-trials/NO_POLLING.md",
        ] {
            assert!(kept_path(rel), "{rel}");
        }
        for rel in [
            "specs/485-x/queue.json",
            "specs/485-x/gm-review.jsonl",
            // a ruling line is left and named by a filing (477 T262), and make arbiter-ask records it
            "specs/495-x/arbiter.jsonl",
            "specs/485-x/plan/queue.txt",
            "queue.txt",
            "docs/process/audits/other-trials.md",
            "docs/process/audits/other-trials/500-T58.md",
            "docs/process/audits/citation-trials/500-T58.json",
            "docs/records/measurements/2026-12-15/citation-trials/run.json",
            "docs/records/measurements/2026-12-15/other/NO_POLLING.md",
            "docs/records/measurements/2026-12/citation-trials/NO_POLLING.md",
            "docs/records/measurements/2026x12-15/citation-trials/NO_POLLING.md",
            "docs/records/measurements/2026-1a-15/citation-trials/NO_POLLING.md",
            "docs/records/measurements/2026-12-15/citation-trials/deeper/NO_POLLING.md",
        ] {
            assert!(!kept_path(rel), "{rel}");
        }
    }

    // 502 T02 (the GM 2026-12-22: "so that we don't need new tasks in order to experiment with the status line"): the status line's
    // format is the session's to edit; no other setting is.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn the_status_line_s_format_is_kept_and_no_other_setting() {
        assert!(kept_path("docs/settings/status-line.jinja"));
        for rel in [
            "docs/settings/switches.json",
            "docs/settings/builder-policy.txt",
            "docs/settings/other.jinja",
            "docs/status-line.jinja",
        ] {
            assert!(!kept_path(rel), "{rel}");
        }
    }

    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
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
            "docs/process/reviewer-notes/part-1.md",
            "docs/process/reviewer-notes/part-12.md",
            "specs/483-x/request/01-the-question-2026-12-07.md",
        ] {
            assert!(kept_path(rel), "{rel}");
        }
        for rel in [
            "specs/346-y/spec.md",
            "specs/346-y/plan.md",
            "specs/462-x/contracts/tasks.md",
            "specs/483-x/request/index.json",
            "specs/450-x/port-talk-gm-goal.md",
            "docs/process/other.md",
            "docs/process/coverage-sources.md",
            "docs/process/coverage-sources/part-1.md",
            "docs/process/reviewer-notes/part-1.txt",
            "docs/process/reviewer-notes/part-x.md",
            "docs/process/reviewer-notes/old/part-1.md",
            "docs/process/reviewer-notes/notes.md",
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
