// What is left to apply after a handout stopped in conflict.
//
// Where a change before the last stops the handout in conflict, the changes after it are not applied, because `git cherry-pick -n`
// picks nothing over unmerged paths. They are written to a file in the tree's git directory instead, one command a line, each
// `--stacked` over what the earlier ones left staged, for the builder to run in order once the conflict is resolved and added. The
// handout's own line names the file.
//
// The file belongs to one hold. Every handout clears it before it applies anything (`builder_tree`'s `warm_work`), whatever it then
// applies, so that an old file does not name another handout's changes; a tree made new has none. Within the hold a later writer (a
// grown repair, a tree held again) adds to what stands ([`write`]), because the changes named there are still to be applied.
//
// Every change named there is logged `builds-on`, so the hold's done supersedes its ref whether or not the builder ran its line,
// and a skipped line would lose the change altogether. So while the file stands, the hand-in is refused where a named change has a
// file outside `specs/` that the tree leaves unchanged against HEAD ([`unapplied`]). To leave a change out on purpose, the builder
// removes the file and says so in MSG.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_queue::builder_queue::repairs;

use crate::builder_tree;

// The file's name in the tree's git directory.
const REST: &str = "karo-rest";

// Where `tree`'s rest is written.
//
// # Errors
//
// Git could not name the tree's git directory ([`builder_tree::tree_git_dir`]).
pub fn path(tree: &Path) -> Result<PathBuf, String> {
    Ok(builder_tree::tree_git_dir(tree)?.join(REST))
}

// `tree`'s rest removed, where one stands.
pub fn clear(tree: &Path) {
    if let Ok(at) = path(tree) {
        let _ = std::fs::remove_file(at);
    }
}

// The changes `tree`'s rest names, in its order; none where no rest stands.
pub fn standing(tree: &Path) -> Vec<String> {
    let lines = path(tree).and_then(|at| std::fs::read_to_string(at).map_err(|e| e.to_string()));
    let lines = lines.unwrap_or_default();
    let named = lines.lines().filter_map(|l| l.rsplit_once("COMMIT="));
    named.map(|(_, sha)| sha.trim().to_owned()).collect()
}

// The refusal of a hand-in from `tree` while its rest stands and a change it names is not in the tree (this file's opening
// comment); `changed` is the tree's paths against HEAD. None where no rest stands or every change is there.
#[must_use]
pub fn unapplied(tree: &Path, changed: &[(String, String)]) -> Option<String> {
    // where no git directory is named, the hand-in's own ask for it (`unfit`) has refused already
    let at = path(tree).ok()?;
    let lines = std::fs::read_to_string(&at).ok()?;
    let held = |f: &str| changed.iter().any(|(_, p)| p == f);
    for line in lines.lines().filter(|l| !l.trim().is_empty()) {
        let sha = line.rsplit_once("COMMIT=").map_or(line, |(_, s)| s).trim();
        let (_, files, _) = super::git(
            tree,
            &["diff-tree", "--no-commit-id", "--name-only", "-r", sha],
        );
        let missing: Vec<&str> = files
            .lines()
            .filter(|f| !f.is_empty() && !f.starts_with("specs/") && !held(f))
            .collect();
        if !missing.is_empty() {
            return Some(format!("builder-done: refused - nothing done: the integrate repair's rest {} stands and its change {} is not in the tree ({} unchanged): its done would supersede the change's ref and drop it. Run each line of the file in {} in order (`{line}`), resolve and `git add`, then run this again; a change left out on purpose: remove the file and say why in MSG's Decisions\n", at.display(), sha.get(..10).unwrap_or(sha), missing.join(", "), tree.display()));
        }
    }
    None
}

// Adds `new` to `tree`'s rest, after what stands there and each change once, one `make carry-stacked` line a change
// (`repairs::rest_line`), and returns what to say of the whole.
// The line goes through make because a guard refuses the binary's own command to a builder.
// PROCESS: REPAIR_TREE_AT_ITS_REF.conflict_handed_out
#[must_use]
pub fn write(tree: &Path, new: &[String]) -> String {
    let mut rest = standing(tree);
    for sha in new {
        if !rest.contains(sha) {
            rest.push(sha.clone());
        }
    }
    let lines = rest.iter().fold(String::new(), |mut all, sha| {
        let _ = writeln!(all, "{}", repairs::rest_line(sha));
        all
    });
    let short: Vec<&str> = rest.iter().map(|s| s.get(..10).unwrap_or(s)).collect();
    let mut said = String::new();
    let at = match path(tree) {
        Ok(at) => at,
        Err(e) => {
            let _ = writeln!(said, "builder-tree: not applied yet, and not written ({e}) - once the conflict is resolved and added, run in the tree in order:\n{lines}", );
            return said;
        }
    };
    let _ = std::fs::write(&at, lines);
    let _ = writeln!(said, "builder-tree: not applied yet, to apply stacked once the conflict is resolved and added: {} ({}) - one line a change, run in the tree in order", at.display(), short.join(" "));
    said
}
