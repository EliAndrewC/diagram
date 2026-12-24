// The process claims' index and blocks that two close-outs in flight both changed: merged key by key where a rule settles every row, and
// stopped with the row named where none does.

use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;

use super::super::apply::{apply, resolve_kept, Applied};
use super::{commit, git, trees};

pub(super) const INDEX: &str = "docs/process/claims-index.json";
pub(super) const BLOCKS: &str = "docs/process/claims-blocks.json";

// The two files, `(index, blocks)`, as the base, the clone and the commit hold them: the clone's tree and the commit's sha.
fn met(tag: &str, sides: [(&str, &str); 3]) -> (TempDir, PathBuf, String) {
    met_in(trees(tag), sides)
}

// [`met`] in the trees given, of the real git (`e2e`) or held in memory.
pub(super) fn met_in(
    (dir, root, builder): (TempDir, PathBuf, PathBuf),
    sides: [(&str, &str); 3],
) -> (TempDir, PathBuf, String) {
    let files = |(index, blocks)| [(INDEX, index), (BLOCKS, blocks)];
    commit(&root, "the base", &files(sides[0]));
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(&builder, "T68: the close-out", &files(sides[2]));
    commit(&root, "another close-out", &files(sides[1]));
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    (dir, root, sha)
}

pub(super) fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

pub(super) fn unmerged(root: &Path) -> String {
    git(root, &["diff", "--name-only", "--diff-filter=U"])
}

// An index of one claim `k`, its row judged at `block`, with `more` fields.
pub(super) fn row(block: &str, more: &str) -> String {
    format!("{{\n \"k\": {{\n{more}  \"pages\": {{\n   \"A_RULE\": {{\n    \"blocks\": [\n     \"{block}\"\n    ]\n   }}\n  }}\n }}\n}}\n")
}

pub(super) fn block(digest: &str) -> String {
    format!("{{\n\"{digest}\": \"the text of {digest}\"\n}}\n")
}

// Catches a kept row whose block is lost with nothing said: the clone cleared the claim at a new block, the commit left it touched at
// the old one, and git merges the blocks file with no conflict to the clone's, which dropped the old block.
#[test]
fn the_blocks_git_merged_cleanly_are_written_again_for_the_row_that_was_kept() {
    let touched = row("old", "  \"note\": \"t\",\n").replace(
        "\n  }\n }\n}\n",
        "\n  },\n  \"triage\": \"touched\"\n }\n}\n",
    );
    let (_dir, root, sha) = met(
        "claims-rows-clean",
        [
            (&row("old", "  \"note\": \"n\",\n"), &block("old")),
            (&row("new", "  \"note\": \"m\",\n"), &block("new")),
            (&touched, &block("old")),
        ],
    );
    let applied = apply(&root, &sha, false).unwrap();
    assert!(matches!(applied, Applied::Verified { .. }), "{applied:?}");
    assert_eq!(read(&root, INDEX), touched);
    assert_eq!(read(&root, BLOCKS), block("old"));
}

#[test]
fn a_digest_with_two_texts_stops_the_blocks_and_an_index_that_is_gone_cites_none() {
    let other = block("a").replace("the text", "another text");
    let (_dir, root, sha) = met(
        "claims-rows-digest",
        [("{}\n", "{}\n"), ("{}\n", &block("a")), ("{}\n", &other)],
    );
    assert_eq!(
        apply(&root, &sha, false),
        Ok(Applied::Conflict(vec![format!(
            "{BLOCKS} (two texts under one digest: a)"
        )]))
    );
    let (_dir, root, sha) = met(
        "claims-rows-no-index",
        [
            ("{}\n", "{}\n"),
            ("{}\n", &block("a")),
            ("{}\n", &block("b")),
        ],
    );
    git(&root, &["rm", "-q", INDEX]);
    git(&root, &["commit", "-qm", "no index"]);
    let applied = apply(&root, &sha, false).unwrap();
    assert!(matches!(applied, Applied::Verified { .. }), "{applied:?}");
    assert_eq!(read(&root, BLOCKS), "{}\n");
}
