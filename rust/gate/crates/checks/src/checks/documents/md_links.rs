// Each relative link of a `.md` file under `docs/` or `pool/` resolves from the file's own directory.
//
// A page that is moved, or split into a directory of its own, keeps its links as they were written, and each then points one level off; a
// deleted file leaves dead the links to it. A link to a directory resolves where the directory stands, so a link to a deleted file may be
// pointed at the nearest directory of its old path.

use std::path::Path;

use super::{files_under, re, read, rel};

// The directories whose `.md` files are checked, at every depth: the guidance and process pages, and the pool's notes.
const TREES: [&str; 5] = [
    "docs",
    l7r_text::settings_dir::NEW,
    l7r_text::logs_dir::DIR,
    "map-data",
    "pool",
];

// A markdown link's target: what stands between `](` and the next `)`.
const LINK: &str = r"\]\(([^)]*)\)";

// A target that is not a relative path: an absolute path, an anchor within the file, or a URL (`https:`, `mailto:`).
const NOT_RELATIVE: &str = r"^(?:/|#|[A-Za-z][A-Za-z0-9+.-]*:)";

// Each relative link target in each `.md` file under `docs/`, `.settings/` and `pool/` of `root` that resolves to no file or directory from that
// file's own directory, as `<file>:<line>: <target> ...`, naming its fix.
// PROCESS: DOCUMENT_LINKS_RESOLVE.relative_link_checked
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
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

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts DOCUMENT_LINKS_RESOLVE.relative_link_checked.
    #[test]
    fn a_link_one_level_off_or_to_a_deleted_file_is_caught() {
        let dir = crate::checks::scratch("md-links");
        crate::checks::tests::put(&dir, "docs/process/worktrees.md", "");
        crate::checks::tests::put(&dir, "tests/hooks/test-x.sh", "");
        std::fs::create_dir_all(dir.join("rust/guard")).unwrap();
        crate::checks::tests::put(
        &dir,
        "docs/process/guards/01-guard-table.md",
        "| a | [w](worktrees.md#top) [r](../rust/guard/) [u](https://x.org/) [h](#here) [abs](/etc) []() |\n\
         | b | [w](../worktrees.md) [r](../../../rust/guard/) [f](../worktrees.md#top) |\n",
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
        crate::checks::tests::put(&dir, "docs/settings/a.md", "[n](../process/none.md)\n");
        // moved, it is read in its new place and not again through the link
        l7r_gate_core::ci::fixtures::settings_moved(&dir);
        let fix = "resolves to no file from the page's own directory - repoint it at the file's present path, counting the ../ levels from this page, or drop the link where the file is gone";
        assert_eq!(
            scan(&dir),
            [
                format!("docs/process/X/history.md:1: ../../tests/hooks/test-x.sh {fix}"),
                format!("docs/process/guards/01-guard-table.md:1: worktrees.md#top {fix}"),
                format!("docs/process/guards/01-guard-table.md:1: ../rust/guard/ {fix}"),
                format!(".settings/a.md:1: ../process/none.md {fix}"),
                format!("pool/m/m.notes.md:1: ../../l7r/diagram/tools/pack_audit/CLAUDE.md {fix}"),
            ]
        );
    }
}
