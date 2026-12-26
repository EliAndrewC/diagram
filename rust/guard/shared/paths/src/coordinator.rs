// The files the coordinating session keeps by hand, in one list: the tasks and requests of a feature, the standalone tasks,
// the reviewer notes with their coverage ledger and rulings, the review ledger, the figures of a conversion's run and the
// status line's format. [`kept`] names each where it matches it.
//
// The guard refuses the session's Edit of any other file of the clone (`rust/guard/session/src/guards/coordinator_hooks.rs`, which adds the
// git directory), and `make file-staged` commits only these and the paths its FILES names
// (`rust/gate/crates/land_filing/src/file_staged.rs`). To add every changed file instead would sweep a spec that an agent is still writing
// into the session's commit. The list is in the guard's library because both read it and the guard reaches no gate crate.

// Git's pathspecs for every path [`kept`] can take, and some it does not: a caller asks git of these alone and [`kept_path`] of what comes
// back, so that git looks at some 2,700 files and not at the whole tree. A file added to [`kept`] is added here too.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.other_writes`
pub const PATHSPECS: [&str; 15] = [
    ":(glob)specs/**/tasks.md",
    ":(glob)specs/**/request.md",
    ":(glob)specs/**/tasks/*.md",
    ":(glob)specs/**/request/*.md",
    ":(glob)specs/*/standalone-tasks/S*.md",
    l7r_text::logs_dir::LEDGER,
    ":(glob)docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/*/citation-trials/*.md",
    "docs/process/reviewer-notes",
    "docs/process/reviewer-notes.md",
    "docs/process/coverage.jsonl",
    "docs/process/coverage-rulings.jsonl",
    "docs/process/audits/citation-trials",
    "docs/process/audits/citation-trials.md",
    "docs/settings/status-line.jinja",
    ".settings/status-line.jinja",
];

// Whether the clone's file, by its path's components from the clone's root, is one the coordinating session keeps.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.other_writes`
#[must_use]
pub fn kept(parts: &[&str]) -> bool {
    // a feature's file is known by its place in the feature, wherever the feature's directory stands
    let path = l7r_records::features::spec_dir::as_today(&parts.join("/"));
    let path = l7r_text::settings_dir::named(&path);
    let path = l7r_text::logs_dir::today(&path);
    let parts: Vec<&str> = path.split('/').collect();
    let parts = &parts[..];
    match parts {
        // the review ledger's month files
        [".tooling", "logs", "review-ledger", name] => {
            l7r_records::ledger::folder::part(name).is_some()
        }
        // the reviewer notes' parts
        ["docs", "process", "reviewer-notes", name] => numbered(name, "part-"),
        // a conversion's run figures, which its procedure has the session write
        ["docs", "process", "CLOSE_OUT_RUN_BY_SCRIPT", "measurements", date, "citation-trials", name] => {
            dated(date)
                && std::path::Path::new(name)
                    .extension()
                    .is_some_and(|e| e == "md")
        }
        // a trial's paragraph in a file of its own, the session's as its line in citation-trials.md is
        ["docs", "process", "audits", "citation-trials", name] => std::path::Path::new(name)
            .extension()
            .is_some_and(|e| e == "md"),
        // a split request's parts (`make request-split`), the GM's words as request.md is
        ["specs", _, "request", name] => std::path::Path::new(name)
            .extension()
            .is_some_and(|e| e == "md"),
        // the parts of a tasks.md that was split, whose open boxes are the session's as tasks.md's are
        ["specs", _, "tasks", name] => std::path::Path::new(name)
            .extension()
            .is_some_and(|e| e == "md"),
        // a standalone task's file, its box and plan section in one as a feature's task file holds them
        ["specs", "open" | "closed", "standalone-tasks", name] => numbered(name, "S"),
        _ => matches!(
            parts,
            // a feature's tasks and request, which the session files itself
            ["specs", _, "tasks.md" | "request.md"]
                | ["docs", "process", "audits", "citation-trials.md"]
                // the status line's format, which the session changes on the GM's word with no task
                | ["docs", "settings", "status-line.jinja"]
                | [
                    "docs",
                    "process",
                    "reviewer-notes.md" | "coverage.jsonl" | "coverage-rulings.jsonl"
                ]
        ),
    }
}

// Whether a file name is `<prefix><n>.md`: a part of the reviewer notes (`part-1.md`), a standalone task (`S12.md`).
fn numbered(name: &str, prefix: &str) -> bool {
    name.strip_prefix(prefix)
        .and_then(|r| r.strip_suffix(".md"))
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

// Whether a directory name is a date, `<YYYY>-<MM>-<DD>`, as the measurements' folders are named.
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

    // The parts of a tasks.md that was split into `tasks/` are kept too, since the session files boxes there.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn a_rolled_over_tasks_md_s_part_is_kept() {
        assert!(kept_path(
            "specs/open/features/477-x/tasks/01-t01-to-t31.md"
        ));
        assert!(!kept_path("specs/open/features/477-x/tasks/index.json"));
        assert!(!kept_path("specs/open/features/477-x/plan/01-t01.md"));
        // where the feature stands under `specs/open/` or `specs/closed/` too
        assert!(kept_path("specs/open/features/477-x/tasks.md"));
        assert!(kept_path("specs/closed/features/477-x/tasks/01-t01.md"));
        assert!(!kept_path("specs/open/features/477-x/plan/01-t01.md"));
    }

    // A standalone task's file holds its box and its plan section as a feature's task file does, so the two answer alike, and so do the two
    // homes' queues; a record a tool writes beside them is not the session's.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn a_standalone_task_s_file_is_kept_as_a_feature_s_is() {
        for rel in [
            "specs/open/features/503-x/tasks/F503.T65.md",
            "specs/open/standalone-tasks/S1858.md",
            "specs/closed/standalone-tasks/S5.md",
        ] {
            assert!(kept_path(rel), "{rel}");
        }
        for rel in [
            "specs/open/standalone-tasks/S.md",
            "specs/open/standalone-tasks/S12x.md",
            "specs/open/standalone-tasks/S12.txt",
            "specs/open/standalone-tasks/notes.md",
            "specs/open/standalone-tasks/noted.jsonl",
            "specs/open/standalone-tasks/rulings/S12.md",
            "specs/standalone-tasks/S12.md",
        ] {
            assert!(!kept_path(rel), "{rel}");
        }
    }

    // A kept file git is not asked of would pass the Stop unfiled, so each kind of [`kept`]'s is found by [`super::PATHSPECS`], in every
    // place a feature may stand, and a file of the engine is not looked at. The real git reads them, since its globs are the question.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn git_finds_every_kind_of_kept_file_by_the_pathspecs() {
        let t = l7r_os::tempdir::TempDir::new("coordinator-pathspecs");
        let git = |args: &[&str]| {
            let mut run = std::process::Command::new("git");
            let ran = run.arg("-C").arg(t.path()).args(args).output().unwrap();
            assert!(ran.status.success(), "{args:?}");
            String::from_utf8_lossy(&ran.stdout).into_owned()
        };
        let mut want: Vec<String> = [
            "docs/process/audits/citation-trials.md",
            "docs/process/audits/citation-trials/500-T58.md",
            "docs/process/coverage-rulings.jsonl",
            "docs/process/coverage.jsonl",
            "docs/process/reviewer-notes.md",
            "docs/process/reviewer-notes/part-1.md",
            "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/NO_POLLING.md",
            ".tooling/logs/review-ledger/2026-12.md",
            "docs/settings/status-line.jinja",
            ".settings/status-line.jinja",
            "specs/open/standalone-tasks/S12.md",
            "specs/closed/standalone-tasks/S5.md",
        ]
        .map(str::to_owned)
        .to_vec();
        for home in ["specs", "specs/open/features", "specs/closed/features"] {
            for file in [
                "tasks.md",
                "request.md",
                "tasks/01-t01.md",
                "request/01-the-question.md",
            ] {
                want.push(format!("{home}/477-x/{file}"));
            }
        }
        git(&["init", "-q"]);
        for rel in want.iter().map(String::as_str).chain(["rust/lib.rs"]) {
            let at = t.path().join(rel);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, "x").unwrap();
        }
        git(&["add", "-A", "-f"]);
        let found = git(&[&["ls-files", "--"][..], &super::PATHSPECS[..]].concat());
        let mut found: Vec<&str> = found.lines().collect();
        found.sort_unstable();
        want.sort_unstable();
        assert_eq!(found, want);
        assert!(want.iter().all(|rel| kept_path(rel)), "{want:?}");
    }

    // The session's own records, a conversion's run figures among them, are kept; a file beside them, or one deeper, is not.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn the_session_s_own_records_are_kept() {
        for rel in [
            "docs/process/audits/citation-trials.md",
            "docs/process/audits/citation-trials/500-T58.md",
            "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/NO_POLLING.md",
        ] {
            assert!(kept_path(rel), "{rel}");
        }
        for rel in [
            "specs/open/features/485-x/queue.json",
            "specs/open/features/485-x/gm-review.jsonl",
            // a filing names a ruling line and leaves it, since `make arbiter-ask` records it
            "specs/open/features/495-x/arbiter.jsonl",
            "specs/open/features/485-x/plan/tasks.md",
            "tasks.md",
            "docs/process/audits/other-trials.md",
            "docs/process/audits/other-trials/500-T58.md",
            "docs/process/audits/citation-trials/500-T58.json",
            "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/run.json",
            "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/other/NO_POLLING.md",
            "docs/process/NO_POLLING/measurements/2026-12-15/citation-trials/NO_POLLING.md",
            "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12/citation-trials/NO_POLLING.md",
            "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026x12-15/citation-trials/NO_POLLING.md",
            "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-1a-15/citation-trials/NO_POLLING.md",
            "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/deeper/NO_POLLING.md",
        ] {
            assert!(!kept_path(rel), "{rel}");
        }
    }

    // The status line's format is the session's to edit, so that trying one out needs no task; no other setting is.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn the_status_line_s_format_is_kept_and_no_other_setting() {
        assert!(kept_path("docs/settings/status-line.jinja"));
        assert!(kept_path(".settings/status-line.jinja"));
        for rel in [
            ".settings/switches.json",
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
            "specs/open/features/462-x/tasks.md",
            "specs/open/features/346-y/request.md",
            "docs/process/reviewer-notes.md",
            ".tooling/logs/review-ledger/2026-12.md",
            ".tooling/logs/review-ledger/2026-12-2.md",
            "docs/process/coverage.jsonl",
            "docs/process/coverage-rulings.jsonl",
            "docs/process/reviewer-notes/part-1.md",
            "docs/process/reviewer-notes/part-12.md",
            "specs/open/features/483-x/request/01-the-question-2026-12-07.md",
        ] {
            assert!(kept_path(rel), "{rel}");
        }
        for rel in [
            "specs/open/features/346-y/spec.md",
            "specs/open/features/346-y/plan.md",
            "specs/open/features/462-x/contracts/tasks.md",
            "specs/open/features/483-x/request/index.json",
            "specs/open/features/450-x/port-talk-gm-goal.md",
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
            ".tooling/logs/review-ledger.md",
            ".tooling/logs/review-ledger/CLAUDE.md",
            "rust/lib.rs",
        ] {
            assert!(!kept_path(rel), "{rel}");
        }
        // a feature's `port-talk-gm-goal.md` only points to the reviewer notes, so it is not the session's to write
        assert!(!super::kept(&[
            "specs",
            "449-rust-codebase",
            "port-talk-gm-goal.md"
        ]));
    }
}
