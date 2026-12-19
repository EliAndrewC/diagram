// Where a place lies - the mirror, a tree ("clone"), elsewhere - for the walk (`classify`, `class_under`), split from `tree.rs`
// for its file-scale bar when 463 T005 put both layouts' trees' directories here (`TREE_DIRS`).
// GUARD_EDIT_OK: feature 463 T005 - the main-tree walk's tree derivations moved onto the layout resolver

// The mirror's directories that hold its trees, both shapes' at once (463 T005, FR-008; the resolver's `layout::CLONES` and
// `layout::WORKTREES`): today's session clones and their `<clone>-<role>` trees under `.clones/`, the develop branch layout's under
// `.worktrees/`. Both, whatever the registry says, so a tree step 7 makes before step 8's entry is a tree's, and the walk reads no
// file for each target it classes (the algorithmically easier route; a tree's write is never the mirror's in either shape).
pub(super) const TREE_DIRS: [&str; 2] = [l7r_base::layout::CLONES, l7r_base::layout::WORKTREES];

// GUARD_EDIT_OK: 485 T157 - fixing a guard that fires on correct work: the project's records in the git common directory
// THE PROJECT'S RECORDS IN THE COMMON DIRECTORY (485 T157): `<mirror>/.git/l7r-<name>/` (`l7r-reports`, `l7r-handoffs`,
// `l7r-close-out`, ...) is no part of the mirror's checkout - every tree shares the directory, and its writers are the builders'
// reports and the close-out's replies. T136's close-out (2026-12-16) had its drift reply refused there as naming the mirror, and its
// `cd` there moved to the tree, the format3 sort's file landing in the tree's root. Git's own files beside them stay the mirror's.
const RECORDS: &str = ".git/l7r-";

fn a_record(path: &str, main: &str) -> bool {
    path.starts_with(&format!("{main}/{RECORDS}"))
}

// The mirror outside its trees' directories (`TREE_DIRS`), a tree ("clone"), elsewhere, or unknown (`classify`).
#[must_use]
pub fn classify(path: Option<&str>, main: &str) -> &'static str {
    let Some(path) = path else {
        return "unknown";
    };
    let in_trees = TREE_DIRS.iter().any(|d| {
        let dir = format!("{main}/{d}");
        path == dir || path.starts_with(&format!("{dir}/"))
    });
    if in_trees {
        "clone"
    } else if a_record(path, main) {
        "elsewhere"
    } else if path == main || path.starts_with(&format!("{main}/")) {
        "main"
    } else {
        "elsewhere"
    }
}

// Where a place the walk knows only the start of lies: the mirror or a clone where it starts in one, elsewhere where it starts
// outside the mirror's tree, and None where the mirror could lie under it (`/$X/b`) - nothing known of it after all.
pub(super) fn class_under(start: &str, main: &str) -> Option<&'static str> {
    if TREE_DIRS
        .iter()
        .any(|d| start.starts_with(&format!("{main}/{d}/")))
    {
        Some("clone")
    } else if a_record(start, main) {
        Some("elsewhere")
    } else if start.starts_with(&format!("{main}/")) {
        Some("main")
    } else if main.starts_with(start) {
        None
    } else {
        Some("elsewhere")
    }
}
