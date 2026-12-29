// The carry's scratch work in git's object store, run by the carry's actors: a scratch index's calls, the compile check of a tree
// taken hunk by hunk, and the fix-up's delta with the ejected files taken out. [`restored`], what a file of the parent puts back,
// reads text alone, so that it can be tested without git.

use std::path::Path;

use super::git;

// `git -C dir args` against the index file `index` (a scratch index, so no work tree or real index moves): the exit code and stdout.
pub(super) fn indexed(dir: &Path, index: &Path, args: &[&str]) -> (Option<i32>, String) {
    karo_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .env("GIT_INDEX_FILE", index)
            .args(args),
    )
    .map_or((None, String::new()), |o| {
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        )
    })
}

// The paths of a carried tree that its compile check reads: the Makefile and its pieces for `rust-compiles`, the script it runs and the build slot
// that script takes, the crates, and the pins that `rust/embed` compiles in.
const CHECKED: &[&str] = &[
    "Makefile",
    "scripts/make",
    "rust",
    "scripts/container",
    "scripts/gates/rust-compiles.sh",
    "scripts/hooks/lib/build-slot.sh",
    "scripts/hooks/lib/build-slot-pool.sh",
];

// A carry taken hunk by hunk must compile. The carry works in git's object store with no work tree, so a fix-up whose conflicted
// hunks were left at `staging`'s side could otherwise reach `staging` half applied and turn the correctness tier red there.
//
// `tree`'s [`CHECKED`] paths are checked out in a scratch repository, and the crates of `delta`'s `.rs` files are checked there by
// `make rust-compiles`: Ok where they build or there are none, else why, for the fix-up to be kept. The repository is always named
// `<clone>-carry`, so that its `rust-compiles` keeps one cargo target of its own, the dependencies still built from the last check.
pub(super) fn builds(clone: &Path, tree: &str, delta: &str) -> Result<(), String> {
    use crate::run::snapshot_base::hunks::{crates_of, rust_compiles};
    let dir = karo_os::tempdir::TempDir::new("karo-lane-carry-compiles");
    let name = clone
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let root = dir.path().join(format!("{name}-carry"));
    let index = dir.path().join("index");
    let ready = std::fs::create_dir_all(&root).is_ok()
        && git(&root, &["init", "-q"]).0 == Some(0)
        && CHECKED.iter().all(|p| checked_in(clone, &index, tree, p))
        && indexed(
            clone,
            &index,
            &[
                "checkout-index",
                "-a",
                &format!("--prefix={}/", root.display()),
            ],
        )
        .0 == Some(0);
    let files = git(
        clone,
        &["diff-tree", "--no-commit-id", "--name-only", "-r", delta],
    )
    .1;
    let crates = crates_of(&root, &files);
    if ready && rust_compiles(&root, &crates, clone) {
        return Ok(());
    }
    Err(format!(
        "its carry onto staging, taken hunk by hunk, does not compile (make rust-compiles CRATE=\"{}\")",
        crates.join(" ")
    ))
}

// `tree`'s path `p` (a directory or a file) put in the scratch `index`: true where it is, or `tree` has no such path.
fn checked_in(clone: &Path, index: &Path, tree: &str, p: &str) -> bool {
    let at = format!("{tree}:{p}");
    match git(clone, &["cat-file", "-t", &at]).1.trim() {
        "tree" => {
            let prefix = format!("--prefix={p}/");
            indexed(clone, index, &["read-tree", &prefix, &at]).0 == Some(0)
        }
        "blob" => {
            let entry = git(clone, &["ls-tree", tree, "--", p]).1;
            let m: Vec<&str> = entry.split_whitespace().collect();
            m.len() > 2 && {
                let info = format!("{},{},{p}", m[0], m[2]);
                indexed(
                    clone,
                    index,
                    &["update-index", "--add", "--cacheinfo", &info],
                )
                .0 == Some(0)
            }
        }
        _ => true,
    }
}

// What a file `f` of the fix-up's parent puts back in the scratch index, from its `ls-tree` `entry`: its `--cacheinfo` (mode, blob,
// path), or None where the parent lacks it (the file then removed).
pub(super) fn restored(entry: &str, f: &str) -> Option<String> {
    let (m, _) = entry.split_once('\t')?;
    let m: Vec<&str> = m.split_whitespace().collect();
    (m.len() == 3).then(|| format!("{},{},{f}", m[0], m[2]))
}

// The fix-up `commit`'s delta with `files` taken out: a commit on its parent whose tree is the commit's but for `files`, which are
// the parent's. None where nothing is left outside them or git fails.
pub(super) fn outside(clone: &Path, commit: &str, files: &[String]) -> Option<String> {
    let parent = format!("{commit}^");
    let dir = karo_os::tempdir::TempDir::new("karo-lane-carry-outside");
    let index = dir.path().join("index");
    (indexed(clone, &index, &["read-tree", commit]).0 == Some(0)).then_some(())?;
    for f in files {
        let entry = git(clone, &["ls-tree", &parent, "--", f]).1;
        let rc = match restored(&entry, f) {
            Some(info) => {
                indexed(
                    clone,
                    &index,
                    &["update-index", "--add", "--cacheinfo", &info],
                )
                .0
            }
            None => indexed(clone, &index, &["update-index", "--force-remove", "--", f]).0,
        };
        (rc == Some(0)).then_some(())?;
    }
    let (rc, tree) = indexed(clone, &index, &["write-tree"]);
    let tree = tree.trim();
    let was = git(clone, &["rev-parse", &format!("{parent}^{{tree}}")]).1;
    (rc == Some(0) && tree != was.trim()).then_some(())?;
    let (rc, made) = git(
        clone,
        &["commit-tree", tree, "-p", &parent, "-m", "outside"],
    );
    (rc == Some(0)).then(|| made.trim().to_owned())
}
