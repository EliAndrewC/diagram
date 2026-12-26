// The Rust engines' placement code. A change that moves things under rules already judged owes no review
// (`docs/process/reviews/part-1.md`), but whether it re-places an element by substantially different rules cannot be read from the code:
// that is the feature's to declare (`placement-changed:`, or `none: <why>`), and the push is refused until it does. The code:
//
// - a stage: every `.rs` file under `rust/phases/src/` and `rust/building_maps/src/compound/` that is no engine's drawing code (`ENGINES`)
//   and no test file (a name holding `tests`) - the hamlet's stages and the random source they draw from, and the compound's layout,
//   parts, fixtures, ground and spec. Its change is any non-test item whose comment-free tokens differ (a `#[cfg(test)]` module, a
//   comment, an import is none);
// - the drawing code's part that redraws no element: a changed item of an engine's drawing files whose change reaches no element - a
//   stage function inside the driver, a roll's line that hands the stages their ground, a mark drawn under the placeholder `-`. A
//   change that redraws an element owes its glyph-check from the change and asks nothing, and a type is no placement by itself.
//
// A file the delta only moved is set aside by the caller (`touched_code`'s `moved_only`), as `CODE`'s are.

use std::collections::BTreeSet;
use std::path::Path;

use super::{engine_reach, items, sides, sides_of, tokens, Files, Item, ENGINES};

// The stages' roots (recursive): the hamlet's stages outside the driver and the compound's layout beside its marks.
const STAGES: [&str; 2] = ["rust/phases/src/", "rust/building_maps/src/compound/"];

fn is_stage(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    Path::new(path).extension().is_some_and(|x| x == "rs")
        && STAGES.iter().any(|s| path.starts_with(s))
        && !name.contains("tests")
        && !ENGINES.iter().any(|e| e.holds(path))
}

// Each non-test item of `file` in `files`, by name, with its comment-free tokens.
fn shape(files: &Files, file: &str) -> Vec<(String, Vec<u8>)> {
    let mut found: Vec<Item> = Vec::new();
    for (path, text) in files.iter().filter(|(p, _)| p == file) {
        items(text, path, None, &mut found);
    }
    let mut out: Vec<(String, Vec<u8>)> =
        found.iter().map(|i| (i.name.clone(), tokens(i))).collect();
    out.sort();
    out
}

// The placement code among the delta's files (`touched`: committed, staged, unstaged or untracked): each stage file whose code
// changed, and each engine drawing file with a change that redraws no element.
// PROCESS: REVIEW_OWED_ON_OCCASION.undeclared_refused
pub(in crate::reviews::owed) fn placed(
    root: &Path,
    base: &str,
    touched: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if base.is_empty() {
        return out;
    }
    let staged: Vec<&str> = touched
        .iter()
        .map(String::as_str)
        .filter(|p| is_stage(p))
        .collect();
    if !staged.is_empty() {
        let (now, was) = sides_of(root, base, &staged, &is_stage);
        out.extend(
            staged
                .into_iter()
                .filter(|f| shape(&now, f) != shape(&was, f))
                .map(str::to_owned),
        );
    }
    for e in &ENGINES {
        let mine: BTreeSet<String> = touched.iter().filter(|p| e.holds(p)).cloned().collect();
        if mine.is_empty() {
            continue;
        }
        let (now, was) = sides(root, base, e);
        out.extend(engine_reach(e, &now, &was, &mine).silent);
    }
    out
}
