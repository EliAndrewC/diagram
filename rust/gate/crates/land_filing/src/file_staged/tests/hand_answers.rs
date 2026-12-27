// A fix made by hand stops the coordinator's filing until its answers are kept, whichever way it is filed.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file_committed;
use super::{file, World, STAGED};

const FIX: &str = "scripts/fix.sh";

// Would catch a fix filed with no answers, one stopped with them, and answers left behind by the replay.
// Asserts HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit.
#[test]
fn a_hand_fix_is_filed_only_with_its_answers_and_they_follow_it() {
    let w = World::new("file-staged-hand-fix", STAGED);
    let tip = w.rev(STAGING);
    put(&w.root, FIX, "true\n");
    let said = file(&w.root, "a fix by hand", &[FIX.to_owned()], None);
    assert_eq!((said.code, w.rev(STAGING)), (1, tip.clone()));
    let head = w.rev("HEAD");
    for part in [
        &*format!("  {} a fix by hand\n", &head[..10]),
        "make hand-fix COMMIT=<commit> ANSWERS=<file>. Then: make file-staged COMMITTED=1",
    ] {
        assert!(said.stderr.contains(part), "{}", said.stderr);
    }
    assert_eq!(file_committed(&w.root, None).code, 1);
    assert_eq!(w.rev(STAGING), tip);
    w.answered();
    // a hand-in moves staging meanwhile, so the fix is replayed under a new id
    w.hand_in(&[("docs/other.md", "another's\n")]);
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let filed = w.rev(STAGING);
    assert_ne!(filed, head);
    let kept = |id: &str| w.root.join(format!(".git/l7r-hand-fixes/{id}.json"));
    assert!(kept(&filed).is_file() && !kept(&head).exists());
}

// Would catch the coordinator's own template, or a dispatch's pages in a paperwork tree, asked for answers, and code let through there.
// Asserts HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit.
#[test]
fn the_coordinator_s_own_files_and_a_dispatch_s_pages_are_asked_nothing() {
    let w = World::new("file-staged-hand-fix-not", STAGED);
    put(&w.root, "docs/settings/status-line.jinja", "a line\n");
    let said = file(&w.root, "the status line", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let entry = "docs/process/process-decisions.md";
    put(&w.root, entry, "A decision.\n");
    let said = file(&w.root, "its entry", &[entry.to_owned()], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let paper = super::paperwork::tree(&w, "paperwork-close-out", true);
    let filed = |path: &str, subject: &str| {
        put(&paper, path, "true\n");
        git(&paper, &["add", "-A"]);
        git(&paper, &["commit", "-qm", subject]);
        file_committed(&paper, None)
    };
    let said = filed("docs/a-page.md", "a close-out's page");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let said = filed(FIX, "code, by hand");
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains("code, by hand"), "{}", said.stderr);
}
