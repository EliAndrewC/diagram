// Where a place lies, for the walk: the mirror ("main"), a tree ("clone") or elsewhere.

// The mirror's directories that hold its trees, under both layouts the resolver knows (`layout::CLONES`, `layout::WORKTREES`).
// Both are read, whatever layout the registry names: a tree's write is never the mirror's in either, and the walk then reads no file
// for each target it classes.
pub(super) const TREE_DIRS: [&str; 2] = [karo_text::layout::CLONES, karo_text::layout::WORKTREES];

// The project's records in the common directory, `<mirror>/.git/karo-<name>/` (`karo-reports`, `karo-handoffs`, `karo-close-out`, ...) and
// the page runner's `<mirror>/.git/page-sessions/` (each session's `continue.md`, the run logs), are
// no part of the mirror's checkout: every tree shares that directory, and builders and the close-out write their reports there. Read as
// the mirror's, a report would be refused, or moved into the tree's root. Git's own files beside them stay the mirror's. So with a
// tree's own git directory, `<mirror>/.git/worktrees/<tree>/`, where the project keeps that tree's logs and states (`a_trees_record`).
// PROCESS: SESSION_WRITES_IN_OWN_TREE.records_outside
const RECORDS: [&str; 2] = [".git/karo-", ".git/page-sessions/"];

fn a_record(path: &str, main: &str) -> bool {
    RECORDS
        .iter()
        .any(|r| path.starts_with(&format!("{main}/{r}")))
}

// Git's own names in a tree's git directory, those of capitals (`HEAD`, `ORIG_HEAD`, `MERGE_MSG`) aside; each also stands before a dot
// (`index.lock`, `config.worktree`). They are listed, and not the project's, because git's are few and settled while a builder names a
// log as it likes. `logs` is git's record of where the branches stood, no log of the project's.
const GITS_OWN: [&str; 18] = [
    "commondir",
    "config",
    "gc",
    "gitdir",
    "hooks",
    "index",
    "info",
    "locked",
    "logs",
    "modules",
    "objects",
    "packed-refs",
    "rebase-apply",
    "rebase-merge",
    "refs",
    "sequencer",
    "shallow",
    "sharedindex",
];

// Whether a path lies in a tree's git directory under a name that is not git's own: `<mirror>/.git/worktrees/<tree>/<name>`. The
// directory itself is git's. A name known only by its start (`whole` false, or a pattern, `*.log`) is git's where one of git's may
// start so.
// PROCESS: SESSION_WRITES_IN_OWN_TREE.records_outside
fn a_trees_record(path: &str, main: &str, whole: bool) -> bool {
    let Some((_, inside)) = path
        .strip_prefix(&format!("{main}/.git/worktrees/"))
        .and_then(|rest| rest.split_once('/'))
    else {
        return false;
    };
    let first = inside.split('/').next().unwrap_or("");
    let name = first.split(['*', '?', '[', '{']).next().unwrap_or("");
    let known = name == first && (whole || inside.contains('/'));
    let gits = GITS_OWN.iter().any(|own| {
        name == *own || name.starts_with(&format!("{own}.")) || (!known && own.starts_with(name))
    });
    !name.is_empty() && !gits && !name.starts_with(|c: char| c.is_ascii_uppercase())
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
    } else if a_record(path, main) || a_trees_record(path, main, true) {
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
    } else if a_record(start, main) || a_trees_record(start, main, false) {
        Some("elsewhere")
    } else if start.starts_with(&format!("{main}/")) {
        Some("main")
    } else if main.starts_with(start) {
        None
    } else {
        Some("elsewhere")
    }
}
