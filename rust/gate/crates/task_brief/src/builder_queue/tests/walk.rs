// 470 T164: `make builder-next` named the ranking's first pick without asking the handout's refusal, so where `make builder-tree`
// refused it - here the builder count - a lower pick it would serve, the task building its own feature's open tooling fix (477
// T643), went unnamed. It walks the ranking as the pool-idle Stop does (470 T160) and names the first pick the handout serves,
// briefed with the `SCHED_OK` the brief's departure test asks, each piece passed said with its refusal.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{ask, run};
use crate::told::layout_world;
use crate::world::common_of;

// Asserts POOL_TREES_KEPT_BUSY.next_named.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn at_the_count_builder_next_names_the_tooling_fix_s_task_below_the_first() {
    let (_dir, root) = layout_world("queue-walk");
    let file = |fix: &str| {
        put(&root, "specs/9001-x/tasks.md", "- [ ] T01 open\n");
        put(&root, "specs/9002-y/tasks.md", fix);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "tasks"]);
        git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    };
    for (dir, line) in [
        ("9001-x", "T01 fix crates=rust/guard files=-\n"),
        ("9002-y", "T02 fix crates=rust/gate files=-\n"),
    ] {
        put(&root, &format!("specs/{dir}/queue.txt"), line);
    }
    put(
        &root,
        "specs/9002-y/arbiter.jsonl",
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end the attempt\"}\n",
    );
    file("- [ ] T02 the round arbiter's fix (ask:x-stuck)\n");
    let next = |builders: usize| run("builder-next", &[], &root, "", builders).stdout;
    // under the count: the ranking's first
    let said = next(3);
    assert!(
        said.contains(
            "\n  make builder-brief T=T01 F=9001 KIND=fix CRATE=\"rust/guard\" ENTRY=1\n"
        ),
        "{said}"
    );
    assert!(
        !said.contains("passed over, ranked above the pick"),
        "{said}"
    );
    // at the count: 9001 T01 refused, the task building the open fix named
    let said = next(0);
    assert!(
        said.starts_with("builder-next: 9002 T02, line 1 of specs/9002-y/queue.txt, the scheduling policy's pick"),
        "{said}"
    );
    assert!(
        said.contains("\n  make builder-brief T=T02 F=9002 KIND=fix CRATE=\"rust/gate\" ENTRY=1 SCHED_OK=\"9001 T01 refused by the handout\"\n"),
        "{said}"
    );
    assert!(
        said.contains("  passed over, ranked above the pick - make builder-tree refuses it now: 9001 T01 (builder-tree refuses every tree: 0 builders' trees are held, at or past the builder count of 0)\n"),
        "{said}"
    );
    // every pick refused (9002's line builds no fix): the ranking's first, as before
    file("- [ ] T02 open\n");
    let said = next(0);
    assert!(
        said.starts_with("builder-next: 9001 T01, line 1 of specs/9001-x/queue.txt"),
        "{said}"
    );
    assert!(!said.contains("SCHED_OK"), "{said}");
}

// RED FIRST (477 T134): while `make builder-tree` stands refused for the clone's own commits (`l7r_lane::clone_refused`, 477
// T133) every take is refused, a repair's too, until `staging` or `origin/main` moves; `make builder-next` and `make
// builder-done`'s next dispatch still named the ranking's first as the pick. They now name no pick and say the refusal and its
// route in its place; once `staging` moves the pick is named again.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn while_every_take_is_refused_for_the_clone_s_own_commits_no_pick_is_named() {
    let (_dir, root) = layout_world("queue-clone-refused");
    put(&root, "specs/9001-x/tasks.md", "- [ ] T01 open\n");
    put(
        &root,
        "specs/9001-x/queue.txt",
        "T01 fix crates=rust/guard files=-\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "tasks"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD~1"]);
    let common = common_of(&root);
    l7r_lane::clone_refused::record(
        &common,
        "builder-tree: refused - file them: make file-staged MSG=\"<subject>\"\n",
    )
    .unwrap();
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(!said.contains("make builder-brief"), "{said}");
    assert!(
        said.starts_with("builder-next: no pick - make builder-tree refuses every take until staging or origin/main moves: refused - file them: make file-staged MSG=\"<subject>\" (477 T133)\n"),
        "{said}"
    );
    let p = crate::builder_tree::pool(&root).unwrap();
    let next = crate::builder_queue::dispatch(&p, "9001");
    assert!(!next.contains("make builder-brief"), "{next}");
    assert!(
        next.starts_with("no next dispatch: make builder-tree refuses every take until staging or origin/main moves: refused - file them: make file-staged MSG=\"<subject>\" (477 T133)\n"),
        "{next}"
    );
    // filed: staging moved, the record holds nothing and the pick is named again
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(
        said.contains(
            "\n  make builder-brief T=T01 F=9001 KIND=fix CRATE=\"rust/guard\" ENTRY=1\n"
        ),
        "{said}"
    );
}
