// The push table's rows that a feature directory alone can trip, asked of a copy of it: spec-lint, the research pointers and the
// conflict markers, each by the check's own reading, for the filing that holds back what the landing would refuse
// (`land_filing`'s `file_staged/held/rows.rs`). A new task or feature reaches `develop` with no gate run, so without this the lane first
// meets the finding on a whole batch.

use std::path::Path;

use super::{conflict, research_pointers, spec_lint};

// What the pointers' row reads of the record beside the names under `research/questions`: a copy holding these answers as the tree does.
pub const RECORD_READ: [&str; 2] = ["research/contents.json", "research/moved-303.json"];

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main
// The findings of the three rows on feature directory `dir` (its path from the root) of the copy at `root`, paths as the tree has them.
fn found(root: &Path, dir: &str) -> Vec<String> {
    let mut files = Vec::new();
    spec_lint::walk(&root.join(dir), &mut files);
    files.sort();
    let names: Vec<String> = files
        .iter()
        .filter_map(|f| Some(f.strip_prefix(root).ok()?.to_string_lossy().into_owned()))
        .collect();
    let mut out = spec_lint::lint(&root.join(dir), root);
    out.extend(research_pointers::check_files(root, &names));
    out.extend(
        names
            .iter()
            .filter(|n| conflict::carries(&root.join(n)))
            .map(|n| format!("{n}: carries an unresolved merge conflict")),
    );
    let prefix = format!("{}/", root.display());
    out.iter().map(|f| f.replace(&prefix, "")).collect()
}

// What the three rows say of `dir` as the copy at `now` has it that they do not say of it in the copy at `then`.
#[must_use]
pub fn brought(now: &Path, then: &Path, dir: &str) -> Vec<String> {
    let found_now = found(now, dir);
    if found_now.is_empty() {
        return found_now;
    }
    spec_lint::introduced(found_now, &found(then, dir))
}

#[cfg(test)]
mod tests;
