// GUARD_EDIT_OK: feature 494 T93 - RED FIRST: the prompt syncs nothing
// THE PROMPT SYNCS NOTHING (494 T93; the GM 2026-12-19: "can't we just completely get rid of the sync that happens on user prompts
// now"): the processes a prompt starts, counted - no sync script, no gate, one git call - whatever state the session's tree is in.

use super::super::claims::GITS;
use super::{git, script, World};

// What one prompt says, and the git calls it made.
fn prompted(w: &World) -> (String, Vec<String>) {
    GITS.with(|g| g.borrow_mut().clear());
    let said = w.prompt("s", "");
    (said, GITS.with(|g| g.borrow().clone()))
}

// Asserts SYNC_IN_LOCK_BOUNDED.prompt_syncs_nothing.
#[test]
fn a_prompt_starts_no_sync_and_asks_git_once() {
    let w = World::new("prompt-syncs-nothing");
    let asked = w.gitdir.join("gate-asked");
    let stub = format!("echo \"$1\" >> {}\nexit 1\n", asked.display());
    script(&w.tree.join("scripts/gates/l7r-gate.sh"), &stub);
    script(&w.clone.join("scripts/gates/l7r-gate.sh"), &stub);
    let quiet = |state: &str| {
        let (said, gits) = prompted(&w);
        assert_eq!(said, "", "{state}");
        assert_eq!(gits, ["ls-files"], "{state}");
        let ran = [w.gitdir.join("sync-args"), asked.clone()].map(|p| p.exists());
        assert_eq!(ran, [false, false], "{state}: the sync script, a gate");
    };
    quiet("clean, nothing to take");
    std::fs::write(w.clone.join("wip.txt"), "mid-task").unwrap();
    quiet("mid-task");
    std::fs::remove_file(w.clone.join("wip.txt")).unwrap();
    // main and develop both ahead: an edit's stale-base check takes them, never the prompt
    w.advance("b.txt", false);
    git(&w.main, &["update-ref", "refs/heads/develop", "HEAD"]);
    let before = git(&w.clone, &["rev-parse", "HEAD"]).out;
    quiet("behind");
    assert_eq!(git(&w.clone, &["rev-parse", "HEAD"]).out, before);
}
