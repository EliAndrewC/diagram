// The 1,000-line bar at a filing onto `staging`: [`over_bar`].

use std::path::Path;

use karo_gate_core::delta_base;

use super::must;

// PROCESS: FILE_LINE_CAP.filing_asked
// What `karo-gate check file-scale --delta` refuses of `to` over `tip`, the commit `staging` stands at: each source file the filing changes
// that it would leave past the bar. Run in this process, in `tree`, whose files are `to`'s, so a file two sides grew is judged as merged. It
// reads the changed files alone and compiles nothing. Without it a source file the session mends by hand and files would first be refused
// by the promotion's checks, after their builds. A filing that stays under `specs/`, which the bar never reads, is not asked.
pub(super) fn over_bar(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
    if specs_alone(tree, tip, to)? {
        return Ok(Vec::new());
    }
    let args = ["file-scale", "--delta", &tree.to_string_lossy()].map(str::to_owned);
    let said = delta_base::with(tip, || karo_gate_checks::checks::cli(&args, tree));
    Ok(said.stderr.trim().lines().map(str::to_owned).collect())
}

// Whether every path `tip..to` changes is under `specs/`: the usual filing.
pub(super) fn specs_alone(tree: &Path, tip: &str, to: &str) -> Result<bool, String> {
    let changed = must(tree, &["diff", "--no-renames", "--name-only", tip, to])?;
    Ok(changed.lines().all(|p| p.starts_with("specs/")))
}
