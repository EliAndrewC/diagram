// The files git neither tracks nor ignores, from one reader: every check, guard and hand-in that asks which files are new asks here, not
// `git ls-files --others`.
//
// `ls-files --others` opens every directory of the tree, one after another, each time it is asked. `git status` reads the index's
// untracked cache (`core.untrackedCache`, which `make builder-tree` sets) and opens only the directories that changed since. It looks at
// the tracked files too, but at many at once, and the `git diff` that most callers ask beside it needs them as well. On trees not read
// lately, on a busy disk, `ls-files` took 26 to 91 s and `status` 1 to 11 s.
//
// `status` uses that cache only where it is asked of the whole tree, with no path, and names a directory holding no tracked file once
// (`--untracked-files=normal`). So it is always asked so here, the paths a caller needs picked from its answer, and the directories it
// names listed by one `ls-files` of those alone.
//
// Inside [`held`] a tree is scanned once and answered from memory after. Outside it every ask scans, since a hand-in or a filing adds
// files between two of its asks. An answer is never kept past its process.
//
// A TREE READ ONCE FOR MANY PROCESSES: `make builder-checks` writes all its tree holds as one git tree (`builder-green.sh tree`) and hands
// that to each check beside it in [`READ`]. A scan and a diff ([`since`]) then compare what git holds and look at no file of the disk:
// 0.02 processor seconds for 0.4, and 0.03 for 0.3. It is taken only for the tree it names, so a repository of a test's is
// scanned as ever; whoever writes a file hands on a new one, or none.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use karo_os::tool::command;

// What one scan finds: the files git does not track, and the tracked ones whose work tree differs from the index - none said (`None`)
// where `status` was not asked.
type Scan = (Vec<String>, Option<Vec<String>>);

// Each tree's scan while held (`None`: git could not say).
type Scans = HashMap<PathBuf, Option<Scan>>;

thread_local! {
    static HELD: RefCell<Option<Scans>> = const { RefCell::new(None) };
    // The scans this thread made, for the tests of every crate that asks here.
    // PROCESS: NONE - a test-only counter, no process decision lies behind it.
    static SCANS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// The variable a tree's reading is handed in: git's id of the tree, a space and the path of the work tree it was read from.
pub const READ: &str = "KARO_TREE_READ";

thread_local! {
    // A reading given on this thread, in place of [`READ`]'s.
    static GIVEN: RefCell<Option<String>> = const { RefCell::new(None) };
}

// `f` run with the reading `said`, worded as [`READ`]'s, on this thread only: for a run that takes it for one part of its work, and whose
// child processes must not.
pub fn given<T>(said: &str, f: impl FnOnce() -> T) -> T {
    let prior = GIVEN.with(|g| g.borrow_mut().replace(said.to_owned()));
    let out = f();
    GIVEN.with(|g| *g.borrow_mut() = prior);
    out
}

// Git's id of all that the tree at `root` holds, its new files too, where a reading of that very tree was handed on.
#[must_use]
pub fn read_tree(root: &Path) -> Option<String> {
    let said = GIVEN.with(|g| g.borrow().clone());
    let said = said.or_else(|| std::env::var(READ).ok())?;
    let (tree, at) = said.split_once(' ').filter(|(tree, _)| !tree.is_empty())?;
    let ours = root.join(".git").exists()
        && Path::new(at).canonicalize().ok()? == root.canonicalize().ok()?;
    // one git does not hold would fail each diff, and a caller that reads no answer as no change would pass
    let held = || git_z(root, &["cat-file", "-e", tree]).is_some();
    (ours && held()).then(|| tree.to_owned())
}

// What `git diff` is to compare for the change of the work tree at `root` since `base`: that commit alone, or it and the tree read.
// Against the tree read, a file git does not track is in the diff, as an added one; a caller that adds [`files`] to it takes each once.
#[must_use]
pub fn since(root: &Path, base: &str) -> Vec<String> {
    let mut sides = vec![base.to_owned()];
    sides.extend(read_tree(root));
    sides
}

// Ends the outermost hold, a panic's unwinding included.
struct Release;

impl Drop for Release {
    fn drop(&mut self) {
        HELD.with(|h| *h.borrow_mut() = None);
    }
}

// `f`'s value, each tree scanned once during it; inside a hold, `f` joins it. Hold only a call that adds and removes no file.
pub fn held<T>(f: impl FnOnce() -> T) -> T {
    let _release = begin();
    f()
}

// The outermost hold begun, and its release; none inside a hold. Not generic: coverage counts a generic function once for each type it
// is used with, and would call the nested hold's return a line that no test reaches for most of them.
fn begin() -> Option<Release> {
    if HELD.with(|h| h.borrow().is_some()) {
        return None;
    }
    HELD.with(|h| *h.borrow_mut() = Some(Scans::new()));
    Some(Release)
}

// This thread's scans since the last call; the count is cleared. For tests.
#[must_use]
pub fn scans() -> usize {
    SCANS.with(|n| n.replace(0))
}

// `git -C <root> <args>`'s NUL-separated output, or None where git refused.
fn git_z(root: &Path, args: &[&str]) -> Option<Vec<String>> {
    let mut git = command("git");
    let said = karo_os::spawn::output(git.arg("-C").arg(root).args(args)).ok()?;
    said.status.success().then(|| {
        String::from_utf8_lossy(&said.stdout)
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect()
    })
}

// The untracked files `paths` hold, one by one; all of `root`'s with none named.
fn listed(root: &Path, paths: &[&str]) -> Option<Vec<String>> {
    let scan = ["ls-files", "-z", "--others", "--exclude-standard", "--"];
    git_z(root, &[&scan, paths].concat())
}

// [`scan`]'s answer from the tree `read`, none where git does not hold it: a file there that the index lacks is new, and any other that
// differs has moved.
fn scan_of(root: &Path, read: &str) -> Option<Scan> {
    let index = [
        "diff",
        "--cached",
        "-z",
        "--name-status",
        "--no-renames",
        read,
    ];
    let said = git_z(root, &index)?;
    let (mut new, mut moved) = (Vec::new(), Vec::new());
    for row in said.chunks_exact(2) {
        let to = if row[0] == "D" { &mut new } else { &mut moved };
        to.push(row[1].clone());
    }
    // a path in conflict has more rows than one
    for paths in [&mut new, &mut moved] {
        paths.sort();
        paths.dedup();
    }
    Some((new, Some(moved)))
}

fn scan(root: &Path) -> Option<Scan> {
    SCANS.with(|n| n.set(n.get() + 1));
    if let Some(found) = read_tree(root).and_then(|read| scan_of(root, &read)) {
        return Some(found);
    }
    // `status` names paths from the tree's top wherever it is asked, so below the top `ls-files` answers, naming them from `root`
    if !root.join(".git").exists() {
        return listed(root, &[]).map(|new| (new, None));
    }
    let status = [
        "status",
        "--porcelain",
        "-z",
        "--no-renames",
        "--untracked-files=normal",
    ];
    let said = git_z(root, &status)?;
    // a row is two letters, a space and a path, the second letter what the work tree did to the index's file
    let changed = said
        .iter()
        .filter(|row| !matches!(row.as_bytes().get(1), Some(b' ' | b'?')));
    let changed = Some(changed.map(|row| row[3..].to_owned()).collect());
    let new = said.iter().filter_map(|row| row.strip_prefix("?? "));
    let (dirs, mut files): (Vec<String>, Vec<String>) =
        new.map(str::to_owned).partition(|p| p.ends_with('/'));
    if !dirs.is_empty() {
        // `./` first, so a name opening with git's `:` is a path still
        let dirs: Vec<String> = dirs.iter().map(|d| format!("./{d}")).collect();
        let dirs: Vec<&str> = dirs.iter().map(String::as_str).collect();
        files.extend(listed(root, &dirs)?);
    }
    files.sort();
    files.dedup();
    Some((files, changed))
}

// Every file of the tree whose top is `root` that git neither tracks nor ignores, sorted, by its path from there; None where git
// cannot say (no repository).
#[must_use]
pub fn files(root: &Path) -> Option<Vec<String>> {
    scanned(root).map(|(new, _)| new)
}

// Every file of the tree whose content the index does not hold: [`files`], and the tracked ones edited or deleted since they were added.
// The scan's own `status` names both, so git looks at the tracked files once; where it could not say, `ls-files` is asked for them, since
// a caller told of no edit would take an edited file for its old text.
#[must_use]
pub fn moved(root: &Path) -> Vec<String> {
    let (mut new, changed) = scanned(root).unwrap_or_default();
    let ask = || git_z(root, &["ls-files", "-z", "--modified"]).unwrap_or_default();
    new.extend(changed.unwrap_or_else(ask));
    new
}

// The tree's scan: the one held, or one made now.
fn scanned(root: &Path) -> Option<Scan> {
    let kept = HELD.with(|h| h.borrow().as_ref().and_then(|s| s.get(root).cloned()));
    kept.unwrap_or_else(|| {
        let found = scan(root);
        HELD.with(|h| {
            if let Some(scans) = h.borrow_mut().as_mut() {
                scans.insert(root.to_owned(), found.clone());
            }
        });
        found
    })
}

// Whether `path` is one git would take for one of `specs`: a file or directory by its name, or a name with one `*`, which stands for
// anything, a `/` too (`*.rs`). None named takes every path.
fn taken(specs: &[&str], path: &str) -> bool {
    specs.is_empty()
        || specs.iter().any(|spec| match spec.split_once('*') {
            Some((head, tail)) => {
                path.len() >= head.len() + tail.len()
                    && path.starts_with(head)
                    && path.ends_with(tail)
            }
            None => path
                .strip_prefix(spec.trim_end_matches('/'))
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/')),
        })
}

// [`files`] under `specs` ([`taken`]); none where git cannot say.
#[must_use]
pub fn under(root: &Path, specs: &[&str]) -> Vec<String> {
    let mut found = files(root).unwrap_or_default();
    found.retain(|p| taken(specs, p));
    found
}

// [`files`] a line each, as `git ls-files --others` prints them, for a caller that adds them to a diff's names.
#[must_use]
pub fn lines(root: &Path) -> String {
    let found = files(root).unwrap_or_default();
    found.iter().map(|p| format!("{p}\n")).collect()
}

// Every file under `specs` ([`taken`]), tracked, which the index names with no look at the disk, or untracked: sorted, each once; None
// where git cannot say.
#[must_use]
pub fn with_tracked(root: &Path, specs: &[&str]) -> Option<Vec<String>> {
    let tracked = ["ls-files", "-z", "--cached", "--"];
    let mut found = git_z(root, &[&tracked, specs].concat())?;
    found.extend(files(root)?.into_iter().filter(|p| taken(specs, p)));
    found.sort();
    found.dedup();
    Some(found)
}

#[cfg(test)]
mod tests;
