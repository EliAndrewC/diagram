// A FIX MADE BY HAND, FILED: the coordinator's filing waits for its answers, and they go with it to `staging`.

use karo_gate_core::ci::fixtures::{git, put};

use super::{World, STAGING};

const ANSWERS: &str = "1. Two seconds of work.\n2. The line that waits.\n3. No, nothing hidden.\n4. None is broken.\n5. Nowhere else, searched.\n6. No exception stays.\n7. One small cause.\n8. No branch moves.\n9. The log at noon.\n10.1 no rule: a typing error alone\n";

// Would catch a fix filed past the command, and one whose answers, kept as the refusal says, still do not file it or are lost on the way.
// Asserts HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit.
#[test]
fn a_hand_fix_reaches_staging_once_its_answers_are_kept() {
    let w = World::new("flow-hand-fix-filed");
    let c = &w.coordinator;
    let tip = w.tip(STAGING);
    put(c, "scripts/fix.sh", "true\n");
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "a fix by hand"]);
    // another writer moves staging, so the fix is filed under a new id
    w.file_tasks(&|tree| super::retitled(tree, "a task, moved"));
    let moved = w.tip(STAGING);
    assert_ne!(moved, tip);
    let file = || karo_gate_land_filing::file_staged::file_committed(c, None);
    let said = file();
    assert_eq!((said.code, w.tip(STAGING)), (1, moved));
    assert!(said.stderr.contains("make hand-fix"), "{}", said.stderr);
    let answers = w.common.join("answers.md");
    std::fs::write(&answers, ANSWERS).unwrap();
    let words = ["hand-fix", "keep", "HEAD", &answers.to_string_lossy()].map(str::to_owned);
    let kept = karo_gate_plan::plan::cli(&words, c);
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    let said = file();
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let rows = karo_gate_plan::plan::hand_fix::all(&w.common);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["commit"], w.tip(STAGING).as_str());
}
