// A kept file newly opened under `docs/` goes in with the filing.

use karo_gate_core::ci::fixtures::{git, put, settings_before, settings_moved};

use super::{with_a_foreign_draft, World, SPEC_MD, STAGING, UNSET};

// A new part of the reviewer notes goes in with the index line that links it, and so does a trial's paragraph in a file of its own;
// another untracked page beside them, and a new feature's untracked request.md, are left. On 2026-12-24 a filing took the notes' index
// line and left its new part, so `staging` held a dead link and the correctness tier ejected the filing (r711).
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_filing_takes_a_new_kept_file_under_docs_with_the_page_that_links_it() {
    const HEAD_MD: &str = "docs/process/reviewer-notes.md";
    const PART: &str = "docs/process/reviewer-notes/part-2.md";
    const TRIAL: &str = "docs/process/audits/citation-trials/451-t10.md";
    let w = with_a_foreign_draft("file-staged-new-kept");
    put(
        &w.root,
        HEAD_MD,
        "# notes\n[part-2.md](reviewer-notes/part-2.md)\n",
    );
    put(&w.root, PART, "# part 2\n");
    put(&w.root, TRIAL, "a trial\n");
    put(&w.root, "docs/process/reviewer-notes/draft.md", "a stray\n");
    put(
        &w.root,
        "specs/open/features/452-y/request.md",
        "# a draft\n",
    );
    git(&w.root, &["add", HEAD_MD]);
    git(&w.root, &["commit", "-qm", "the notes' head"]);
    put(
        &w.root,
        HEAD_MD,
        "# notes\n[part-2.md](reviewer-notes/part-2.md)\nmore\n",
    );
    let (_, left, _, _) = super::super::committed(&w.root, "a note", &[])
        .unwrap()
        .unwrap();
    assert_eq!(left, [SPEC_MD]);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        format!("{TRIAL}\n{HEAD_MD}\n{PART}")
    );
    assert_eq!(
        git(&w.root, &["status", "--porcelain", "-uall"]),
        format!("M {SPEC_MD}\n?? docs/process/reviewer-notes/draft.md\n?? specs/open/features/452-y/request.md")
    );
}

// The settings' folder moved behind a link, which git refuses to add a file past: a file named by its old path goes in by its new one.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_setting_named_by_its_old_path_is_filed_once_its_folder_has_moved() {
    let w = World::new("file-staged-settings-moved", UNSET);
    settings_before(&w.root);
    settings_moved(&w.root);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the folder moved"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(&w.root, "docs/settings/knob.json", "1\n");
    let said = w.filed_answered("a knob", &["docs/settings/knob.json"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", STAGING]),
        ".settings/knob.json"
    );
}

// Catches the status line's new file left behind for standing outside `docs/`, and any other setting taken in.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
#[test]
fn a_new_status_line_is_kept_by_either_name_and_no_other_setting() {
    use super::super::new_files::new_kept;
    for dir in ["docs/settings", ".settings"] {
        assert!(new_kept(&format!("{dir}/status-line.jinja")));
        assert!(!new_kept(&format!("{dir}/knobs.json")));
    }
}
