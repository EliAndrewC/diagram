// What a filing says it WROTE: the lane commits that alone on the coordinator's tree's HEAD (`review/own.rs`), so a change that a
// filing made and did not name would be left there uncommitted.

use super::super::wrote::{Moved, Wrote};
use super::{quick_repo, words};
use crate::tests::env_of;

// A kept filing names its file, whole. A filing quick refuses, withdrawn, names none, nor does a call refused before anything is written.
#[test]
fn a_kept_filing_names_the_file_it_wrote_and_a_refused_one_none() {
    let (_dir, root) = quick_repo("task-add-wrote");
    let nine = words(&["9001"]);
    let filed = |title: &str| super::super::cli_wrote_with(&nine, &root, title, &env_of(&[]));
    let (refused, none) = filed("cite FR-404 bare");
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert_eq!(none, Wrote::default());
    let (kept, wrote) = filed("a clean line");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    let path = root.join("specs/9001-x/tasks/F9001.T10.md");
    let after = std::fs::read_to_string(&path).ok();
    assert!(after.is_some());
    let moved = Moved {
        path,
        before: None,
        after,
    };
    assert_eq!((wrote.moved, wrote.inserted), (vec![moved], Vec::new()));
    let (usage, nothing) = super::super::cli_wrote(&[], &root, "");
    assert_eq!((usage.code, nothing), (2, Wrote::default()));
}
