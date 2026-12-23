// 470 T153: an open box of a feature its spec's Status closes is reached by no walk - 467 T60 [bugfix] and T61 (`Done 2026-12-04`)
// and 464 T179 and T180 (`Done 2026-12-01`) sat unnamed on 2026-12-05 - so [`policy_closed::passed`] names each, the newest feature first,
// less those the ranking already names: passed over, held by a tree or on a queue line.

use super::*;
use crate::builder_queue::policy::closed as policy_closed;

fn feature(clone: &Path, name: &str, status: &str) {
    put(
        &clone.join(format!("specs/{name}/spec.md")),
        &format!(
            "# A feature\n\n**Status**: {status}\n\n## Review history\n\n- round 1: FAITHFUL.\n"
        ),
    );
    put(
        &clone.join(format!("specs/{name}/tasks.md")),
        "- [x] T1 landed\n- [ ] T2 [bugfix] filed after the close\n- [ ] T3 on its queue\n- [ ] T4 held\n- [ ] T5 named\n- [ ] GM review (make gm-reviewed)\n",
    );
}

#[test]
fn an_open_box_of_a_closed_feature_is_named_passed_over() {
    let (_dir, clone) = world("closed", "");
    answered(&clone);
    feature(
        &clone,
        "9131-done",
        "Done 2026-12-04 - every task ticked or moved",
    );
    feature(&clone, "9132-gone", "Superseded by 9133");
    feature(&clone, "9133-open", "Open");
    put(
        &clone.join("specs/9131-done/queue.txt"),
        "T3 fix crates=- files=-\n",
    );
    let mut r = ranked(&clone, "");
    // 9131 T2 [bugfix]: no walk offered it - the defect itself; its queue's line T3 is its board's, offered there
    let offered: Vec<String> = r.work.iter().map(|w| w.work.name()).collect();
    assert!(
        !offered.contains(&"9131 T2".to_owned()) && offered.contains(&"9131 T3".to_owned()),
        "{offered:?}"
    );
    r.held.push(Tree {
        tree: clone.join("t"),
        feature: "9131".to_owned(),
        tasks: vec!["T4".to_owned()],
        since: String::new(),
    });
    r.passed.push(Passed {
        name: "9131 T5".to_owned(),
        why: "named already".to_owned(),
    });
    let names: Vec<String> = policy_closed::passed(&clone, &r)
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(
        names,
        ["9132 T2", "9132 T3", "9132 T4", "9132 T5", "9131 T2"]
    );
    assert!(policy_closed::passed(&clone, &r)
        .iter()
        .all(|p| p.why == policy_closed::WHY));
    assert!(l7r_records::features::closed_text(
        "**Status**: Withdrawn 2026-10-28"
    ));
    assert!(!l7r_records::features::closed_text("**Status**: Open"));
}

fn commit(clone: &Path) {
    for args in [
        &["add", "-A", "specs"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "x",
        ][..],
    ] {
        let ran = l7r_base::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(clone)
                .args(args),
        )
        .unwrap();
        assert!(ran.status.success(), "{ran:?}");
    }
}

// 477 T330: a closed feature's tasks.md rolled over into `tasks/` parts is read whole at its close, so a box a part held then is
// left behind on purpose, and only the box filed in tasks.md after the close is named.
#[test]
fn a_box_a_part_held_at_the_close_is_not_named() {
    use l7r_records::features::archive::tasks_parts::{END, MARK};
    let (_dir, clone) = world("closed-parts", "");
    answered(&clone);
    feature(&clone, "9136-parts", "Done 2026-12-09 - every task ticked");
    let tasks = clone.join("specs/9136-parts/tasks.md");
    put(
        &tasks,
        &format!("- [x] T1 landed\n\n{MARK}\n- `tasks/01-t2.md`\n{END}\n"),
    );
    put(
        &clone.join("specs/9136-parts/tasks/01-t2.md"),
        "<!-- Part 1 -->\n\n- [ ] T2 held at the close\n",
    );
    commit(&clone);
    let text = std::fs::read_to_string(&tasks).unwrap();
    put(&tasks, &format!("{text}- [ ] T6 filed after the close\n"));
    let names: Vec<String> = policy_closed::passed(&clone, &ranked(&clone, ""))
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(names, ["9136 T6"]);
}

// 470 T159 (the tier review of lane-222, f287): a box the feature held when its Status closed it is work the close left behind on
// purpose - 181 such boxes in 22 closed features on 2026-12-05 (42 in 126, 36 in 405, 18 in 021) - so only a box filed after the
// commit that set the closing Status is named; a Status no commit holds names every open box, as no close can be dated.
#[test]
fn only_a_box_filed_after_the_close_is_named() {
    let (_dir, clone) = world("closed-late", "");
    answered(&clone);
    // no closed feature: nothing named, no git asked
    assert!(policy_closed::passed(&clone, &ranked(&clone, "")).is_empty());
    feature(
        &clone,
        "9134-late",
        "Done 2026-12-04 - every task ticked or moved",
    );
    commit(&clone);
    let tasks = clone.join("specs/9134-late/tasks.md");
    let text = std::fs::read_to_string(&tasks).unwrap();
    put(&tasks, &format!("{text}- [ ] T6 filed after the close\n"));
    commit(&clone);
    // filed after the close, not yet committed: no commit dates it before the close
    let text = std::fs::read_to_string(&tasks).unwrap();
    put(&tasks, &format!("{text}- [ ] T7 filed, uncommitted\n"));
    feature(&clone, "9135-unsaid", "Withdrawn 2026-12-05");
    let r = ranked(&clone, "");
    let names: Vec<String> = policy_closed::passed(&clone, &r)
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(
        names,
        ["9135 T2", "9135 T3", "9135 T4", "9135 T5", "9134 T6", "9134 T7"]
    );
    // at hand-in-base `staged` the queue reads staging's tip, not the tree: the close dated there, and of the boxes only T6, which
    // staging holds (9135 and T7 are uncommitted)
    put(
        &clone.join(l7r_lane::switches::FILE),
        r#"{"hand-in-base": {"state": "staged"}}"#,
    );
    let ran = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["update-ref", crate::builder_queue::facts::STAGING, "HEAD"]),
    )
    .unwrap();
    assert!(ran.status.success(), "{ran:?}");
    let r = ranked(&clone, "");
    let staged: Vec<String> = policy_closed::passed(&clone, &r)
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(staged, ["9134 T6"]);
}

// 477 T640, red first: the close's `git log` walked every commit of `staging` each `make builder-next` with no pick, some 6 s of
// its 11 (2026-12-17). At `staged` a feature's boxes at its close are kept by its generation: a second reading over an unchanged
// `staging` walks no log, and a feature reopened and closed again on `staging` is read at its new close.
#[test]
fn a_close_is_kept_until_its_feature_moves_on_staging() {
    let (_dir, clone) = world("closed-kept", "");
    answered(&clone);
    put(
        &clone.join(l7r_lane::switches::FILE),
        r#"{"hand-in-base": {"state": "staged"}}"#,
    );
    let staging = || {
        let ran = l7r_base::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&clone)
                .args(["update-ref", crate::builder_queue::facts::STAGING, "HEAD"]),
        )
        .unwrap();
        assert!(ran.status.success(), "{ran:?}");
    };
    feature(
        &clone,
        "9137-kept",
        "Done 2026-12-04 - every task ticked or moved",
    );
    commit(&clone);
    let tasks = clone.join("specs/9137-kept/tasks.md");
    let text = std::fs::read_to_string(&tasks).unwrap();
    put(&tasks, &format!("{text}- [ ] T6 filed after the close\n"));
    commit(&clone);
    staging();
    let r = ranked(&clone, "");
    let read = || {
        let before = l7r_base::spawn::SPAWNED.get();
        let names: Vec<String> = policy_closed::passed(&clone, &r)
            .into_iter()
            .map(|p| p.name)
            .collect();
        (names, l7r_base::spawn::SPAWNED.get() - before)
    };
    let (first, walked) = read();
    assert_eq!(first, ["9137 T6"]);
    let (again, kept) = read();
    assert_eq!(again, first);
    // the log and the close's two reads of its tasks, its lists and its task files (498 T07), are all the second reading saves
    assert_eq!(walked, kept + 3, "{walked} {kept}");
    // reopened, then closed again with T6 held: its new close holds T6, so nothing is named
    let with_t6 = std::fs::read_to_string(&tasks).unwrap();
    feature(&clone, "9137-kept", "Open");
    put(&tasks, &with_t6);
    commit(&clone);
    feature(&clone, "9137-kept", "Done 2026-12-17 - T6 left behind");
    put(&tasks, &with_t6);
    commit(&clone);
    staging();
    let (closed, _) = read();
    assert!(closed.is_empty(), "{closed:?}");
    // no `staging` at all: no spec is read there, so no feature reads closed and nothing is named
    let ran = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["update-ref", "-d", crate::builder_queue::facts::STAGING]),
    )
    .unwrap();
    assert!(ran.status.success(), "{ran:?}");
    let (no_staging, _) = read();
    assert!(no_staging.is_empty(), "{no_staging:?}");
}
