//! A PICKED HAND-IN WHOSE BOX MAIN LACKS (468 T278, `direct.rs` step 4): a blocking hand-in whose task line a spec-only filing put on
//! `develop` (468 T192) is picked onto main without that filing, so main's tasks.md has no box to tick; its tick is made on `develop`'s
//! tip instead and carried onto `develop` under `staging`, the way a spec-only filing goes there, and main takes it with the filing
//! at the next develop-to-main batch.

use super::*;

/// A spec-only filing on `staging`: feature 77's tasks.md with `box_line` added, no hand-in's `done` line.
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

/// A hand-in of feature 77's `task` that touches `file` alone: a commit on `staging`, its `done` line on the pool's log.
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

/// 468 T278, RED FIRST (check-1384, 2026-12-06 ~14:30Z): 468 T275's box came onto `develop` by a spec-only filing (cb7ceedb3b),
/// T257's measurement sat between them, and the route picked T275's 7e0db4ddf3 alone onto main as bbffb1a8d4 - its tick then refused
/// "no open task T275 in tasks.md", owed to the session. The tick is now made on `develop`'s tip and carried there: no tick owed,
/// main's tasks.md untouched, `develop` one tick commit on from the move and `staging` holding it.
#[test]
fn a_picked_hand_in_whose_box_main_lacks_is_ticked_on_develop() {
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
    assert!(l["picked"].is_string(), "{l}");
    assert_eq!(tick_owed(&w), Vec::<Value>::new());
    assert!(l["tick_why"].is_null(), "{l}");
    assert_eq!(l["carried"], serde_json::json!(["77 T01"]), "{l}");
    // main: the pick alone, no tick commit (it holds no box of T01)
    let main = bare_main(&origin);
    assert_eq!(main, l["picked"].as_str().unwrap());
    // develop: one tick commit on the move, ticking T01; staging holds it
    let d = w.tip(DEVELOP);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{d}^")]), s);
    let text = l7r_shared::speckit::tasks::all_text_at(&w.root, &d, "77");
    assert!(l7r_shared::speckit::tasks::archived(&text, "T01"), "{text}");
    let staged = git(
        &w.root,
        &["merge-base", "--is-ancestor", &d, &w.tip(STAGING)],
    );
    assert_eq!(staged, "");
    assert_eq!(done_refs_left(&w), "");
}
