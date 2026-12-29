// The carry of a file that git merges by `union` and both sides changed. The review ledger is merged by its rows, and a row that the
// clone holds is never added again. Any other file, and the ledger where its rule does not apply, is as git's union gives it.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::foresee::stops;
use super::super::ledger::tests::{BASE, OURS, RESOLVED, THEIRS};
use super::{carried, cli, commit, git};
use crate::held::repo;

const LEDGER: &str = ".tooling/logs/review-ledger/2026-11.md";
const WORDS: &str = ".tooling/logs/claims-section-words.jsonl";
const ATTRIBUTES: &str =
    ".tooling/logs/review-ledger/*.md merge=union\n.tooling/logs/claims-section-words.jsonl merge=union\n";

// A clone that holds `path` as `base` under the union driver, a builder's commit of it as `theirs` with a source file, and then the
// clone's own commit of it as `ours`.
fn world(tag: &str, path: &str, sides: [&str; 3]) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root) = repo(tag);
    commit(
        &root,
        "the file",
        &[(".gitattributes", ATTRIBUTES), (path, sides[0])],
    );
    let builder = dir.join("builder");
    let at = builder.to_string_lossy().into_owned();
    git(&root, &["worktree", "add", "-q", "-b", "builder", &at]);
    commit(
        &builder,
        "T101: code",
        &[("rust/held.rs", "fn held() {}\n"), (path, sides[2])],
    );
    commit(&root, "main's own", &[(path, sides[1])]);
    (dir, root, builder)
}

fn text(root: &Path, path: &str) -> String {
    std::fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn the_real_pairs_carry_keeps_each_row_main_held_once() {
    // This test catches a pick that lets the union driver merge the ledger: clean, with no rule named, and with rows that the clone
    // already held laid a second time
    let (_dir, root, builder) = world("carry-ledger-pair", LEDGER, [BASE, OURS, THEIRS]);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "; resolved .tooling/logs/review-ledger/2026-11.md (each row kept once)",
    );
    let got = text(&root, LEDGER);
    assert_eq!(got.lines().count(), 37);
    assert_eq!(got, RESOLVED);
    assert_eq!(text(&root, "rust/held.rs"), "fn held() {}\n");
}

#[test]
fn a_hand_ins_apply_keeps_each_row_once_too() {
    // the no-commit form, which the hand-in uses, makes the same pick by the same rule and leaves the ledger staged
    let (_dir, root, builder) = world("apply-ledger-pair", LEDGER, [BASE, OURS, THEIRS]);
    let words = [
        "--no-commit".to_owned(),
        builder.to_string_lossy().into_owned(),
    ];
    let said = cli(&words, &root);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(
        &said.stdout,
        "; resolved .tooling/logs/review-ledger/2026-11.md (each row kept once)",
    );
    assert_eq!(text(&root, LEDGER), RESOLVED);
    assert_eq!(
        git(&root, &["status", "--porcelain"]),
        "M  .tooling/logs/review-ledger/2026-11.md\nA  rust/held.rs"
    );
}

#[test]
fn a_ledger_the_rule_does_not_fit_is_gits_union_as_before() {
    // the commit reworded a line that is no row, so there is no merge by rows; nothing stops, and the text is git's own union
    let sides = [
        "words\n| a |\n",
        "words\n| a |\n| w |\n",
        "its words\n| a |\n| z |\n",
    ];
    let (_dir, root, builder) = world("carry-ledger-union", LEDGER, sides);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "; resolved .tooling/logs/review-ledger/2026-11.md (git's union)",
    );
    assert_eq!(text(&root, LEDGER), "its words\n| a |\n| w |\n| z |\n");
}

#[test]
fn another_union_file_is_carried_as_gits_union_gave_it() {
    // Every clone rewrites this file sorted and pruned, which the carry's rule for a `.jsonl`, whose records are appended, refuses. With
    // git's driver made to fail in the pick, the file must still be merged, to git's own union
    let sides = [
        "{\"k\":\"b\"}\n{\"k\":\"d\"}\n",
        "{\"k\":\"a\"}\n{\"k\":\"d\"}\n",
        "{\"k\":\"b\"}\n{\"k\":\"c\"}\n{\"k\":\"d\"}\n{\"k\":\"e\"}\n",
    ];
    let (_dir, root, builder) = world("carry-union-other", WORDS, sides);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "; resolved .tooling/logs/claims-section-words.jsonl (git's union)",
    );
    // git's own union, by a plain `git cherry-pick` of the same commit
    let carry = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    git(&root, &["cherry-pick", &sha]);
    let plain = text(&root, WORDS);
    git(&root, &["reset", "-q", "--hard", &carry]);
    assert_eq!(text(&root, WORDS), plain);
    assert_eq!(plain.lines().count(), 5);
}

// Rows that a tree wrote at the ledger's old path, on a base from before the logs moved, are carried to the file at its new path. Would
// catch such rows lost, laid beside the file at the old path, or merged by git's union, which repeats the rows both sides hold.
#[test]
fn rows_written_at_the_old_path_are_carried_to_the_new_one() {
    // the file as git follows it, unchanged since the move, and as git does not, six times as long
    for (tag, ours, whole) in [
        ("carry-ledger-moved", BASE, THEIRS),
        ("carry-ledger-grown", OURS, RESOLVED),
    ] {
        let (_dir, root, builder) = moved_world(tag, ours);
        let old = karo_text::logs_dir::before(LEDGER).unwrap();
        assert_eq!(
            stops(&root, &sha_of(&builder), &sha_of(&root)).unwrap(),
            [""; 0]
        );
        let (code, out, err) = carried(&root, &builder);
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert_eq!(text(&root, LEDGER), whole);
        assert!(!root.join(&old).exists());
        if ours == OURS {
            has(
                &out,
                &format!("{old} (its rows laid into {LEDGER}, each row kept once)"),
            );
        }
    }
}

// Would catch a month file of the old path taken by the rule where a line that is no row changed, or where the new path holds none:
// either is a hand's.
#[test]
fn a_moved_month_file_the_row_rule_does_not_take_is_left_to_a_hand() {
    let (_dir, root, builder) = moved_world("carry-ledger-prose", OURS);
    let old = karo_text::logs_dir::before(LEDGER).unwrap();
    commit(
        &builder,
        "T101: prose",
        &[(&old, &format!("new prose\n{THEIRS}"))],
    );
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(
        &err,
        &format!("a conflict this command does not resolve, in {old} ("),
    );
    git(&root, &["cherry-pick", "--abort"]);
    git(&root, &["rm", "-q", LEDGER]);
    git(&root, &["commit", "-q", "-m", "gone"]);
    assert_eq!(carried(&root, &builder).0, 2);
}

fn sha_of(root: &Path) -> String {
    git(root, &["rev-parse", "HEAD"])
}

// A builder's commit of `THEIRS` at the ledger's old path, and a clone that has moved the ledger since and holds it as `ours`.
fn moved_world(tag: &str, ours: &str) -> (TempDir, PathBuf, PathBuf) {
    let old = karo_text::logs_dir::before(LEDGER).unwrap();
    let (dir, root) = repo(tag);
    let attributes = "docs/records/review-ledger/*.md merge=union\n";
    let first = [(".gitattributes", attributes), (old.as_str(), BASE)];
    commit(&root, "the file", &first);
    let builder = dir.join("builder");
    let at = builder.to_string_lossy().into_owned();
    git(&root, &["worktree", "add", "-q", "-b", "builder", &at]);
    commit(&builder, "T101: rows", &[(&old, THEIRS)]);
    std::fs::create_dir_all(root.join(LEDGER).parent().unwrap()).unwrap();
    git(&root, &["mv", &old, LEDGER]);
    commit(&root, "the move", &[(".gitattributes", ATTRIBUTES)]);
    commit(
        &root,
        "main's own",
        &[(LEDGER, ours), ("rust/own.rs", "fn own() {}\n")],
    );
    (dir, root, builder)
}
