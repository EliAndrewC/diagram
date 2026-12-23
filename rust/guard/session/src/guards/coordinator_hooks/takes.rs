// The carries and repairs the coordinator's own tooling sends it to make, passed by name: each is recorded as `passed` in the
// guard log, not as an escape, so that the escape count (`make guard-log GUARD=coordinator`) measures misuse and not what the
// tools asked for. `make file-staged`, for one, can stop at a merge the session is to run.
//
// - `COORDINATOR_ONLY_ORCHESTRATES.tip_takes`: a `git merge` in the coordinator's tree whose every revision names an integration
//   branch (`staging` or `develop`, bare, `heads/` or `refs/heads/`) is the tree taking that tip, not a carry: it puts nothing on
//   any branch but the tree's own, a fast-forward (`--ff-only`, or a plain merge with nothing ahead) included. It is told by
//   name, not by what the revision resolves to: the routes print the name, and a sha or another ref is a carry still asking
//   `CARRY_HERE_OK`.
// - `COORDINATOR_ONLY_ORCHESTRATES.conflict_repairs`: a write whose every held file git lists as unmerged in that tree (`git
//   ls-files -u`, a conflict a merge or pick left) is that conflict's repair, the carry's own escape or pass already recorded; an
//   archive's stays `archive_merge`'s refusal, judged first.

use std::path::Path;

use l7r_tree_walk::tree::written::{discards, written};

// The integration branches whose tip the coordinator's tree takes by the tools' routes.
const TIPS: [&str; 2] = ["staging", "develop"];

// Whether every revision of a merge, `ops`, names an integration branch; false for none.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.tip_takes`
pub(super) fn tip(ops: &[&str]) -> bool {
    !ops.is_empty()
        && ops.iter().all(|o| {
            let name = o
                .strip_prefix("refs/heads/")
                .or_else(|| o.strip_prefix("heads/"))
                .unwrap_or(o);
            TIPS.contains(&name)
        })
}

// The paths git lists as unmerged in `clone`, as the tree names them (`ls-files -u`, which reads the index and refreshes nothing).
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.conflict_repairs`
fn unmerged(clone: &Path) -> Vec<String> {
    let at = clone.to_string_lossy();
    let said = l7r_base::tool::ask(clone, "git", &["-C", &at, "ls-files", "-u", "-z"], "");
    said.out
        .split('\0')
        .filter_map(|e| e.split_once('\t'))
        .map(|(_, p)| p.to_owned())
        .collect()
}

// Whether every one of `rels` (paths as the tree names them) is unmerged in `clone`; false for none.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.conflict_repairs`
pub(super) fn repaired(rels: &[String], clone: &Path) -> bool {
    if rels.is_empty() {
        return false;
    }
    let open = unmerged(clone);
    rels.iter().all(|r| open.contains(r))
}

// The held files the shell command `cmd` writes in `clone`, each as `held_shell` reads it (a spec's, code's or held directory's,
// then any other but a discard), where every one is unmerged: joined for the log, else None.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.conflict_repairs`
pub(super) fn shell_repair(cmd: &str, standing: &str, home: &str, clone: &Path) -> Option<String> {
    let put_back = discards(cmd, standing, home);
    let rels: Vec<String> = written(cmd, standing, home)
        .iter()
        .filter_map(|p| {
            super::held(p, clone)
                .or_else(|| super::held_under(p, clone))
                .or_else(|| {
                    (!put_back.contains(p))
                        .then(|| super::held_edit(p, clone))
                        .flatten()
                })
        })
        .map(|(_, rel)| rel)
        .collect();
    repaired(&rels, clone).then(|| rels.join(" "))
}
