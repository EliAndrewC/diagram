// The clone's GitHub credential file, copied into each tree the pool makes. The container's credential helper reads it from the git
// directory of the tree a command runs in, which in a linked worktree is `<common>/worktrees/<name>`, never the clone's own `.git`.
// Without the copy a plain `git push` from a pool tree finds no file there and fails with `could not read Username`. A tree that has a
// file of its own keeps it, and a clone with none gives none. The file's text never goes into a message or a log.

use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use super::tree_git_dir;

// The file the credential helper reads in a git directory.
pub const FILE: &str = "github-credentials";

// The clone's file (in its git common directory `common`) copied into `tree`'s own git directory, mode 600, where the clone has a
// non-empty one and that directory none of its own; whether it was copied. The clone itself is never its own copy's target.
pub(crate) fn carry(common: &Path, tree: &Path) -> bool {
    let from = common.join(FILE);
    let Ok(bytes) = std::fs::read(&from) else {
        return false;
    };
    let Ok(dir) = tree_git_dir(tree) else {
        return false;
    };
    if bytes.is_empty() || dir == common {
        return false;
    }
    // create_new: a tree's own file is left as it stands, and the copy is never readable by another user, not even for a moment
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(dir.join(FILE))
        .and_then(|mut f| f.write_all(&bytes))
        .is_ok()
}

// [`carry`], and the note line it is said by where it copied.
pub fn note(common: &Path, tree: &Path) -> String {
    if carry(common, tree) {
        format!(
            "builder-tree: the clone's {FILE} copied into {}'s git directory (mode 600), for a push from it\n",
            tree.display()
        )
    } else {
        String::new()
    }
}
