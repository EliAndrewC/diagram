// The two scans over a scratch tree holding every kind's modal file.

use l7r_gate_core::checks::scratch;
use l7r_gate_core::record::testkit::put;

use super::{files, labels};
use crate::testkit::modals;

const PAGE: &str = "research/questions/0218-the-compounds-own-shrine-yashikigami.html";

fn item(word: &str, label: &str) -> String {
    format!(
        r#"<ul><li><strong>The tree.</strong><br>That they give it a tree is {word}.<span class="item" data-item="tree" data-label="{label}" data-guess="The tree beside the shrine: no account gives it as the custom"></span></li></ul>"#
    )
}

// Would catch a kind left without its file, a file left behind by a kind that went, and a file the registry refuses to load.
#[test]
fn a_kind_with_no_file_an_orphan_and_a_file_that_does_not_load_are_named() {
    let root = scratch("registry-scan-files");
    modals(&root, PAGE);
    assert_eq!(files(&root), Vec::<String>::new());
    let dir = format!("{}/hamlet", super::MODALS);
    std::fs::rename(
        root.join(format!("{dir}/farmhouse.md")),
        root.join(format!("{dir}/farm.md")),
    )
    .unwrap();
    let said = files(&root);
    assert!(said[0].starts_with(&format!("{dir}/farmhouse.md is missing")));
    assert!(said[1].starts_with(&format!("{dir}/farm.md is no kind's modal file")));
    assert_eq!(said.len(), 3, "{said:?}");
}

// Would catch a scan that passed over a page's own fault, a dead Guesses reference or an About stating a guess as a fact.
#[test]
fn a_page_s_fault_a_dead_reference_and_a_guess_stated_as_a_fact_are_named() {
    let root = scratch("registry-scan-labels");
    assert!(labels(&root)[0].starts_with("no page stands under research/questions"));
    put(&root, PAGE, &item("a GUESS", "GUESS"));
    let modal = |about: &str, guess: &str| {
        format!("About: {about}\n\nGuesses:\n- {{0218#{guess}}}\n\nName: Shrine\nCovers: `shrine`\nSources: not recorded\nEntry: {PAGE}\n")
    };
    let at = |f: &str| format!("{}/hamlet/{f}.md", super::MODALS);
    put(
        &root,
        &at("shrine"),
        &modal("A shrine in a corner.", "tree"),
    );
    // a file that does not parse is `files`' to name
    put(&root, &at("broken"), "no tags");
    assert_eq!(labels(&root), Vec::<String>::new());
    let stated = "A shrine. The tree beside the shrine is old.";
    put(&root, &at("shrine"), &modal(stated, "gone"));
    put(
        &root,
        "research/questions/0300-other.html",
        &item("attested", "NO-SUCH-LABEL"),
    );
    let said = labels(&root).join("\n");
    for part in [
        "0300-other.html",
        "its About states 0218#tree",
        "{0218#gone}",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
}
