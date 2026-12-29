// The push's rows a move brings: a feature directory whose change from one commit to the next the landing's first pass would refuse, by
// a row that reads what a push changes: the plan gate, spec-lint, the conflict markers and the project's own (here the research pointers). Each is asked of the check's own reading, and a finding that stands at `from` already holds nothing: the first
// pass refuses it there whatever this move does. Unasked, a tick filed before its feature had a plan review would end every batch.
//
// Where a filing is asked the other rows of that pass: the spec's verdict, the Affects line and a closing in [`super::standing`]; the
// process coverage in `coverage.rs`; the audit register in `register.rs`; the ledger's rows, which it writes itself, in `plan_rows.rs`;
// and the rows that read the whole tree in `whole.rs`. The rest read files no spec-only filing carries: code, research and generated
// pages, the Makefile.
// PROCESS: LANDING_TAKES_FINISHED_WORK.filing_holds_back

use std::path::Path;

use karo_gate_checks::checks::{spec_rows_brought, SPEC_ROWS_NAMES};
use karo_os::tempdir::TempDir;
use karo_project::Names;

use super::super::must_raw;
use super::{write_at, written, written_before, Held};

// Each of `dirs` the move `from` -> `to` brings a refusal of, with every row's why; `now` the copy of them as `to` has them, which
// takes what the project's own row reads beside them.
pub fn held(
    tree: &Path,
    [from, to]: [&str; 2],
    now: &Path,
    dirs: &[String],
) -> Result<Vec<Held>, String> {
    if dirs.is_empty() {
        return Ok(Vec::new());
    }
    let scratch = TempDir::new("file-staged-held-from");
    let then = scratch.path();
    let project = Names::at(tree);
    let files = project.list("spec-rows-files");
    let folders = project.list("spec-rows-names");
    written_before(tree, from, dirs, &files, then)?;
    names_of(tree, from, &folders, then)?;
    written(tree, to, &[], &files, now)?;
    names_of(tree, to, &folders, now)?;
    let gated = karo_gate_plan::plan::newly_held(tree, from, to);
    let mut out = Vec::new();
    for dir in dirs {
        let mut why: Vec<String> = gated
            .iter()
            .filter(|(f, _)| f == dir)
            .map(|(_, reason)| format!("the plan gate refuses it: {reason}"))
            .collect();
        why.extend(spec_rows_brought(tree, now, then, dir));
        if !why.is_empty() {
            out.push(Held {
                dir: dir.clone(),
                why: why.join("; "),
            });
        }
    }
    Ok(out)
}

// The names of the files `at` holds under `folders`, in one file at the top of the copy `into`: a file each took 2.6 s to make and remove for the 7,486
// of the research record (2026-12-29).
fn names_of(tree: &Path, at: &str, folders: &[&str], into: &Path) -> Result<(), String> {
    let mut listed = String::new();
    // asked for no folder, git would list the whole top
    if !folders.is_empty() {
        let mut args = vec![
            "ls-tree",
            "-r",
            "-z",
            "--name-only",
            "--full-tree",
            at,
            "--",
        ];
        args.extend(folders);
        listed = must_raw(tree, &args)?;
    }
    write_at(&into.join(SPEC_ROWS_NAMES), &listed)
}

#[cfg(test)]
mod tests;
