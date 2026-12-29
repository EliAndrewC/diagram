// PROCESS: WHO_MAY_WRITE_WHERE.git_writes_placed
//
// A builder's STRAY git writes. `karo_tree_walk::tree::written` names the files a command writes and leaves out a directory, so by it alone
// a git write that changes a repository where it runs (`add`, `commit`, `reset`, `init`, every subcommand the walk reads as a write)
// names nothing, and a line after a `cd` that failed is read where the `cd` would have gone. When a `cd` to a scratch directory fails,
// the next line's `git add -A; git commit` commits in the session's clone, and from there a filing can carry those commits to `staging`
// and `develop`.
//
// A PATH BUILT FROM WHAT THE WALK CANNOT READ: a write whose word goes on past its known start in a positional parameter, a name read
// from input or a substitution (`/tmp/x-$1.txt`) names no file either. It is judged by that start, shown as `<start>...`, or it would
// pass wherever it lands. A word whose start is itself unread (`$X/f`) still names nothing.

use std::path::Path;

use karo_text::spelled::program_of;
use karo_tree_walk::tree::walk_judged;
use karo_tree_walk::tree::written::git_args;

// What `cmd`, run where `dir` stands, writes beyond the files `written` names, in two lists, each entry once.
//
// The first holds absolute places: each git write's place where git runs, each directory a file tool names (`rm -r rust`), and, for every
// write after a `cd`, the place it would land if that `cd` failed, where a git tree holds that place or the command removes; there a word read only in part stands as its start. Left out, where it
// is a directory, is the place a make or a Python program runs in, which is no file it names, a redirect's target, which bash refuses, and
// a directory `mkdir` is given, which stands already and is left as it is.
//
// The second holds, as `<start>...`, the start of each file a write names by a word the walk reads only in part.
pub(super) fn stray(cmd: &str, dir: &str, home: &str) -> (Vec<String>, Vec<String>) {
    let walk = walk_judged(cmd, Some(dir).filter(|c| !c.is_empty()), "", home);
    let (mut out, mut begun): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for t in walk.targets.into_iter().filter(|t| t.how != "read") {
        let git = !t.redirect && git_args(&t.head).is_some();
        let runs = t.program.is_some() || program_of(&t.head) == "make";
        let names_dirs = git || !(t.redirect || runs || program_of(&t.head) == "mkdir");
        // a start keeps its `...`, so that `<tree>$n`, which may be another tree, is not taken for a path in `<tree>`; the place a make or
        // a Python program runs in is no file it names
        let start = t.begun.filter(|_| t.redirect || !runs);
        begun.extend(start.filter(|s| !begun.contains(s)));
        let is_dir = |p: &String| Path::new(p).is_dir();
        let own = t
            .path
            .into_iter()
            .filter(|p| names_dirs && (git || is_dir(p)));
        // a failed `cd` harms a tree, or what a removal finds where the shell stood; a file left in `/tmp` by a `mkdir` that failed is neither
        let removes = matches!(program_of(&t.head), "rm" | "rmdir" | "mv");
        let others = t
            .elsewhere
            .into_iter()
            .filter(|p| (removes || in_tree(p)) && (names_dirs || !is_dir(p)));
        for p in own.chain(others).filter(|p| p.starts_with('/')) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    (out, begun)
}

// Whether a git tree holds `path`.
fn in_tree(path: &str) -> bool {
    Path::new(path).ancestors().any(|a| a.join(".git").exists())
}
