// `make builder-next` walks the ranking as the pool-idle Stop does and names the first pick the handout serves. Where `make
// builder-tree` refuses the ranking's first, here for the builder count, that is a lower one: the task building its own feature's open
// tooling fix. It is briefed with the `SCHED_OK` the brief's departure test asks, each piece passed said with its refusal.

use l7r_gate_core::ci::fixtures::task_files;
use l7r_gate_core::ci::fixtures::{git, put};

use super::{ask, run};
use crate::tests::OPEN_SPEC;
use crate::told::layout_world;
use crate::world::common_of;

// Asserts POOL_TREES_KEPT_BUSY.next_named: the pick is named with its command, its tasks read on `staging`.
// Would catch: a ranking, or the walk over it, asking git where `staging` or `develop` stands once for each feature it reads.
#[test]
fn builder_next_asks_where_the_branches_stand_as_often_for_many_features_as_for_few() {
    let (_dir, root) = layout_world("queue-walk-asks");
    let staged = r#"{"hand-in-base": {"state": "staged"}}"#;
    put(&root, "docs/settings/switches.json", staged);
    // enough features that their files are read over one listing of the spec root, as the repository's are
    let asked = |features: usize| {
        for n in 0..features {
            let dir = format!("specs/open/features/{}-x", 9001 + n);
            task_files(&root.join(&dir), "- [ ] T01 open\n");
            put(&root, &format!("{dir}/spec.md"), OPEN_SPEC);
        }
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "tasks"]);
        for name in ["refs/heads/staging", "refs/heads/develop"] {
            git(&root, &["update-ref", name, "HEAD"]);
        }
        let count = std::rc::Rc::new(std::cell::Cell::new(0));
        let asks = std::rc::Rc::clone(&count);
        let answers = std::rc::Rc::new(move |cmd: &std::process::Command, _: &str| {
            let asked = cmd.get_args().any(|a| a == "rev-parse");
            asks.set(asks.get() + usize::from(asked));
            None
        });
        let before = l7r_os::spawn::answering(Some(answers));
        let r = run("builder-next", &[], &root, 3);
        let said = r.stdout + &r.stderr;
        l7r_os::spawn::answering(before);
        assert!(said.contains("make builder-brief T=T01 F=9001"), "{said}");
        count.get()
    };
    assert_eq!(asked(20), asked(40));
}

// Asserts POOL_TREES_KEPT_BUSY.next_named.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn at_the_count_builder_next_names_the_tooling_fix_s_task_below_the_first() {
    let (_dir, root) = layout_world("queue-walk");
    let file = |fix: &str| {
        task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 open\n");
        task_files(&root.join("specs/open/features/9002-y"), fix);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "tasks"]);
        git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
        l7r_gate_task_tree::world::develops(&root);
    };
    for dir in ["9001-x", "9002-y"] {
        put(
            &root,
            &format!("specs/open/features/{dir}/spec.md"),
            OPEN_SPEC,
        );
    }
    put(
        &root,
        "specs/open/features/9002-y/arbiter.jsonl",
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end the attempt\"}\n",
    );
    file("- [ ] T02 the round arbiter's fix (ask:x-stuck)\n");
    let next = |builders: usize| run("builder-next", &[], &root, builders).stdout;
    // under the count: the ranking's first
    let said = next(3);
    assert!(
        said.contains("\n  make builder-brief T=T01 F=9001 KIND=fix\n"),
        "{said}"
    );
    assert!(
        !said.contains("passed over, ranked above the pick"),
        "{said}"
    );
    // at the count: 9001 T01 refused, the task building the open fix named
    let said = next(0);
    assert!(
        said.starts_with(
            "builder-next: 9002 T02, open in specs/open/features/9002-y/tasks/F9002.T02.md, the scheduling policy's pick"
        ),
        "{said}"
    );
    assert!(
        said.contains("\n  make builder-brief T=T02 F=9002 KIND=fix SCHED_OK=\"9002 T02 past 9001 T01: refused by the handout\"\n"),
        "{said}"
    );
    assert!(
        said.contains("  passed over, ranked above the pick - make builder-tree refuses it now: 9001 T01 (builder-tree refuses every tree: 0 builders' trees are held, at or past the builder count of 0)\n"),
        "{said}"
    );
    // every pick refused (9002's line builds no fix): the ranking's first
    file("- [ ] T02 open\n");
    let said = next(0);
    assert!(
        said.starts_with(
            "builder-next: 9001 T01, open in specs/open/features/9001-x/tasks/F9001.T01.md"
        ),
        "{said}"
    );
    assert!(!said.contains("SCHED_OK"), "{said}");
}

// While `make builder-tree` stands refused for the clone's own commits (`l7r_lane::clone_refused`) every take is refused, a repair's
// too, until `staging` or `origin/main` moves. `make builder-next` and `make builder-done`'s next dispatch then name no pick and say
// the refusal and its route in its place; once `staging` moves the pick is named again.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn while_every_take_is_refused_for_the_clone_s_own_commits_no_pick_is_named() {
    let (_dir, root) = layout_world("queue-clone-refused");
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 open\n");
    put(&root, "specs/open/features/9001-x/spec.md", OPEN_SPEC);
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
        said.contains("\n  make builder-brief T=T01 F=9001 KIND=fix\n"),
        "{said}"
    );
}
