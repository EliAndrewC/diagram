// A tree's held paths: what bringing a tree to a target would lose. A git that did not start holds the tree rather than reading as
// nothing held.

use std::path::Path;

use super::text;

// The uncommitted paths of `tree` whose content is not `target`'s: what bringing it to `target` would lose ([`held_of`]).
pub fn held(tree: &Path, target: &str) -> Vec<String> {
    let status = crate::git_out(
        tree,
        &["status", "--porcelain", "--no-renames", "-uall", "-z"],
    );
    held_of(status, &|p| {
        differs(
            &crate::git_out(tree, &["hash-object", "--", p]),
            &crate::git_out(
                tree,
                &["rev-parse", "-q", "--verify", &format!("{target}:{p}")],
            ),
        )
    })
}

// Whether a path's blob `here` is not its blob `there`. A read that did not start tells no sameness, so the path is held: two unstarted
// reads would else compare as the same empty text, and the path as nothing to lose.
pub(super) fn differs(
    here: &std::io::Result<std::process::Output>,
    there: &std::io::Result<std::process::Output>,
) -> bool {
    match (here, there) {
        (Ok(h), Ok(t)) => text(&h.stdout) != text(&t.stdout),
        _ => true,
    }
}

// [`held`]'s answer from its `git status` and its test of one path, `differs`. A status that did not start (its tries spent,
// `l7r_base::spawn`) is one line saying so in place of the paths. Read as an empty status, it would let a handout check the tree out
// over a parked task's work, and a release move it.
pub(super) fn held_of(
    status: std::io::Result<std::process::Output>,
    differs: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    match status {
        Err(e) => vec![format!(
            "(git status did not start: {e} - its paths unread, so the tree is held)"
        )],
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .split('\0')
            .filter_map(|e| e.get(3..))
            .filter(|p| differs(p))
            .map(str::to_owned)
            .collect(),
    }
}
