// 468 T174: a fix-up carry onto `staging` meeting a conflict in a feature's `tasks.md` takes the union, never a stop - lane-174's
// r231 (64585bd5df) edited 468 T165's open box where `staging` had archived it (the tick, `make land`), and lane-172's r229
// (5405ca032a) edited 470 T122's where `staging` had filed others beside it: each kept at `refs/l7r/fixup-ended/` for a hand carry.
// Here (491 T17) the conflicts' decider on outcomes as given; the union's own rules are `land_carry`'s tests, and a union carried
// against a repository is [`super::e2e`]'s.

use crate::run::snapshot_base::hunks::Taken;

use super::super::conflicts::{next, Conflicts, Edit, Outcome, Step};
use super::super::onto::Stop;

const TASKS: &str = "specs/468-x/tasks.md";

// Path `p`'s stop at `stage`, its blob `b<stage>`.
fn stop(p: &str, stage: &str) -> Stop {
    (
        "100644".to_owned(),
        format!("b{stage}"),
        stage.to_owned(),
        p.to_owned(),
    )
}

// Path `p`'s three stages.
fn three(p: &str) -> Vec<Stop> {
    ["1", "2", "3"].iter().map(|s| stop(p, s)).collect()
}

// The text `t` staged at path `p`.
fn stage(p: &str, t: &str) -> Step {
    let (path, mode, text) = (p.to_owned(), "100644".to_owned(), t.as_bytes().to_vec());
    Step::Do(Edit::Stage { path, mode, text })
}

// The tree read into the scratch index.
fn read() -> Vec<Outcome> {
    vec![Outcome::Done(true)]
}

// The tree read, then the outcomes `then`, in order.
fn after(then: Vec<Outcome>) -> Vec<Outcome> {
    read().into_iter().chain(then).collect()
}

// r231's case: the union of a tasks.md's three sides is staged and the index written - no path taken hunk by hunk, so no compile check.
#[test]
fn a_tasks_md_conflict_is_carried_as_the_union() {
    let stops = three(TASKS);
    let c = Conflicts::new(&stops, false);
    assert_eq!(next(&c, &[]), Step::Do(Edit::ReadTree));
    let mut done = read();
    let union = Edit::Union {
        blobs: ["b1".to_owned(), "b2".to_owned(), "b3".to_owned()],
    };
    assert_eq!(next(&c, &done), Step::Do(union));
    done.push(Outcome::Union(Ok("the union\n".to_owned())));
    assert_eq!(next(&c, &done), stage(TASKS, "the union\n"));
    done.push(Outcome::Done(true));
    assert_eq!(next(&c, &done), Step::Do(Edit::Write));
    done.push(Outcome::Written(Some(0), "tree\n".to_owned()));
    assert_eq!(next(&c, &done), Step::End(Ok(("tree".to_owned(), false))));
}

// Two edits of one task's box stop, the path named with why; a tasks.md taken beside a code file in conflict stops naming only the
// code file where no `hunks` are taken.
#[test]
fn a_tasks_md_the_union_cannot_settle_stops_naming_it() {
    let stops = three(TASKS);
    let c = Conflicts::new(&stops, false);
    let mut done = read();
    done.push(Outcome::Union(Err("two edits of T2".to_owned())));
    let why = format!("{TASKS} (two edits of T2)");
    assert_eq!(next(&c, &done), Step::End(Err(why)));
    let stops = [three(TASKS), three("rust/b.rs")].concat();
    let c = Conflicts::new(&stops, false);
    let mut done = read();
    done.push(Outcome::Union(Ok("u".to_owned())));
    done.push(Outcome::Done(true));
    assert_eq!(next(&c, &done), Step::End(Err("rust/b.rs".to_owned())));
}

// A tasks.md `staging` deleted where the fix-up edited it has no union to take: the carry stops naming it, no union asked.
#[test]
fn a_tasks_md_one_side_deleted_stops() {
    let stops = [stop(TASKS, "1"), stop(TASKS, "3")];
    let c = Conflicts::new(&stops, false);
    assert_eq!(next(&c, &read()), Step::End(Err(TASKS.to_owned())));
}

// 468 T177 (f242): with `hunks` (an ejected change's partial carry), a tasks.md the union cannot settle is taken hunk by hunk as
// before 468 T174, never a stop - its text staged with `staging`'s mode - and a tasks.md `staging` deleted stays absent.
#[test]
fn with_hunks_a_tasks_md_the_union_cannot_settle_is_taken_hunk_by_hunk() {
    let stops = three(TASKS);
    let c = Conflicts::new(&stops, true);
    let mut done = read();
    done.push(Outcome::Union(Err("two edits of T2".to_owned())));
    let blobs = [
        Some("b1".to_owned()),
        Some("b2".to_owned()),
        Some("b3".to_owned()),
    ];
    assert_eq!(next(&c, &done), Step::Do(Edit::Take { blobs }));
    done.push(Outcome::Taken(Some(Taken::Text(b"staging's\n".to_vec()))));
    assert_eq!(next(&c, &done), stage(TASKS, "staging's\n"));
    done.push(Outcome::Done(true));
    done.push(Outcome::Written(Some(0), "tree\n".to_owned()));
    assert_eq!(next(&c, &done), Step::End(Ok(("tree".to_owned(), true))));
    let stops = [stop(TASKS, "1"), stop(TASKS, "3")];
    let c = Conflicts::new(&stops, true);
    let blobs = [Some("b1".to_owned()), None, Some("b3".to_owned())];
    assert_eq!(next(&c, &read()), Step::Do(Edit::Take { blobs }));
    let mut done = read();
    done.push(Outcome::Taken(Some(Taken::Absent)));
    assert_eq!(
        next(&c, &done),
        Step::Do(Edit::Remove {
            path: TASKS.to_owned()
        })
    );
    // a text taken where `staging` lacks the path is removed as well
    let mut done = read();
    done.push(Outcome::Taken(Some(Taken::Text(b"t\n".to_vec()))));
    assert_eq!(
        next(&c, &done),
        Step::Do(Edit::Remove {
            path: TASKS.to_owned()
        })
    );
}

// Git's own failure leaves every conflicted path to a hand, each named once: a tree the scratch index cannot read, a hunk take or a
// stage git fails, an index it cannot write - and an outcome of another edit than the one asked.
#[test]
fn a_merge_tree_or_index_git_refuses_is_said() {
    let stops = [stop(TASKS, "2"), stop(TASKS, "3"), stop("rust/b.rs", "2")];
    let all = Step::End(Err(format!("{TASKS}, rust/b.rs")));
    let hunks = Conflicts::new(&stops, true);
    let plain = Conflicts::new(&stops, false);
    assert_eq!(next(&plain, &[Outcome::Done(false)]), all);
    assert_eq!(
        next(&plain, &[Outcome::Written(Some(0), String::new())]),
        all
    );
    let fails = [
        vec![Outcome::Taken(None)],
        vec![Outcome::Done(true)],
        vec![Outcome::Taken(Some(Taken::Absent)), Outcome::Done(false)],
        vec![Outcome::Taken(Some(Taken::Absent)), Outcome::Taken(None)],
    ];
    for fail in fails {
        let done = after(fail);
        assert_eq!(next(&hunks, &done), all);
    }
    let three = three(TASKS);
    let union = Conflicts::new(&three, false);
    let asked = after(vec![Outcome::Done(true)]);
    assert_eq!(next(&union, &asked), Step::End(Err(TASKS.to_owned())));
    let removed = || [Outcome::Taken(Some(Taken::Absent)), Outcome::Done(true)];
    let written = Outcome::Written(Some(128), String::new());
    let done = after(
        removed()
            .into_iter()
            .chain(removed())
            .chain([written])
            .collect(),
    );
    assert_eq!(next(&hunks, &done), all);
}
