// The push table's rows that a feature directory alone can trip, asked of a copy of it: spec-lint, the conflict markers and what the
// project lists as its own `spec-rows` (here the research pointers), each by the check's own reading, for the filing that holds back what the landing would refuse
// (`land_filing`'s `file_staged/held/rows.rs`). A new task or feature reaches `develop` with no gate run, so without this the lane first
// meets the finding on a whole batch.

use std::path::Path;

use karo_os::listed::named;
use karo_project::listed::CHECKS;

use super::{conflict, spec_lint};

// The file at a copy's top that holds the names the project's rows ask for, `spec-rows-names` of its `names.toml`, each ended by a NUL.
pub const NAMES: &str = "names";

// What the `spec-rows` of the project of `tree` says of `dir` in the copy at `root`, a finding a line; none where it lists none.
//
// # Errors
// It gave no answer: it did not start, or its exit is neither 0 nor 1 with a finding.
fn projects(tree: &Path, root: &Path, dir: &str) -> Result<Vec<String>, String> {
    let words = [
        root.display().to_string(),
        dir.to_owned(),
        root.join(NAMES).display().to_string(),
    ];
    let Some(said) = named(tree, (CHECKS, "spec-rows"), &words)? else {
        return Ok(Vec::new());
    };
    let found: Vec<String> = said.out.lines().map(str::to_owned).collect();
    if (said.code == 0 && found.is_empty()) || (said.code == 1 && !found.is_empty()) {
        return Ok(found);
    }
    let why = said.err.trim();
    Err(format!(
        "exit {}, {} findings: {why}",
        said.code,
        found.len()
    ))
}

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main
// The findings of the tools' own rows on feature directory `dir` (its path from the root) of the copy at `root`, paths as the tree has them.
fn found(root: &Path, dir: &str) -> Vec<String> {
    let mut files = Vec::new();
    spec_lint::walk(&root.join(dir), &mut files);
    files.sort();
    let names: Vec<String> = files
        .iter()
        .filter_map(|f| Some(f.strip_prefix(root).ok()?.to_string_lossy().into_owned()))
        .collect();
    let mut out = spec_lint::lint(&root.join(dir), root);
    out.extend(
        names
            .iter()
            .filter(|n| conflict::carries(&root.join(n)))
            .map(|n| format!("{n}: carries an unresolved merge conflict")),
    );
    let prefix = format!("{}/", root.display());
    out.iter().map(|f| f.replace(&prefix, "")).collect()
}

// What the rows say of `dir` as the copy at `now` has it that they do not say of it in the copy at `then`; `tree` is the one whose project is
// asked for its own. A program of the project's that gives no answer for either copy is said too, whatever `then` holds: what nobody judged
// is held, never passed.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
#[must_use]
pub fn brought(tree: &Path, now: &Path, then: &Path, dir: &str) -> Vec<String> {
    let mut unasked = None;
    let mut asked = |root: &Path| {
        let mut all = found(root, dir);
        match projects(tree, root, dir) {
            Ok(theirs) => all.extend(theirs),
            Err(why) => unasked = Some(why),
        }
        all
    };
    let mut out = asked(now);
    if !out.is_empty() {
        out = spec_lint::introduced(out, &asked(then));
    }
    // on one line, as every reason of a held directory
    out.extend(unasked.map(|why| {
        let why = why.split_whitespace().collect::<Vec<_>>().join(" ");
        format!("the project's `spec-rows` gave no answer: {why}")
    }));
    out
}

#[cfg(test)]
mod tests;
