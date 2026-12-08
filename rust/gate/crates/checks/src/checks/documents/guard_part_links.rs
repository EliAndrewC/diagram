//! Each relative link of a part of `docs/guidance/process/guards/` resolves from the part's own directory (feature 481 T11, plan D24).
//!
//! 481 T01 split `docs/guards.md` into `docs/guidance/process/guards/NN-*.md` with its lines unchanged, so each of its 89 relative links, written for
//! `docs/`, resolved one level off and reached no file, and no check resolved a part's links to catch it. A standing directory
//! resolves: D24's fallback for a deleted file's target may point at the nearest directory of its old path.

use std::path::Path;

use super::{files_in, re, read, rel, root};

/// The directory whose files are checked, the index among them (D24: the task line's reach, `docs/guidance/process/guards/` alone).
const PARTS: &str = "docs/guidance/process/guards";

/// A markdown link's target: what stands between `](` and the next `)`.
const LINK: &str = r"\]\(([^)]*)\)";

/// A target that is not a relative path: an absolute path, an anchor within the file, or a URL (`https:`, `mailto:`).
const NOT_RELATIVE: &str = r"^(?:/|#|[A-Za-z][A-Za-z0-9+.-]*:)";

/// Each relative link target in each file of `docs/guidance/process/guards/` under `root` that resolves to no file or directory from that file's own
/// directory, as `<file>:<line>: <target> ...`, naming its fix.
fn dead(root: &Path) -> Vec<String> {
    let (link, not_relative) = (re(LINK), re(NOT_RELATIVE));
    let mut out = Vec::new();
    for part in files_in(&root.join(PARTS), ".md") {
        let at = part.parent().unwrap_or(root);
        for (n, line) in read(&part).lines().enumerate() {
            for caps in link.captures_iter(line).map_while(Result::ok) {
                let target = &caps[1];
                let path = target.split('#').next().unwrap_or_default();
                if path.is_empty()
                    || not_relative.is_match(target).unwrap_or(true)
                    || at.join(path).exists()
                {
                    continue;
                }
                out.push(format!("{}:{}: {target} resolves to no file from {PARTS}/ - a part's link resolves from its own directory; give a target written for docs/ one more ../ level", rel(&part, root), n + 1));
            }
        }
    }
    out
}

#[test]
fn every_guard_part_link_resolves() {
    assert_eq!(dead(&root()), Vec::<String>::new());
}

#[test]
fn a_target_written_for_docs_is_caught() {
    let dir = crate::checks::scratch("guard-part-links");
    crate::checks::tests::put(&dir, "docs/guidance/process/worktrees.md", "");
    std::fs::create_dir_all(dir.join("rust/guard")).unwrap();
    crate::checks::tests::put(
        &dir,
        "docs/guidance/process/guards/01-guard-table.md",
        "| a | [w](worktrees.md#top) [r](../rust/guard/) [u](https://x.org/) [h](#here) [abs](/etc) []() |\n\
         | b | [w](../worktrees.md) [r](../../../../rust/guard/) [f](../worktrees.md#top) |\n",
    );
    crate::checks::tests::put(
        &dir,
        "docs/guidance/process/guards/CLAUDE.md",
        "[part](01-guard-table.md)\n",
    );
    assert_eq!(
        dead(&dir),
        [
            "docs/guidance/process/guards/01-guard-table.md:1: worktrees.md#top resolves to no file from docs/guidance/process/guards/ - a part's link resolves from its own directory; give a target written for docs/ one more ../ level",
            "docs/guidance/process/guards/01-guard-table.md:1: ../rust/guard/ resolves to no file from docs/guidance/process/guards/ - a part's link resolves from its own directory; give a target written for docs/ one more ../ level",
        ]
    );
}
