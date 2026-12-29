// The close-out's own work, asked its scope before the close-out is recorded. A close-out task edits in a held tree and commits
// nothing, so the commits [`super::scope`] reads hold none of what its fix rounds wrote: another decision's directory or a Rust file
// changed there would be recorded, and refused only by the hand-in after it.

use std::fs::File;
use std::path::Path;
use std::process::Command;

use karo_gate_plan::plan;
use karo_os::tempdir::TempDir;

// Each file that what `root` holds uncommitted changes out of the scope of the close-out task `own` (the feature it stands in, and
// its id), as the hand-in refuses it ([`super::scope_at_hand_in`]). Work that cannot be read is a refusal, never a clear.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.scope_asked_at_hand_in
pub(super) fn refusals(root: &Path, (home, own): &(String, String)) -> Vec<String> {
    let dir = plan::resolve_feature(home, root).unwrap_or_default();
    let said = work(root).map_or_else(
        || vec!["the work's scope could not be read (git write-tree)".to_owned()],
        |tree| super::scope_at_hand_in(root, &dir, ("HEAD", &tree), own),
    );
    said.into_iter()
        .map(|w| format!("{own}'s work, uncommitted in {}: {w}", root.display()))
        .collect()
}

// The git tree of all `root` holds now, new files too, written through a copy of its index, its own untouched; none where git cannot.
fn work(root: &Path) -> Option<String> {
    let path = ["rev-parse", "--path-format=absolute", "--git-path", "index"];
    let own = git(root, None, &path)?;
    let scratch = TempDir::new("close-out-index");
    let index = scratch.path().join("index");
    std::fs::copy(&own, &index).ok()?;
    // the index's own time is kept: git reads a file again only where the index is no newer than it, so a newer copy would hide an
    // edit of the same size made in the clock tick the index was written in
    let at = std::fs::metadata(&own).and_then(|m| m.modified()).ok()?;
    let copy = File::options().write(true).open(&index).ok()?;
    copy.set_modified(at).ok()?;
    git(root, Some(&index), &["add", "-A"])?;
    git(root, Some(&index), &["write-tree"])
}

// `git <args>` in `root`, on the index at `index` where one is given: its output, none where it failed.
fn git(root: &Path, index: Option<&Path>, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(root).args(args);
    if let Some(index) = index {
        cmd.env("GIT_INDEX_FILE", index);
    }
    let out = karo_os::spawn::output(&mut cmd).ok()?;
    let said = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    out.status.success().then_some(said)
}
