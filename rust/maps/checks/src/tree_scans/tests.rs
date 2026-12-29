// Every scan of the table over an empty repository. No case reads the real tree.

use super::{cli, SCANS};
use crate::tests::repo;

// Would catch a scan that is green where it found nothing to read, and a row lost from the table.
// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
#[test]
fn over_an_empty_repository_only_the_item_labels_are_green() {
    let dir = repo("maps-tree-scans-empty");
    let green: Vec<&str> = SCANS
        .iter()
        .filter(|(_, scan)| scan(&dir).is_empty())
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(green, ["item-labels"]);
    let said = cli(&[dir.display().to_string()]);
    let all = said.code == 1
        && said
            .stderr
            .contains(": 9 of 10 scans red: build-closure, citation-inventory, ");
    assert!(all, "{}", said.stderr);
}
