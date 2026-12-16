// A PICKED HAND-IN WHOSE BOX MAIN LACKS (468 T278): a blocking hand-in whose task line a spec-only filing put on `develop` (468
// T192) is picked onto main without that filing. Since 486 T06 (plan D3) the route makes no tick of it anywhere: its hand-in's own
// commit holds its tick (486 T05), main takes the box with the filing at the next develop-to-main batch, and `develop` stays at the
// move. Before it the route ticked such a task on `develop`'s tip and carried that commit there (468 T278, T280).

use super::*;

// A spec-only filing on `staging`: feature 77's tasks.md with `box_line` added, no hand-in's `done` line.
fn filed(w: &World, box_line: &str) -> String {
    let side = w.root.with_file_name("file");
    if !side.is_dir() {
        git(
            &w.root,
            &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
        );
    }
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    let path = side.join("specs/77-x/tasks.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    std::fs::write(&path, format!("{text}{box_line}\n")).unwrap();
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", "77: T01 filed"]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    sha
}

// A hand-in of feature 77's `task` that touches `file` alone: a commit on `staging`, its `done` line on the pool's log.
fn handed_in_bare(w: &World, task: &str, file: &str) -> String {
    let side = w.root.with_file_name("file");
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    std::fs::write(side.join(file), "x\n").unwrap();
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", &format!("77 {task} handed in")]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    let line = serde_json::json!({"utc": "2026-11-30T00:00:00Z", "event": "done", "tree": "t", "detail": format!("77 {task}"),
        "commit": sha, "handed_in": true});
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let all = format!(
        "{}{line}\n",
        std::fs::read_to_string(&log).unwrap_or_default()
    );
    std::fs::write(&log, all).unwrap();
    sha
}

// 468 T278's case (check-1384, 2026-12-06): 468 T275's box came onto `develop` by a spec-only filing, a measurement sat between
// them, and the route picked T275's change alone onto main. Now the pick is pushed and nothing is ticked: no tick commit on main
// or `develop`, no `carried` and no `owed` line.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_picked_hand_in_whose_box_main_lacks_is_ticked_nowhere_by_the_route() {
    let (w, origin) = world("direct-carried");
    let before = bare_main(&origin);
    filed(&w, &format!("- [ ] T08 still open\n{BLOCKING}"));
    let ahead = handed_in_to(
        &w,
        "78-y",
        "T02",
        "- [ ] T02 [bugfix] an ordinary fix",
        "ahead.txt",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), ahead);
    assert_eq!(bare_main(&origin), before);
    let s = handed_in_bare(&w, "T01", "fix.txt");
    done_ref(&w, "T01", &s);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], true, "{l}");
    assert_eq!(bare_main(&origin), l["picked"].as_str().unwrap());
    assert!(l["carried"].is_null() && l["ticked"].is_null(), "{l}");
    assert_eq!(owed_lines(&w), Vec::<Value>::new());
    // develop stays at the move: no tick commit carried there
    assert_eq!(w.tip(DEVELOP), s);
    let text = l7r_shared::speckit::tasks::all_text_at(&w.root, &s, "77");
    assert!(
        !l7r_shared::speckit::tasks::archived(&text, "T01"),
        "{text}"
    );
}
