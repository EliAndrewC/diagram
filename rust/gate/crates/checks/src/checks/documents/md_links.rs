//! Each relative link of a `.md` file under `docs/` or `pool/` resolves from the file's own directory (feature 484 T24, widening 481
//! T11's check of `docs/guidance/process/guards/`, plan D24, to every guidance page and pool note).
//!
//! 481 T01 split `docs/guards.md` into `docs/guidance/process/guards/NN-*.md` with its lines unchanged, so each of its 89 relative links,
//! written for `docs/`, resolved one level off; 481 T11 checked that directory alone. 484 T13's move of the guidance pages into
//! `docs/guidance/` then found six more dead links outside it (2026-12-08, this check's first run: two in `docs/guidance/maps/buildings.md`
//! to the deleted Python `compound_kinds/`, two `history.md` links one `../` short, two pool notes to the deleted `pack_audit/`). A
//! standing directory resolves: D24's fallback for a deleted file's target may point at the nearest directory of its old path.

use std::path::Path;

use super::{files_under, re, read, rel, root};

/// The directories whose `.md` files are checked, at every depth: the guidance and process pages, and the pool's notes.
const TREES: [&str; 2] = ["docs", "pool"];

/// A markdown link's target: what stands between `](` and the next `)`.
const LINK: &str = r"\]\(([^)]*)\)";

/// A target that is not a relative path: an absolute path, an anchor within the file, or a URL (`https:`, `mailto:`).
const NOT_RELATIVE: &str = r"^(?:/|#|[A-Za-z][A-Za-z0-9+.-]*:)";

/// Each relative link target in each `.md` file under `docs/` and `pool/` of `root` that resolves to no file or directory from that
/// file's own directory, as `<file>:<line>: <target> ...`, naming its fix.
fn dead(root: &Path) -> Vec<String> {
    let (link, not_relative) = (re(LINK), re(NOT_RELATIVE));
    let mut out = Vec::new();
    for page in TREES.iter().flat_map(|t| files_under(&root.join(t), ".md")) {
        let at = page.parent().unwrap_or(root);
        for (n, line) in read(&page).lines().enumerate() {
            for caps in link.captures_iter(line).map_while(Result::ok) {
                let target = &caps[1];
                let path = target.split('#').next().unwrap_or_default();
                if path.is_empty()
                    || not_relative.is_match(target).unwrap_or(true)
                    || at.join(path).exists()
                {
                    continue;
                }
                out.push(format!("{}:{}: {target} resolves to no file from the page's own directory - repoint it at the file's present path, counting the ../ levels from this page, or drop the link where the file is gone", rel(&page, root), n + 1));
            }
        }
    }
    out
}

#[test]
fn every_relative_md_link_under_docs_and_pool_resolves() {
    assert_eq!(dead(&root()), Vec::<String>::new());
}

#[test]
fn a_link_one_level_off_or_to_a_deleted_file_is_caught() {
    let dir = crate::checks::scratch("md-links");
    crate::checks::tests::put(&dir, "docs/guidance/process/worktrees.md", "");
    crate::checks::tests::put(&dir, "tests/hooks/test-x.sh", "");
    std::fs::create_dir_all(dir.join("rust/guard")).unwrap();
    crate::checks::tests::put(
        &dir,
        "docs/guidance/process/guards/01-guard-table.md",
        "| a | [w](worktrees.md#top) [r](../rust/guard/) [u](https://x.org/) [h](#here) [abs](/etc) []() |\n\
         | b | [w](../worktrees.md) [r](../../../../rust/guard/) [f](../worktrees.md#top) |\n",
    );
    crate::checks::tests::put(
        &dir,
        "docs/process/X/history.md",
        "[t](../../tests/hooks/test-x.sh) [t](../../../tests/hooks/test-x.sh)\n",
    );
    crate::checks::tests::put(
        &dir,
        "pool/m/m.notes.md",
        "[p](../../l7r/diagram/tools/pack_audit/CLAUDE.md)\n",
    );
    crate::checks::tests::put(&dir, "elsewhere/x.md", "[n](nowhere.md)\n");
    let fix = "resolves to no file from the page's own directory - repoint it at the file's present path, counting the ../ levels from this page, or drop the link where the file is gone";
    assert_eq!(
        dead(&dir),
        [
            format!("docs/guidance/process/guards/01-guard-table.md:1: worktrees.md#top {fix}"),
            format!("docs/guidance/process/guards/01-guard-table.md:1: ../rust/guard/ {fix}"),
            format!("docs/process/X/history.md:1: ../../tests/hooks/test-x.sh {fix}"),
            format!("pool/m/m.notes.md:1: ../../l7r/diagram/tools/pack_audit/CLAUDE.md {fix}"),
        ]
    );
}
