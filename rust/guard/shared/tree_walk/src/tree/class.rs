// Where a place lies, for the walk: the mirror ("main"), a tree ("clone") or elsewhere.

// The mirror's directories that hold its trees, under both layouts the resolver knows (`layout::CLONES`, `layout::WORKTREES`).
// Both are read, whatever layout the registry names: a tree's write is never the mirror's in either, and the walk then reads no file
// for each target it classes.
pub(super) const TREE_DIRS: [&str; 2] = [l7r_text::layout::CLONES, l7r_text::layout::WORKTREES];

// The project's records in the common directory, `<mirror>/.git/l7r-<name>/` (`l7r-reports`, `l7r-handoffs`, `l7r-close-out`, ...) and
// the page runner's `<mirror>/.git/page-sessions/` (each session's `continue.md`, the run logs), are
// no part of the mirror's checkout: every tree shares that directory, and builders and the close-out write their reports there. Read as
// the mirror's, a report would be refused, or moved into the tree's root. Git's own files beside them stay the mirror's.
// PROCESS: SESSION_WRITES_IN_OWN_TREE.records_outside
const RECORDS: [&str; 2] = [".git/l7r-", ".git/page-sessions/"];

fn a_record(path: &str, main: &str) -> bool {
    RECORDS
        .iter()
        .any(|r| path.starts_with(&format!("{main}/{r}")))
}

// The mirror outside its trees' directories (`TREE_DIRS`), a tree ("clone"), elsewhere, or unknown for no path.
// PROCESS: SESSION_WRITES_IN_OWN_TREE.landing_judged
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
