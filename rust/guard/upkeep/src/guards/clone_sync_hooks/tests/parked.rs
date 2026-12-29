// The parked clone: an edit in a clone the cutover to the develop branch layout marked parked-pending is refused, naming the
// coordinator's tree.

use serde_json::json;

use super::{refused, World};
use karo_hooks::protocol::Answer;

// Once the cutover marks the old clone parked-pending (`PARKED_PENDING` in its git common directory), every edit in it is refused, clean
// or dirty, by any session, naming the marker's coordinator tree; a marker naming none still refuses.
#[test]
fn an_edit_in_a_clone_the_cutover_parked_is_refused_naming_the_coordinators_tree() {
    let w = World::clones("parked");
    let a = w.clone.join("docs/a.md");
    assert!(w.edit("s", "", &a).is_empty());
    let marker = w.clone.join(".git").join(karo_text::layout::PARKED_PENDING);
    let coord = w.main.join(".worktrees/coordinator");
    let text = json!({"since": "2026-12-02T07:00:00Z", "coordinator": coord.to_string_lossy()})
        .to_string();
    std::fs::write(&marker, text).unwrap();
    let got = w.edit("s", "", &a);
    assert!(refused(&got, "is PARKED"), "{got:?}");
    assert!(
        refused(&got, &format!("Work in {}, not here.", coord.display())),
        "{got:?}"
    );
    assert!(!refused(&got, "so no work lands from it"), "{got:?}");
    assert!(!refused(&got, "(463 step 8"), "{got:?}");
    assert!(refused(&got, "at 2026-12-02T07:00:00Z"), "{got:?}");
    std::fs::write(w.clone.join("wip.txt"), "x").unwrap();
    assert!(refused(&w.edit("other", "", &a), "is PARKED"));
    std::fs::write(&marker, "not json").unwrap();
    let got = w.edit("s", "", &a);
    let registry = w.main.join(".git").join(karo_text::builder_pool::FILE);
    let named = format!("the `coordinator` entry of {}.", registry.display());
    assert!(
        refused(&got, &format!("Work in the coordinator's tree, {named}")),
        "{got:?}"
    );
    assert!(!refused(&got, " at "), "{got:?}");
}

// The cutover's restore may run from the parked clone, so the refusal is an edit's alone: `make layout-restore STEP=cutover`
// in the parked clone, clean or dirty, by a session that claims it, is refused nothing - while an Edit or Write there still is.
#[test]
fn the_cutovers_restore_still_runs_in_the_parked_clone() {
    let w = World::clones("parked-restore");
    let marker = w.clone.join(".git").join(karo_text::layout::PARKED_PENDING);
    std::fs::write(&marker, json!({"coordinator": "/c"}).to_string()).unwrap();
    w.claim("s", &w.clone);
    let restore = format!(
        "cd {} && make layout-restore STEP=cutover",
        w.clone.display()
    );
    let run = |w: &World| {
        w.run(
            "PreToolUse",
            json!({"session_id": "s", "tool_name": "Bash", "tool_input": {"command": restore}}),
        )
    };
    let not_refused = |got: &[Answer]| !got.iter().any(|a| matches!(a, Answer::Refuse(_)));
    assert!(not_refused(&run(&w)));
    std::fs::write(w.clone.join("wip.txt"), "x").unwrap();
    let got = run(&w);
    assert!(not_refused(&got), "{got:?}");
    assert!(refused(
        &w.edit("s", "", &w.clone.join("a.txt")),
        "is PARKED"
    ));
}
