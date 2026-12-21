// PROCESS: WHO_MAY_WRITE_WHERE.git_writes_placed
//
// A builder's STRAY git writes (477 T232): `l7r_tree_walk::tree::written` names the files a command writes and leaves out a directory, so
// a git write that changes a repository where it runs (`add`, `commit`, `reset`, `init`, every subcommand the walk reads as a
// write) named nothing, and a line after a `cd` that failed was read where the `cd` would have gone. WHY: on 2026-12-08 at
// 20:58:52Z 477 T226's builder's `cd <scratch>/477-t226-exp` failed, and its next lines' `git add -A; git commit -qm c` made three
// commits in the session's clone (5245d9d2a7, f6ccbda447, d06ff81ba4), which reached staging and develop by filing and blocked
// every handout (ask:handouts-blocked-stray-test-commits).
// GUARD_EDIT_OK: feature 477 T232 - a builder's git write after a cd that may fail is judged where the shell stood before it

use std::path::Path;

use l7r_base::spelled::program_of;
use l7r_tree_walk::tree::walk_judged;
use l7r_tree_walk::tree::written::git_args;

// The places `cmd`, run where `dir` stands, writes beyond the files `written` names: each git write's place where git runs, each
// directory a file tool names (490 T73: `rm -r rust`, `cp x <clone>/rust` in the clone passed), and every write's place had a `cd`
// before it failed, each absolute and once. Left out, where it is a directory: the place a make or a Python program runs in, which
// is no file it names, and a redirect's target, which bash refuses.
pub(super) fn stray(cmd: &str, dir: &str, home: &str) -> Vec<String> {
    let walk = walk_judged(cmd, Some(dir).filter(|c| !c.is_empty()), "", home);
    let mut out: Vec<String> = Vec::new();
    for t in walk.targets.into_iter().filter(|t| t.how != "read") {
        let git = !t.redirect && git_args(&t.head).is_some();
        let runs = t.program.is_some() || program_of(&t.head) == "make";
        let names_dirs = git || !(t.redirect || runs);
        let is_dir = |p: &String| Path::new(p).is_dir();
        let own = t
            .path
            .into_iter()
            .filter(|p| names_dirs && (git || is_dir(p)));
        let others = t.elsewhere.into_iter().filter(|p| names_dirs || !is_dir(p));
        for p in own.chain(others).filter(|p| p.starts_with('/')) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}
