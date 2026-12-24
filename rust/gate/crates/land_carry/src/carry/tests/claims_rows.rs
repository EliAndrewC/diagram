// The process claims' index and blocks that two close-outs in flight both changed: merged key by key where a rule settles every row, and
// stopped with the row named where none does.

use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;

use super::super::apply::{apply, resolve_kept, Applied};
use super::super::foresee::stops;
use super::{commit, git, trees};

const INDEX: &str = "docs/process/claims-index.json";
const BLOCKS: &str = "docs/process/claims-blocks.json";

// 519 T68's hand-in against `staging` at 727bfc8146 (2026-12-24): the row both changed, some that one side alone added, changed or
// dropped, and the blocks they cite, each block's text cut short. `resolved` is what the hand merge left.
macro_rules! side {
    ($file:literal, $side:literal) => {
        include_str!(concat!("../fixtures/519-t68/", $file, ".json.", $side))
    };
}

// The two files, `(index, blocks)`, as the base, the clone and the commit hold them: the clone's tree and the commit's sha.
fn met(tag: &str, sides: [(&str, &str); 3]) -> (TempDir, PathBuf, String) {
    let (dir, root, builder) = trees(tag);
    let files = |(index, blocks)| [(INDEX, index), (BLOCKS, blocks)];
    commit(&root, "the base", &files(sides[0]));
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(&builder, "T68: the close-out", &files(sides[2]));
    commit(&root, "another close-out", &files(sides[1]));
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    (dir, root, sha)
}

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

fn unmerged(root: &Path) -> String {
    git(root, &["diff", "--name-only", "--diff-filter=U"])
}

#[test]
fn two_close_outs_rows_are_merged_as_the_hand_merge_of_them_was() {
    let (_dir, root, sha) = met(
        "claims-rows",
        [
            (side!("index", "base"), side!("blocks", "base")),
            (side!("index", "ours"), side!("blocks", "ours")),
            (side!("index", "theirs"), side!("blocks", "theirs")),
        ],
    );
    // a builder asks it before the hand-in, and is told of no stop
    assert_eq!(
        stops(&root, &sha, &git(&root, &["rev-parse", "HEAD"])),
        Ok(Vec::new())
    );
    assert_eq!(
        apply(&root, &sha, false),
        Ok(Applied::Verified {
            files: 2,
            resolved: vec![
                format!("{INDEX} (each claim's row by key)"),
                format!("{BLOCKS} (the blocks the merged index cites)"),
            ],
        })
    );
    assert_eq!(read(&root, INDEX), side!("index", "resolved"));
    assert_eq!(read(&root, BLOCKS), side!("blocks", "resolved"));
    assert_eq!(git(&root, &["diff", "--name-only"]), "");
}

// An index of one claim `k`, its row judged at `block`, with `more` fields.
fn row(block: &str, more: &str) -> String {
    format!("{{\n \"k\": {{\n{more}  \"pages\": {{\n   \"A_RULE\": {{\n    \"blocks\": [\n     \"{block}\"\n    ]\n   }}\n  }}\n }}\n}}\n")
}

fn block(digest: &str) -> String {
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
fn a_row_neither_side_leaves_owed_stops_both_files_and_is_named() {
    let (_dir, root, sha) = met(
        "claims-rows-stop",
        [
            (&row("a", ""), &block("a")),
            (&row("b", ""), &block("b")),
            (&row("c", ""), &block("c")),
        ],
    );
    let why = "both sides changed a claim's row, and neither leaves it owed a check: k";
    assert_eq!(
        stops(&root, &sha, &git(&root, &["rev-parse", "HEAD"])),
        Ok(vec![format!("{INDEX} ({why})")])
    );
    assert_eq!(
        apply(&root, &sha, false),
        Ok(Applied::Conflict(vec![
            format!("{BLOCKS} (its rule would resolve it; left with the rest)"),
            format!("{INDEX} ({why})"),
        ]))
    );
    // resolved as far as the rules go, the blocks wait for the index they are read from
    let both = vec![BLOCKS.to_owned(), INDEX.to_owned()];
    assert_eq!(resolve_kept(&root, &sha), Ok((Vec::new(), both)));
    // the index merged by hand, the blocks are then written for it
    std::fs::write(root.join(INDEX), row("c", "")).unwrap();
    git(&root, &["add", "--", INDEX]);
    let done = format!("{BLOCKS} (the blocks the merged index cites)");
    assert_eq!(resolve_kept(&root, &sha), Ok((vec![done], Vec::new())));
    assert_eq!(read(&root, BLOCKS), block("c"));
    assert_eq!(unmerged(&root), "");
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
