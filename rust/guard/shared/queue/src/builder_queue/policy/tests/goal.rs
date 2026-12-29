// The open tasks that serve a goal: found by type, title or token line, each with whether a builder could start it.

use super::designated::{designate, tasks};
use super::*;
use crate::builder_queue::policy::designated::standing;
use crate::builder_queue::policy::goal::{open_to, serving, words};
use crate::builder_queue::policy::on_main::{At, Owed};
use karo_lane::pool_hold::designated::Goal;

fn own(clone: &Path, name: &str, header: &str) {
    let id = name.trim_end_matches(".md");
    put(
        &clone.join("specs/open/standalone-tasks").join(name),
        &format!("---\nid: {id}\n{header}\n---\n\ntext\n"),
    );
}

// Would catch: a task found by its title alone, a word inside another taken for one, a small word finding everything, and a task that waits,
// is held or is outside the designation told as what it is not.
// Asserts POOL_TREES_KEPT_BUSY.designated_for_a_goal.
#[test]
fn tasks_that_serve_a_goal_are_found_with_whether_they_can_start() {
    let (_dir, clone) = world("goal", "");
    tasks(
        &clone,
        "470-dep",
        "- [ ] T1 unrelated\n- [ ] T2 fewer Tokens a turn\n- [ ] T3 [waits-on: F470.T1] token use\n- [ ] T4 a betoken word\n- [x] T5 token, done\n- [ ] T6 [measure] tokens of which, what, how, whether, which, what, how\n",
    );
    own(
        &clone,
        "S1.md",
        "title: the launches\ntype: Hook, Token-efficiency",
    );
    own(
        &clone,
        "S2.md",
        "title: reads\ntype: Hook\ntokens-saved: 5M/week",
    );
    own(&clone, "S3.md", "title: a hook\ntype: Hook\nfigure: tokens");
    let all = |goal: &str| serving(&clone, &ranked(&clone, ""), goal);
    let found = all("the token savings");
    let mut names: Vec<&str> = found.iter().map(|s| s.name.as_str()).collect();
    let last = found.iter().position(|s| s.waits.is_some()).unwrap();
    assert!(found[last..].iter().all(|s| s.waits.is_some()));
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "470 T2",
            "470 T3",
            "470 T6",
            "standalone S1",
            "standalone S2"
        ]
    );
    let of = |name: &str| found.iter().find(|s| s.name == name).unwrap();
    assert_eq!(of("470 T2").waits, None);
    assert_eq!(
        of("470 T2").said(),
        "470 T2 (can start) - fewer Tokens a turn"
    );
    assert!(of("470 T3").said().starts_with("470 T3 (cannot start: "));
    assert!(of("470 T6")
        .waits
        .as_ref()
        .unwrap()
        .starts_with("too large for a brief, "));
    // one handed in, one the ranking speaks of nowhere, and one in a tree
    let mut r = ranked(&clone, "");
    r.owed.push(Owed {
        key: "461".to_owned(),
        task: "T83".to_owned(),
        commit: String::new(),
        inside: None,
        at: At::Staging,
        rest: Vec::new(),
    });
    let built = |r: &Ranking| serving(&clone, r, "carry")[0].waits.clone().unwrap();
    assert_eq!(built(&r), "handed in");
    r.owed.clear();
    assert!(built(&r).starts_with("the ranking names it nowhere"));
    assert_eq!(all("held")[0].waits.as_deref(), Some("a tree holds it"));
    // outside a designation it still could start, and is open to be taken until it is in or left out
    designate(&clone, &["470 T3"], &[]);
    let set = standing(&clone).unwrap();
    let mut goal = Goal::default();
    goal.left
        .insert("standalone S1".to_owned(), "small".to_owned());
    let now = open_to(all("token"), &set, &goal);
    let now: Vec<_> = now
        .iter()
        .map(|s| (s.name.as_str(), s.waits.is_some()))
        .collect();
    assert_eq!(
        now,
        [
            ("470 T2", false),
            ("standalone S2", false),
            ("470 T6", true)
        ]
    );
    assert_eq!(
        words("Fewer maps, for the GM's gas"),
        ["fewer", "map", "gas"]
    );
    assert!(words("for the").is_empty());
}
