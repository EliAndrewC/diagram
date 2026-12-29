// The cards and histories of a tree, and those a bundle holds laid over them.

use karo_gate_core::ci::fixtures::put;
use karo_os::tempdir::TempDir;

use super::{ident_of, laid_over, of};

// Would catch the histories read again at each ask of one call, a page that is neither card nor history read as one, a decision of the
// bundle mixed with the tree's, and one that is an empty directory there still standing.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out.
#[test]
fn a_tree_is_read_once_and_a_bundle_s_decisions_stand_in_its_place() {
    let (tree, place) = (TempDir::new("histories"), TempDir::new("histories-over"));
    for at in [
        "A/CLAUDE.md",
        "A/history/01.md",
        "A/notes.md",
        "B/history.md",
        "C/history.md",
        "page.md",
    ] {
        put(&tree, &format!("docs/process/{at}"), "tree");
    }
    put(&place, "docs/process/A/history.md", "bundle");
    std::fs::create_dir_all(place.join("docs/process/C")).unwrap();
    super::super::once::held(|| {
        assert!(std::rc::Rc::ptr_eq(&of(&tree), &of(&tree)));
    });
    let paths: Vec<String> = of(&tree).keys().cloned().collect();
    let four = [
        "A/CLAUDE.md",
        "A/history/01.md",
        "B/history.md",
        "C/history.md",
    ];
    assert_eq!(paths, four.map(|p| format!("docs/process/{p}")));
    let over = laid_over(&tree, &place);
    let two = [("A", "bundle"), ("B", "tree")]
        .map(|(i, t)| (format!("docs/process/{i}/history.md"), t.to_owned()));
    assert_eq!(over, two.into());
    assert_eq!(ident_of("docs/process/page.md"), "");
    assert_eq!(ident_of("elsewhere/A/history.md"), "");
}
