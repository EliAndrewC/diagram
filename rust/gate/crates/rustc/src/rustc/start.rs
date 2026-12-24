// THE COMMIT A BUILDER'S DELTA IS READ FROM: the tree's own start where the pool's registry records one (`comments::own_start`),
// else develop's merge base with HEAD. A tree can be taken on staging's tip past develop, and read from develop's merge base other
// tasks' staged work would count as its own. `l7r-gate rust base` prints the commit for `make builder-checks`, which hands it as
// `L7R_DELTA_BASE` to its checks that read a delta, and `test --reaching` reads it here ([`base_of`]).

use std::path::Path;

// The step's name: `l7r-gate rust base`.
pub(super) const STEP: &str = "base";

// The commit the tree's delta is read from: its own start, else develop's merge base with HEAD; none where neither is.
pub(super) fn of(root: &Path) -> Option<String> {
    let develop = || {
        Some(crate::plan::git_line(
            root,
            &["merge-base", "develop", "HEAD"],
        ))
    };
    super::comments::own_start(root)
        .or_else(develop)
        .filter(|b| !b.trim().is_empty())
}

// The commit a builder's change is taken from: [`of`]'s, or HEAD itself where there is none.
pub(super) fn base_of(root: &Path) -> String {
    of(root).unwrap_or_else(|| "HEAD".to_owned())
}

// `rust base`: that commit on stdout, an empty line where there is none; any word after the step is a usage error (exit 2).
pub(super) fn run(root: &Path, args: &[String]) -> crate::Reply {
    if !args.is_empty() {
        return crate::Reply {
            stdout: String::new(),
            stderr: "usage: l7r-gate rust base - prints the commit the tree's delta is read from: its own start in the builder pool, else develop's merge base with HEAD (490 T43)\n".to_owned(),
            code: 2,
        };
    }
    crate::Reply {
        stdout: format!("{}\n", of(root).unwrap_or_default()),
        stderr: String::new(),
        code: 0,
    }
}
