// The project's program, by a list of its own with a small shell command behind it.

use super::*;

// The list at `root`, its `subject-blocks` the shell script given.
pub(in crate::checks) fn lists(root: &Path, script: &str) {
    for (file, text) in [
        (".git/blocks.sh", script),
        (
            ".settings/project/bundles.toml",
            "subject-blocks = \"sh .git/blocks.sh\"\n",
        ),
    ] {
        let file = root.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
}

// [`lists`], the program answering that `subject` holds `blocks`, whatever it is asked.
pub(in crate::checks) fn page_holds(root: &Path, subject: &str, blocks: &[&str]) {
    let said = json!({ subject: blocks }).to_string();
    std::fs::write(root.join(".git/blocks.json"), said).unwrap();
    lists(root, "cat .git/blocks.json");
}

// Would catch a program that failed, or answered in no form known, taken for a page with no words.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_subject_s_blocks_are_the_program_s_answer_and_a_failure_is_an_error() {
    let root = karo_os::testkit::dir("project-blocks");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let page = ["q:0105".to_owned()];
    assert_eq!(subject_blocks(&root, &page), Ok(Blocks::new()), "no list");
    // the program is told the subjects
    lists(&root, "sed 's/\"subjects\"/\"told\"/'");
    let told = Blocks::from([("told".to_owned(), page.to_vec())]);
    assert_eq!(subject_blocks(&root, &page), Ok(told));
    lists(&root, "echo no >&2; exit 3");
    assert_eq!(subject_blocks(&root, &[]), Ok(Blocks::new()), "not asked");
    let failed = subject_blocks(&root, &page).unwrap_err();
    let held = failed.starts_with("the project's `subject-blocks`") && failed.ends_with(": no");
    assert!(held, "{failed}");
    lists(&root, "echo words");
    let unread = subject_blocks(&root, &page).unwrap_err();
    assert!(unread.contains("printed no blocks"), "{unread}");
}
