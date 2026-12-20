// THE SESSION CLONE'S OWN RULES (476 T12, step 11's unit R-H2): the cases of the code only the old shape reaches - a session's name
// routed to `.clones/<name>`, the forbidden names, the unnamed-session notice, a claim naming the clone at the prompt, a clone's
// own objects and its sync-in against main alone - on the template's clone with no registry. In the develop branch layout the
// registry names the coordinator's tree before any of them is asked (`tests.rs` holds that shape's cases), so each answers nothing
// there; R0, last, deletes this file with the code it covers. Do not add a case here for a rule the new shape reaches.

use serde_json::json;

use super::layout::developed;
use super::unwind::{as_it_was, conflicting};
use super::{git, refused, told, World};
use l7r_hooks::protocol::Event;

#[test]
fn an_edit_into_no_clone_or_a_clones_root_is_let_through() {
    let w = World::clones("through");
    let me = w.titled("mine");
    assert!(w.edit("s", &me, &w.main.join(".clones/mine/")).is_empty());
    assert!(w
        .edit("s", &me, &w.main.join(".clones/ghost/a.txt"))
        .is_empty());
    assert!(w.edit("s", &me, &w.clone.join("a.txt")).is_empty());
}

#[test]
fn a_forbidden_name_or_another_sessions_clone_is_refused() {
    let w = World::clones("names");
    let a = w.clone.join("a.txt");
    let got = w.edit("s", &w.titled("gm-assistant"), &a);
    assert!(refused(&got, "has no distinct name"), "{got:?}");
    assert!(
        refused(&got, "(CLAUDE.md 'Worktrees' - forbidden clone names)"),
        "{got:?}"
    );
    let gm = w.main.join(".clones/gm-assistant");
    std::fs::create_dir_all(gm.join(".git")).unwrap();
    let got = w.edit("s", "", &gm.join("a.txt"));
    assert!(refused(&got, "is a FORBIDDEN clone name (a repository's name, not a session). Work in .clones/<your-session-name>."), "{got:?}");
    assert!(
        refused(&got, "(CLAUDE.md 'Worktrees' - forbidden clone names)"),
        "{got:?}"
    );
    assert!(refused(
        &w.edit("s", &w.titled("other"), &gm.join("a.txt")),
        "(this session resolves to"
    ));
    let got = w.edit("s", &w.titled("other"), &a);
    assert!(refused(&got, "this session's clone is"), "{got:?}");
    assert!(
        refused(&got, "(CLAUDE.md 'Worktrees' - name-routing guard)"),
        "{got:?}"
    );
}

// The transcript reads one Edit of `a.txt` in the clone makes (`Session::reads`).
fn edit_reads(w: &World, transcript: &str) -> u32 {
    let input = json!({"session_id": "s", "transcript_path": transcript, "tool_name": "Edit", "tool_input": {"file_path": w.clone.join("a.txt").to_string_lossy()}});
    let session = w.session(&input);
    let event = Event {
        name: "PreToolUse".to_owned(),
        input,
    };
    let got = super::judge(&super::Ctx {
        event: &event,
        session: &session,
        main: w.main.clone(),
        tree: w.tree.clone(),
    });
    assert!(got.is_empty(), "{got:?}");
    session.reads.get()
}

// 451 T384: a dirty clone's Edit is let through without the session's name, so it reads no transcript (the name was asked first:
// one read, the whole transcript where it holds no `/rename`); a clean clone's still asks it, to judge where the edit is routed.
#[test]
fn a_dirty_clones_edit_reads_no_transcript() {
    let w = World::clones("lazy-name");
    let me = w.titled("mine");
    assert!(edit_reads(&w, &me) >= 1);
    std::fs::write(w.clone.join("wip.txt"), "x").unwrap();
    assert_eq!(edit_reads(&w, &me), 0);
}

// Main's commit the clone has not fetched: its count is unknown, so the notice says `new`.
#[test]
fn a_dirty_clones_run_behind_an_unfetched_main_is_told_of_new_commits() {
    let w = World::clones("unfetched");
    w.claim("s", &w.clone);
    std::fs::write(w.clone.join("wip.txt"), "x").unwrap();
    git(
        &w.main,
        &["commit", "-q", "--allow-empty", "-m", "unfetched"],
    );
    git(&w.main, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let got = super::make_in(&w, "make quick");
    assert!(told(&got, "main has new commit(s)"), "{got:?}");
}

#[test]
fn an_unnamed_session_is_told_once() {
    let w = World::clones("unnamed");
    assert!(w.prompt("", "").is_empty());
    assert!(w.prompt("s", "").contains("does not resolve"));
    assert!(w.prompt("s", "").is_empty());
    assert!(w
        .prompt("g", &w.titled("diagram"))
        .contains("resolves to the FORBIDDEN '.clones/diagram'"));
    assert!(w.prompt("n", &w.titled("mine")).is_empty());
    w.claim("gone", &w.main.join(".clones/ghost"));
    assert!(w.prompt("gone", "").is_empty());
    // a session that claims its clone is told nothing more, and at its start the clone's settings exclude the mirror's CLAUDE.md
    w.claim("s", &w.clone);
    assert!(w.prompt("s", "").is_empty());
    let start = json!({"session_id": "s", "source": "compact"});
    assert!(w.run("SessionStart", start).is_empty());
    let local = std::fs::read_to_string(w.clone.join(".claude/settings.local.json")).unwrap();
    assert!(local.contains("CLAUDE.md"), "{local}");
    // a claim naming a clone that is gone starts with nothing written there
    let gone = json!({"session_id": "gone", "source": "startup"});
    assert!(w.run("SessionStart", gone).is_empty());
    assert!(!w.main.join(".clones/ghost").exists());
}

#[test]
fn a_pool_tree_of_a_clone_is_no_sessions_tree() {
    let w = World::clones("pool");
    let b1 = w.main.join(".clones/mine-b1");
    let b = b1.to_string_lossy();
    assert!(git(&w.clone, &["worktree", "add", "-q", "--detach", &b]).ok());
    assert!(!super::super::home(&b1));
    assert!(super::super::home(&w.clone));
    assert!(!super::super::home(&w.main.join(".clones/ghost")));
}

// 463 T100: the clone is judged against main alone - its sync-in takes main, never `develop`.
#[test]
fn a_clone_is_not_judged_against_develop() {
    let w = World::clones("clone-develop");
    developed(&w, &w.clone.clone());
    assert!(w.edit("s", "", &w.clone.join("a.txt")).is_empty());
}

#[test]
fn a_clones_sync_in_that_stops_on_a_conflict_is_aborted_and_the_files_named() {
    let w = World::clones("unwind-clone");
    conflicting(&w, &w.clone, "origin/main");
    let head = git(&w.clone, &["rev-parse", "HEAD"]).out;
    let got = w.edit("s", "", &w.clone.join("a.txt"));
    assert!(as_it_was(&w.clone), "{got:?}");
    assert_eq!(git(&w.clone, &["rev-parse", "HEAD"]).out, head);
    let c = w.clone.display();
    let why = format!(
        "could not fast-forward it. Its merge stopped on a conflict in f and was aborted. Resolve it by hand: \
cd {c} && scripts/sync-with-main.sh sync-in"
    );
    assert!(refused(&got, &why), "{got:?}");
}
