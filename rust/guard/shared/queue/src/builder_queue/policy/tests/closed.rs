// An open box of a feature its spec's Status closes is reached by no walk, so [`policy_closed::passed`] names each, the newest
// feature first, less those the ranking already names: passed over, held by a tree or on a queue line.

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
    // 9131 T2 [bugfix]: no walk offers it, which is why it must be named; its queue's line T3 is its board's, offered there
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
        crate::testkit::git(clone, args);
    }
}

// A closed feature's tasks.md rolled over into `tasks/` parts is read whole at its close, so a box a part held then is left
// behind on purpose, and only the box filed in tasks.md after the close is named.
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

// A box the feature held when its Status closed it is work the close left behind on purpose, so only a box filed after the commit
// that set the closing Status is named; a Status no commit holds names every open box, as no close can be dated.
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
        &clone.join(l7r_lane_facts::switches::FILE),
        r#"{"hand-in-base": {"state": "staged"}}"#,
    );
    crate::testkit::git(
        &clone,
        &["update-ref", crate::builder_queue::facts::STAGING, "HEAD"],
    );
    let r = ranked(&clone, "");
    let staged: Vec<String> = policy_closed::passed(&clone, &r)
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(staged, ["9134 T6"]);
}

// The close's `git log` walks every commit of `staging`, which takes seconds. At `staged` a feature's boxes at its close are
// therefore kept by its generation: a second reading over an unchanged `staging` walks no log, and a feature reopened and closed
// again on `staging` is read at its new close.
#[test]
fn a_close_is_kept_until_its_feature_moves_on_staging() {
    let (_dir, clone) = world("closed-kept", "");
    answered(&clone);
    put(
        &clone.join(l7r_lane_facts::switches::FILE),
        r#"{"hand-in-base": {"state": "staged"}}"#,
    );
    let staging = || {
        crate::testkit::git(
            &clone,
            &["update-ref", crate::builder_queue::facts::STAGING, "HEAD"],
        );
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
        let before = l7r_base::testkit::git::asked();
        let names: Vec<String> = policy_closed::passed(&clone, &r)
            .into_iter()
            .map(|p| p.name)
            .collect();
        (names, l7r_base::testkit::git::asked() - before)
    };
    let (first, walked) = read();
    assert_eq!(first, ["9137 T6"]);
    let (again, kept) = read();
    assert_eq!(again, first);
    // the second reading saves three git calls: the log, and the close's reads of the feature's tasks.md and of its task files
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
    crate::testkit::git(
        &clone,
        &["update-ref", "-d", crate::builder_queue::facts::STAGING],
    );
    let (no_staging, _) = read();
    assert!(no_staging.is_empty(), "{no_staging:?}");
}

// A closed task's line left in the queue is no pick (S1612): at `staged` its file stands closed on `staging`, the line is there still, and
// the open task behind it is picked. It is the state a close cut short leaves, and the coordinator's older copy of the queue. Catches the
// bulk read that lost the closed files, so that S864 was offered and refused ten times.
#[test]
fn a_closed_task_s_line_left_behind_is_no_pick() {
    let (_dir, clone) = world("closed-line", "");
    let home = clone.join("specs/open/standalone-tasks");
    let own = |id: &str| format!("---\nid: {id}\ntitle: own\n---\n\nWhy.\n");
    put(&home.join("queue.txt"), "S1 fix files=-\nS2 fix files=-\n");
    put(
        &clone.join("specs/closed/standalone-tasks/S1.md"),
        &own("S1"),
    );
    put(&home.join("S2.md"), &own("S2"));
    put(
        &clone.join("docs/settings/switches.json"),
        r#"{"hand-in-base": {"state": "staged"}}"#,
    );
    for args in [
        &["init", "-q"][..],
        &["add", "-A"],
        &["commit", "-q", "-m", "one"],
        &["branch", "staging"],
    ] {
        crate::testkit::git(&clone, args);
    }
    let own = |r: &Ranking| -> Vec<String> {
        let all = names(&r.work).into_iter();
        all.filter(|n| n.starts_with("standalone")).collect()
    };
    assert_eq!(own(&ranked(&clone, "")), ["standalone S2"]);
}
