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

/// 468 T280, RED FIRST (lane-233's tier review, f304): a spec-only filing moves `develop` while the pick's tick is carried there, so
/// the carry's swap is lost. The race is made again on `develop`'s new tip, as a race on main is (468 T69), not handed to the session
/// as "did not reach main": `develop` ends one tick commit on the filing, nothing owed.
#[test]
fn a_carry_that_loses_the_swap_of_develop_is_made_again_on_its_new_tip() {
    let (w, origin) = world("direct-carried-race");
    filed(&w, &format!("- [ ] T08 still open\n{BLOCKING}"));
    handed_in_to(
        &w,
        "78-y",
        "T02",
        "- [ ] T02 [bugfix] an ordinary fix",
        "ahead.txt",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let s = handed_in_bare(&w, "T01", "fix.txt");
    done_ref(&w, "T01", &s);
    // the develop tick's commit moves develop once, by a spec-only filing, before the carry's swap
    let once = racing_filing(&w, true);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let filing = std::fs::read_to_string(&once).unwrap();
    assert_eq!(filing.trim().len(), 40, "the hook never raced: {filing}");
    let l = &of(&w, direct::EVENT)[0];
    assert!(l["tick_why"].is_null(), "{l}");
    assert_eq!(l["carried"], serde_json::json!(["77 T01"]), "{l}");
    assert_eq!(tick_owed(&w), Vec::<Value>::new());
    assert_eq!(bare_main(&origin), l["picked"].as_str().unwrap());
    let d = w.tip(DEVELOP);
    assert_eq!(
        git(&w.root, &["rev-parse", &format!("{d}^")]),
        filing.trim()
    );
    let text = l7r_shared::speckit::tasks::all_text_at(&w.root, &d, "77");
    assert!(l7r_shared::speckit::tasks::archived(&text, "T01"), "{text}");
    assert_eq!(done_refs_left(&w), "");
}

/// A post-commit hook in `w`'s tree that moves `develop` by a spec-only filing as a develop tick commits - once (`once`) or at every
/// such commit - each filing's commit a line of the file returned.
fn racing_filing(w: &World, once: bool) -> PathBuf {
    let hooks = w.root.with_file_name("hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let mark = w.root.with_file_name("raced");
    let guard = if once {
        "[ -e \"$m\" ] && exit 0\n"
    } else {
        ""
    };
    let script = format!(
        "#!/bin/sh\n\
         m='{mark}'\n\
         git log -1 --format=%s | grep -q 'on develop' || exit 0\n\
         {guard}\
         export GIT_INDEX_FILE=\"$m.idx\"\n\
         d=$(git rev-parse {DEVELOP})\n\
         git read-tree \"$d\"\n\
         b=$(date +%s%N | git hash-object -w --stdin)\n\
         git update-index --add --cacheinfo 100644,\"$b\",specs/77-x/filed.md\n\
         c=$(git commit-tree \"$(git write-tree)\" -p \"$d\" -m '77: a filing meanwhile')\n\
         git update-ref {DEVELOP} \"$c\" \"$d\"\n\
         echo \"$c\" >> \"$m\"\n",
        mark = mark.to_string_lossy()
    );
    l7r_gate_core::write_executable(&hooks.join("post-commit"), &script);
    git(
        &w.root,
        &["config", "core.hooksPath", &hooks.to_string_lossy()],
    );
    mark
}

/// 468 T280: a filing that moves `develop` at every one of the pick's tick commits there loses each swap; once [`direct::RACE_TRIES`]
/// carries are lost the refusal is said, naming `develop` and the race, and the tick is owed to the session.
#[test]
fn a_carry_that_loses_every_swap_of_develop_is_said_naming_the_race() {
    let (w, _origin) = world("direct-carried-races");
    filed(&w, &format!("- [ ] T08 still open\n{BLOCKING}"));
    handed_in_to(
        &w,
        "78-y",
        "T02",
        "- [ ] T02 [bugfix] an ordinary fix",
        "ahead.txt",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let s = handed_in_bare(&w, "T01", "fix.txt");
    done_ref(&w, "T01", &s);
    let mark = racing_filing(&w, false);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let raced = std::fs::read_to_string(&mark).unwrap();
    assert_eq!(raced.lines().count(), direct::RACE_TRIES, "{raced}");
    let l = &of(&w, direct::EVENT)[0];
    assert!(l["carried"].is_null(), "{l}");
    let why = l["tick_why"][0].as_str().unwrap();
    assert!(
        why.contains("did not reach develop: ")
            && why.contains("develop moved under them: 3 pushes"),
        "{why}"
    );
    assert_eq!(tick_owed(&w).len(), 1);
}
