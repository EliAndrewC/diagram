// A subject's files, and where a round's reply is looked up.

use serde_json::json;

use super::*;
use karo_gate_core::ci::fixtures::put;

#[test]
fn a_subject_has_its_own_files_and_a_test_no_transcript() {
    let root = crate::checks::scratch("subject-files");
    put(&root, "research/questions/0094-a.html", "now the words");
    put(&root, "research/questions/0094-a.notes.html", "n");
    assert_eq!(
        subject_files(&root, "q:0094"),
        vec![
            "research/questions/0094-a.html",
            "research/questions/0094-a.notes.html"
        ]
    );
    put(&root, "map-data/interactive/assets/modals/hamlet/w.md", "About: x\nEntry: research/questions/0094-a.html, research/questions/0777-gone.html\nDrawing: research/questions/0094-a.html\n");
    assert_eq!(
        subject_files(&root, "modal:hamlet/w"),
        vec![
            "map-data/interactive/assets/modals/hamlet/w.md",
            "research/questions/0094-a.html"
        ]
    );
    assert!(subject_files(&root, "other").is_empty());
    // the test build's base is empty, so a test reads no transcript of the machine it runs on
    assert_eq!(transcripts_base(), PathBuf::new());
    assert_eq!(reply_of(&json!({"aid": "none-such"})), "");
}

// A subject's files reach the pages its pages' split pointers name: a question's with its notes and originals, a pop-up's the page alone,
// as its Entry: names pages (`modals::followed`).
#[test]
fn a_subject_s_files_follow_its_pages_pointers() {
    let root = karo_gate_core::checks::scratch("subject-follow");
    put(
        &root,
        "research/questions/0059-intake.html",
        "<p>Now at <a class=\"moved\" href=\"0333-weir.html\">the weir</a>.</p>\n",
    );
    put(&root, "research/questions/0059-intake.notes.html", "n");
    put(&root, "research/questions/0333-weir.html", "<p>w</p>\n");
    put(&root, "research/questions/0333-weir.notes.html", "wn");
    put(&root, "research/questions/0333-weir.originals.html", "wo");
    assert_eq!(
        subject_files(&root, "q:0059"),
        vec![
            "research/questions/0059-intake.html",
            "research/questions/0059-intake.notes.html",
            "research/questions/0333-weir.html",
            "research/questions/0333-weir.notes.html",
            "research/questions/0333-weir.originals.html",
        ]
    );
    put(
        &root,
        "map-data/interactive/assets/modals/hamlet/i.md",
        "Entry: research/questions/0059-intake.html\n",
    );
    assert_eq!(
        subject_files(&root, "modal:hamlet/i"),
        vec![
            "map-data/interactive/assets/modals/hamlet/i.md",
            "research/questions/0059-intake.html",
            "research/questions/0333-weir.html",
        ]
    );
}
