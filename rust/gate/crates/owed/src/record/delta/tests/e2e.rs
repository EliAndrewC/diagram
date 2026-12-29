// The shared reads' one test on the real `git` (491 plan D4).

use super::super::Delta;
use crate::record::repo::git;
use crate::record::testkit::{record, PAGE};
use karo_gate_core::ci::fixtures::put;

#[test]
fn a_diff_git_cannot_run_reads_every_base_file_from_git() {
    // On the real git: that `cat-file` still reads a repository whose index file is corrupt, with a diff that fails, is git's own, and an
    // answer held here would only repeat it.
    // A corrupt index fails the diff and `ls-files -v` while `cat-file` still reads the base. Were the diff's silence taken for no change, every
    // page would be read from the tree and the record would owe nothing.
    let root = record("delta-diff-fails");
    let base = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let text = std::fs::read_to_string(root.join(PAGE)).unwrap();
    put(
        &root,
        PAGE,
        &text.replace("A short way apart.", "A long way apart."),
    );
    std::fs::write(root.join(".git/index"), "corrupt").unwrap();
    let mut delta = Delta::new(&root);
    let names: Vec<String> = delta
        .listing(&base, &["research/questions"])
        .lines()
        .map(str::to_owned)
        .collect();
    let objects: Vec<String> = names.iter().map(|n| format!("{base}:{n}")).collect();
    assert_eq!(
        delta.texts(&base, &names),
        crate::record::repo::cat_blobs(&root, &objects)
    );
    assert_eq!(delta.blobs_asked(), names.len(), "{names:?}");
}
