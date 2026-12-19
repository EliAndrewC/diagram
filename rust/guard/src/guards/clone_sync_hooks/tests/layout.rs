// GUARD_EDIT_OK: feature 463 T012 - fixing a guard for the new layout: RED FIRST, clone-sync's derivations in the develop branch layout
// THE DEVELOP BRANCH LAYOUT (feature 463 T012, unit H2; plan D2, D3; FR-008): once the registry names the coordinator's tree
// (`/diagram/.worktrees/coordinator`, whose `.git` is a FILE naming `/diagram/.git`), the prompt finds that tree without a claim,
// reads the lane's lines and its hold from the common directory, says the mid-task notice once from a record there, and a dirty
// tree's test run behind main is told so - each of which joined `.git` onto the tree, or asked `.git` to be a directory, before.

use std::path::Path;

use serde_json::json;

use super::{git, World};
use crate::protocol::Answer;

#[test]
fn the_coordinators_tree_is_found_and_its_lane_read_from_the_common_directory() {
    let w = World::new("layout-lane");
    let tree = w.clone.clone();
    w.solo();
    // no claim: the registry's coordinator tree is the session's (D3), so no unnamed-session notice and no lane yet
    assert!(w.prompt("s", "").is_empty());
    let lane = w.main.join(".git/l7r-lane");
    std::fs::create_dir_all(&lane).unwrap();
    std::fs::write(
        lane.join("lane.jsonl"),
        "{\"event\": \"owed\", \"batch\": \"463-1\", \"line\": \"lane: batch 463-1 landed\"}\n",
    )
    .unwrap();
    std::fs::write(
        lane.join("hold.json"),
        "{\"utc\": \"2999-01-01T00:00:00Z\", \"reason\": \"the cutover\", \"who\": \"the tree c\"}\n",
    )
    .unwrap();
    let said = w.prompt("s", "");
    assert!(
        said.starts_with("lane: batch 463-1 landed\nlane: the lane is HELD"),
        "{said}"
    );
    assert!(
        said.ends_with(&format!("make -C {} lane-release", tree.display())),
        "{said}"
    );
    // the tree gains the exclusion of the main checkout's CLAUDE.md, its `.git` a file
    let local = std::fs::read_to_string(tree.join(".claude/settings.local.json")).unwrap();
    let mirror = w.main.canonicalize().unwrap().join("CLAUDE.md");
    assert!(local.contains(mirror.to_string_lossy().as_ref()), "{local}");
    // a claim naming another tree still loses to the registry's word
    w.claim("t", &w.main.join(".clones/mine"));
    assert!(w.prompt("t", "").starts_with("lane: the lane is HELD"));
}

#[test]
fn the_coordinators_mid_task_notice_is_said_once_and_its_test_run_told_behind_main() {
    let w = World::new("layout-midtask");
    let tree = w.clone.clone();
    std::fs::write(tree.join("wip.txt"), "mid-task").unwrap();
    let full = w.prompt("s", "");
    assert!(
        full.contains(&format!(
            "clone-sync: {} has uncommitted work (mid-task)",
            tree.display()
        )),
        "{full}"
    );
    let again = w.prompt("s", "");
    assert!(!again.contains("mid-task"), "{again}");
    assert!(w.main.join(".git/l7r-said").is_dir());
    // main moves on: the dirty coordinator tree's test run is told it is behind
    std::fs::write(w.main.join("b.txt"), "x").unwrap();
    git(&w.main, &["add", "b.txt"]);
    git(&w.main, &["commit", "-q", "-m", "two"]);
    git(&w.main, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let got = w.run(
        "PreToolUse",
        json!({"session_id": "s", "tool_name": "Bash", "tool_input": {"command": "make quick"}}),
    );
    assert!(
        matches!(&got[..], [Answer::Notice(n)] if n.contains("main has 1 commit(s)")),
        "{got:?}"
    );
}

#[test]
fn a_pool_tree_is_no_sessions_tree() {
    let w = World::new("layout-pool");
    let b1 = w.main.join(".worktrees/b1");
    let b = b1.to_string_lossy();
    assert!(git(&w.main, &["worktree", "add", "-q", "--detach", &b]).ok());
    assert!(!super::super::home(&b1));
    assert!(super::super::home(&w.clone));
    // the checkout is no session's tree once the registry names the coordinator's
    assert!(!super::super::home(&w.main));
    assert!(!super::super::home(Path::new("/")));
}

#[test]
fn a_tree_with_no_git_above_it_keeps_its_own_git_dir() {
    let bare = crate::shared::tempdir::TempDir::new("guard-cs-nogit");
    let at = bare.join("t");
    assert_eq!(super::super::common(&at), at.join(".git"));
    assert!(!super::super::home(&at));
}

// Main moves on one commit the coordinator's tree does not have, `origin/main` following.
fn advance(w: &World) {
    std::fs::write(w.main.join("c.txt"), "x").unwrap();
    git(&w.main, &["add", "c.txt"]);
    git(&w.main, &["commit", "-q", "-m", "three"]);
    git(&w.main, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(w)] if w.contains(words))
}

// 463 T78: an edit in the registry's coordinator tree is routed as today's clone is - claimed, and a clean tree behind main
// fast-forwarded first - where before it was passed with no opinion, its path under no `.clones/`.
#[test]
fn an_edit_in_the_coordinators_tree_is_claimed_and_its_stale_base_fast_forwarded() {
    let w = World::new("layout-edit");
    let tree = w.clone.clone();
    super::script(
        &tree.join("scripts/sync-with-main.sh"),
        "git merge -q --ff-only refs/remotes/origin/main",
    );
    advance(&w);
    let got = w.edit("s", "", &tree.join("a.txt"));
    assert!(
        matches!(&got[..], [Answer::Notice(n)] if n.contains(&format!("clone-sync: {} was a clean clone BEHIND main", tree.display()))),
        "{got:?}"
    );
    let main = git(&w.main, &["rev-parse", "HEAD"]).out;
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]).out, main);
    let claimed = std::fs::read_to_string(w.main.join(".clones/.session-clones/s")).unwrap();
    assert_eq!(claimed, tree.to_string_lossy());
    // the tree's root itself, and a pool tree of the new layout beside it, are no edit of the coordinator's tree
    assert!(w.edit("s", "", &tree.join("")).is_empty());
    assert!(w
        .edit("s", "", &w.main.join(".worktrees/b1/a.txt"))
        .is_empty());
}

// 463 T78: a clean coordinator tree behind main that its sync cannot fast-forward is refused, as a stale clone is.
#[test]
fn a_stale_coordinators_tree_its_sync_cannot_move_is_refused() {
    let w = World::new("layout-stale");
    let tree = w.clone.clone();
    advance(&w);
    assert!(refused(
        &w.edit("s", "", &tree.join("a.txt")),
        &format!("BLOCKED: {} is clean (a new work unit)", tree.display())
    ));
}

// 463 T78: the registry names the coordinator's tree, never the session's name (D3) - so a session named for another clone, or
// for a repository, is not refused there by name; another live session's claim on it still is.
#[test]
fn the_coordinators_tree_is_routed_by_the_registry_never_the_sessions_name() {
    let w = World::new("layout-names");
    let tree = w.clone.clone();
    let a = tree.join("a.txt");
    assert!(w.edit("s", &w.titled("other"), &a).is_empty());
    assert!(w.edit("s", &w.titled("gm-assistant"), &a).is_empty());
    let mut other = super::fake(&["claude"]);
    std::fs::write(
        w.sessions.join(format!("{}.json", other.id())),
        json!({"sessionId": "them"}).to_string(),
    )
    .unwrap();
    w.claim("them", &tree);
    let got = w.edit("s", "", &a);
    let _ = other.kill();
    let _ = other.wait();
    assert!(
        refused(&got, "already occupied by another live session (them)"),
        "{got:?}"
    );
}

// 463 T146 (the GM, 2026-12-03, naming his coordinating session `Diagram`): in the layout a session may carry any name, the
// repository's own included - its first prompt says neither of the unnamed-session notices (the old clones layout keeps both,
// `an_unnamed_session_is_told_once`).
#[test]
fn a_session_named_after_the_repository_is_not_told_to_rename_in_the_layout() {
    let w = World::new("layout-unnamed");
    w.solo();
    for (sid, title) in [("g", w.titled("diagram")), ("u", String::new())] {
        let said = w.prompt(sid, &title);
        assert!(!said.contains("/rename"), "{said}");
    }
}

// `develop` one commit past the coordinator's tree and main (the correctness tier promoted work the tree lacks), the tree left clean
// at main's tip.
pub(super) fn developed(w: &World, tree: &Path) -> String {
    std::fs::write(tree.join("d.txt"), "x").unwrap();
    git(tree, &["add", "d.txt"]);
    git(tree, &["commit", "-q", "-m", "promoted"]);
    git(tree, &["update-ref", "refs/heads/develop", "HEAD"]);
    git(tree, &["checkout", "-q", "--detach", "HEAD~1"]);
    git(&w.main, &["rev-parse", "refs/heads/develop"]).out
}

// 463 T100: the coordinator's tree tracks `develop` in the new layout (the tools build from it and its builders start there, 464
// T62; its filings go onto `staging`, which `develop` is promoted from) - so a clean tree holding main but not `develop`'s tip is
// stale, and its sync-in, which takes `develop` there, is run first.
#[test]
fn a_coordinators_tree_behind_develop_is_brought_to_it() {
    let w = World::new("layout-develop");
    let tree = w.clone.clone();
    let develop = developed(&w, &tree);
    super::script(
        &tree.join("scripts/sync-with-main.sh"),
        "git merge -q --ff-only refs/heads/develop",
    );
    let got = w.edit("s", "", &tree.join("a.txt"));
    assert!(
        matches!(&got[..], [Answer::Notice(n)] if n.contains(&format!("clone-sync: {} was a clean clone BEHIND develop", tree.display()))),
        "{got:?}"
    );
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]).out, develop);
}

// 463 T100: a clean coordinator tree behind `develop` that its sync cannot move is refused, naming `develop`.
#[test]
fn a_coordinators_tree_behind_develop_its_sync_cannot_move_is_refused() {
    let w = World::new("layout-develop-stale");
    let tree = w.clone.clone();
    developed(&w, &tree);
    let got = w.edit("s", "", &tree.join("a.txt"));
    assert!(refused(&got, "but behind develop, a stale base"), "{got:?}");
}

// The coordinator's tree's switch record set to `hand-in-base` `staged`, committed there so the tree stays clean.
fn staged(tree: &Path) {
    std::fs::create_dir_all(tree.join("docs/settings")).unwrap();
    std::fs::write(
        tree.join("docs/settings/switches.json"),
        json!({"hand-in-base": {"state": "staged"}}).to_string(),
    )
    .unwrap();
    git(tree, &["add", "docs/settings/switches.json"]);
    git(tree, &["commit", "-q", "-m", "staged"]);
}

// 477 T452: under the staged tiers the coordinator's tree takes `develop` (its filings go onto `staging`), never GitHub main, whose
// commits promotion's integrate brings - so a clean tree holding `develop` but not main's newest commit is no stale base: its edit
// is let through, nothing merged; and a dirty tree's test run is told nothing of main. `develop` still binds it.
#[test]
fn a_staged_coordinators_tree_is_never_judged_against_main() {
    let w = World::new("layout-staged");
    let tree = w.clone.clone();
    staged(&tree);
    let head = git(&tree, &["rev-parse", "HEAD"]).out;
    git(&tree, &["update-ref", "refs/heads/develop", "HEAD"]);
    advance(&w);
    let got = w.edit("s", "", &tree.join("a.txt"));
    assert!(got.is_empty(), "{got:?}");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]).out, head);
    std::fs::write(tree.join("wip.txt"), "mid-task").unwrap();
    let ran = w.run(
        "PreToolUse",
        json!({"session_id": "s", "tool_name": "Bash", "tool_input": {"command": "make quick"}}),
    );
    assert!(ran.is_empty(), "{ran:?}");
    std::fs::remove_file(tree.join("wip.txt")).unwrap();
    developed(&w, &tree);
    let got = w.edit("s", "", &tree.join("a.txt"));
    assert!(refused(&got, "but behind develop, a stale base"), "{got:?}");
}

// 494 T45: the prompt's notice names what the tree took - under the staged tiers `develop`, where it said main.
#[test]
fn a_staged_coordinators_prompt_says_it_took_develop() {
    let w = World::new("layout-staged-said");
    staged(&w.clone);
    let said = w.prompt("s", "");
    let want = format!(
        "clone-sync: auto-synced {} with develop (git)",
        w.clone.display()
    );
    assert!(said.starts_with(&want), "{said}");
}
