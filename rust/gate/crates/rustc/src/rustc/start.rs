// THE COMMIT A BUILDER'S DELTA IS READ FROM (490 T43, moved from 485 T71): the tree's own start where the pool's registry records one
// (`comments::own_start`, 485 T69), else develop's merge base with HEAD. `l7r-gate rust base` prints it for `make builder-checks`,
// which hands it as `L7R_DELTA_BASE` to spec-lint --touched, process-idents --delta, comment-form --delta and file-scale --delta, and
// `test --reaching` and `test --dependents` read it here (`dependents::base_of`). WHY: 485 T69 mended the comment-only reading alone;
// in b3 on 2026-12-15 (HEAD 2334061e9e), taken on staging's tip past develop, the others still read develop's merge base, and a
// 3-file change read `no file of the delta (155 named)`, other tasks' staged work counted as its own.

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
