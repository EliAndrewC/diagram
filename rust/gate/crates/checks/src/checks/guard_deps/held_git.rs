// No library names the tests' git in memory. `karo_os` named it once, in its test build, and stands under almost every crate: an edit of
// `karo_held_git` compiled them all again, 132 of the builders' 8,066 compile minutes from 2026-12-26 to 2026-12-28 (S2363). Nothing else
// would fail were it named so again. A library asks it through `karo_git_seam`, and a crate's tests name it in `[dev-dependencies]`.
// PROCESS: CRATE_SPLIT_BY_ITS_USERS.answers_named_by_tests

use std::fmt::Write as _;
use std::path::Path;

use super::{dependency_lines, manifests};

const HELD: &str = "karo_held_git";

// The 1-based lines of `text` that make its crate's library depend on [`HELD`], in any table but one for its tests.
fn lines(text: &str) -> Vec<usize> {
    let of_a_library = |table: &str| !table.starts_with("dev");
    dependency_lines(text, of_a_library, |name| name.replace('-', "_") == HELD)
}

// The refusal of each manifest line under `root/rust` that does so; empty where none does.
pub(super) fn told(root: &Path) -> String {
    let mut found = Vec::new();
    manifests(&root.join("rust"), &mut found);
    let mut err = String::new();
    for manifest in &found {
        let text = std::fs::read_to_string(manifest).unwrap_or_default();
        let shown = manifest.strip_prefix(root).unwrap_or(manifest).display();
        for line in lines(&text) {
            let _ = writeln!(err, "guard-deps: {shown}:{line}: a library names {HELD}, so each edit of it compiles this crate and all above it again - name karo_git_seam here, which has the same functions, and {HELD} in [dev-dependencies] with `#[cfg(test)] use {HELD} as _;` in src/lib.rs");
        }
    }
    err
}

#[cfg(test)]
mod tests;
