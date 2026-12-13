//! The references regenerated at landing, only where a change moved them (483 T32; the GM 2026-12-12 settling T09): the changed
//! paths tell which new-layout idents' `refs.json` to write again - a file under its directory, a file its stored lists name, a file
//! that names it now, a path its own files name - and only those are written, from one scan of the tree for them.

use super::super::{refresh_refs, regenerate_refs, ASKED, DIR};
use super::layouts::new_ident;
use super::{ident, GOOD};
use crate::checks::tests::{commit, put, repo};

fn refs(root: &std::path::Path, name: &str) -> String {
    std::fs::read_to_string(root.join(format!("{DIR}/{name}/refs.json"))).unwrap()
}

fn changed(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| (*p).to_owned()).collect()
}

fn path(name: &str) -> String {
    format!("{DIR}/{name}/refs.json")
}

/// The tree-wide greps the calls in `f` asked.
fn greps(f: impl FnOnce()) -> usize {
    ASKED.with(|a| a.borrow_mut().clear());
    f();
    ASKED.with(|a| a.borrow().iter().filter(|w| **w == "grep").count())
}

#[test]
fn a_file_that_begins_or_stops_naming_an_ident_writes_its_refs_and_no_other_s() {
    let root = repo("pi-refresh-named");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "SECOND_RULE");
    commit(&root);
    let second = refs(&root, "SECOND_RULE");
    // a file that begins to name NEW_RULE, and one naming SECOND_RULE the change does not hold: only NEW_RULE is written
    put(&root, "docs/a.md", "held by NEW_RULE.\n");
    put(&root, "docs/b.md", "and SECOND_RULE.\n");
    let written = refresh_refs(&root, &changed(&["docs/a.md"]))
        .unwrap()
        .written;
    assert_eq!(written, vec![path("NEW_RULE")]);
    assert!(refs(&root, "NEW_RULE").contains("\"docs/a.md\""));
    assert_eq!(refs(&root, "SECOND_RULE"), second);
    // the same change again writes nothing: the file is current
    assert!(refresh_refs(&root, &changed(&["docs/a.md"]))
        .unwrap()
        .written
        .is_empty());
    // a file that stops naming it - deleted - is found from the stored list, the file read no more
    std::fs::remove_file(root.join("docs/a.md")).unwrap();
    let written = refresh_refs(&root, &changed(&["docs/a.md"]))
        .unwrap()
        .written;
    assert_eq!(written, vec![path("NEW_RULE")]);
    assert!(!refs(&root, "NEW_RULE").contains("\"docs/a.md\""));
}

#[test]
fn its_own_files_and_a_path_they_name_touch_an_ident() {
    let root = repo("pi-refresh-own");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "SECOND_RULE");
    // NEW_RULE's why.md names a path that does not stand yet
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        "Its tool is rust/gate/tool.rs.\n",
    );
    regenerate_refs(&root, &["NEW_RULE"]).unwrap();
    commit(&root);
    let before = refs(&root, "NEW_RULE");
    // the path added: NEW_RULE's `names` gains it, though no changed file names the ident
    put(&root, "rust/gate/tool.rs", "fn tool() {}\n");
    commit(&root);
    let written = refresh_refs(&root, &changed(&["rust/gate/tool.rs"]))
        .unwrap()
        .written;
    assert_eq!(written, vec![path("NEW_RULE")]);
    assert!(refs(&root, "NEW_RULE").contains("rust/gate/tool.rs"));
    assert_ne!(refs(&root, "NEW_RULE"), before);
    // a change in SECOND_RULE's own directory touches it alone
    put(
        &root,
        &format!("{DIR}/SECOND_RULE/why.md"),
        "Built in 461 T129.\n",
    );
    commit(&root);
    let written = refresh_refs(&root, &changed(&[&format!("{DIR}/SECOND_RULE/why.md")]))
        .unwrap()
        .written;
    assert_eq!(written, vec![path("SECOND_RULE")]);
    assert!(refs(&root, "SECOND_RULE").contains("461 T129"));
}

#[test]
fn nothing_touched_asks_no_grep_and_an_old_layout_ident_is_never_written() {
    let root = repo("pi-refresh-none");
    new_ident(&root, "NEW_RULE");
    ident(&root, "OLD_RULE", GOOD);
    put(&root, "docs/c.md", "names OLD_RULE alone.\n");
    commit(&root);
    let mut written = None;
    let asked = greps(|| {
        written = Some(
            refresh_refs(&root, &changed(&["docs/c.md"]))
                .unwrap()
                .written,
        );
    });
    assert_eq!(written, Some(Vec::new()));
    assert_eq!(asked, 0, "no ident touched, so the tree is not read");
    assert!(!root.join(format!("{DIR}/OLD_RULE/refs.json")).exists());
    // an old-layout ident named to the regeneration is passed over, as is one with no directory
    assert!(regenerate_refs(&root, &["OLD_RULE", "GONE_RULE"])
        .unwrap()
        .is_empty());
    // several touched idents are read by one grep
    put(&root, "docs/d.md", "NEW_RULE\n");
    new_ident(&root, "SECOND_RULE");
    put(&root, "docs/e.md", "SECOND_RULE\n");
    commit(&root);
    let asked = greps(|| {
        written = Some(
            refresh_refs(&root, &changed(&["docs/d.md", "docs/e.md"]))
                .unwrap()
                .written,
        );
    });
    assert_eq!(written, Some(vec![path("NEW_RULE"), path("SECOND_RULE")]));
    assert_eq!(asked, 1);
}

#[test]
fn a_refs_json_that_cannot_be_written_is_said() {
    let root = repo("pi-refresh-unwritable");
    new_ident(&root, "NEW_RULE");
    let at = root.join(path("NEW_RULE"));
    std::fs::remove_file(&at).unwrap();
    std::fs::create_dir(&at).unwrap();
    let said = regenerate_refs(&root, &["NEW_RULE"]).unwrap_err();
    let want = format!("{} could not be written: ", path("NEW_RULE"));
    assert!(said.starts_with(&want), "{said}");
}

/// A file a stored citation or rule reference lists touches its ident when changed, gone or not: here a citer deleted.
#[test]
fn a_file_a_stored_citation_lists_touches_its_ident() {
    let root = repo("pi-refresh-cited");
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        &path("NEW_RULE"),
        "{\"citations\": [{\"file\": \"rust/gone.rs\"}], \"rules\": [{}]}\n",
    );
    commit(&root);
    let written = refresh_refs(&root, &changed(&["rust/gone.rs"]))
        .unwrap()
        .written;
    assert_eq!(written, vec![path("NEW_RULE")]);
    assert!(!refs(&root, "NEW_RULE").contains("rust/gone.rs"));
}

/// 483 T35: the refs are written from the working tree and committed on HEAD alone, so a touched ident whose `names` an uncommitted
/// or untracked change would move is held, never written - and one whose references that change leaves alone is written.
#[test]
fn an_ident_whose_names_an_uncommitted_change_would_move_is_held() {
    let root = repo("pi-refresh-held");
    for name in ["GONE_RULE", "DRAFT_RULE", "DIR_RULE", "OWN_RULE"] {
        new_ident(&root, name);
    }
    put(
        &root,
        &format!("{DIR}/GONE_RULE/why.md"),
        "Its tool is rust/a.rs.\n",
    );
    put(
        &root,
        &format!("{DIR}/DIR_RULE/why.md"),
        "Its tools are in docs/tools.\n",
    );
    put(&root, "rust/a.rs", "fn a() {}\n");
    put(&root, "docs/tools/one.md", "one\n");
    put(
        &root,
        "docs/x.md",
        "GONE_RULE DRAFT_RULE DIR_RULE OWN_RULE\n",
    );
    commit(&root);
    let stood = (refs(&root, "GONE_RULE"), refs(&root, "DRAFT_RULE"));
    // a committed path removed from the index (`git rm`; a file gone from the tree alone stays listed, as the scan lists it), and a
    // draft in DRAFT_RULE's own directory: both held
    let rm = std::process::Command::new("git")
        .arg("-C")
        .arg(&*root)
        .args(["rm", "-q", "rust/a.rs"])
        .status();
    assert!(rm.unwrap().success());
    put(
        &root,
        &format!("{DIR}/DRAFT_RULE/draft.md"),
        "Built in 461 T77.\n",
    );
    // an untracked file in a directory that stands committed moves no `names`; nor does a changed refs.json of the ident's own
    put(&root, "docs/tools/two.md", "two\n");
    put(&root, &path("OWN_RULE"), "{}\n");
    let done = refresh_refs(&root, &changed(&["docs/x.md"])).unwrap();
    assert_eq!(done.held, vec!["DRAFT_RULE", "GONE_RULE"]);
    assert_eq!(done.written, vec![path("DIR_RULE"), path("OWN_RULE")]);
    // the held left as they stood
    assert_eq!((refs(&root, "GONE_RULE"), refs(&root, "DRAFT_RULE")), stood);
}
