// The wording-only check over a commit read by the real git, which quotes a name that is not ASCII; the git in memory does not.

use karo_gate_core::ci::fixtures::{git, put};

use crate::tests::{repo, root_of};

// Would catch a glossary entry whose name is not ASCII taken for a change in what runs, since git quotes such a name unless told not to and
// the quoted one starts with no free folder.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_wording_only_task_may_change_a_file_whose_name_is_not_ascii() {
    let dir = repo("tick-name-not-ascii");
    let root = root_of(&dir);
    put(
        &root,
        "map-data/interactive/assets/glossary/20000/20701-shōen.json",
        "{}\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T01: a word"]);
    let own = git(&root, &["rev-parse", "HEAD"]);
    let row = serde_json::json!({"event": "done", "tree": "/b", "detail": "9001 T01", "commit": own.trim(), "handed_in": true});
    std::fs::write(root.join(".git/builder-pool.log"), format!("{row}\n")).unwrap();
    let section = "## T01 x\n\n#### T01 Decisions\n\n**Wording only.** the words\n";
    let d = root.join("specs/open/features/9001-x");
    let said = super::super::refusal(&root, &d, "T01", Some(section)).unwrap();
    assert_eq!(said, "");
}
