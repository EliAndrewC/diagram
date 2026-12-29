// `make task-move` renames a closing feature's OPEN repair entries alone, so an answered, superseded or landed one stays under the
// closed feature's key. Rule 4 reads its tasks' ticks on `origin/main`, and once the closed feature's directory is removed a landed
// entry would read as not landed there and open again, its brief naming a feature that is gone. So rule 4 reads each task
// through the task map on `origin/main` (`features::moved`): a moved task by its successor's tick, and as landed a task of a closed
// feature (one the map moves tasks out of) whose directory is gone and which the map does not move - the move carries every
// open task, so one it left was not open.

use super::{git, ids, put, world};
use crate::builder_queue::repairs::open;

// The world's checkout committed as `origin/main` with `files` (a feature's directory and its tasks, or a file and its text) and nothing else under `specs/`.
fn main_holds(common: &std::path::Path, files: &[(&str, &str)]) {
    let checkout = common.parent().unwrap();
    let _ = std::fs::remove_dir_all(checkout.join("specs"));
    for (path, text) in files {
        if path.contains("/features/") {
            karo_os::testkit::tasks::put(&checkout.join(path), text);
        } else {
            put(&checkout.join(path), text);
        }
    }
    git(checkout, &["add", "-A", "specs"]);
    git(checkout, &["commit", "-qm", "main", "--allow-empty"]);
    git(
        checkout,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
}

// r1 (461 T13), r2 (461 T14) and r3 (461 T16) ejected and unanswered: open, rule 4 alone deciding.
#[test]
fn a_closed_feature_s_landed_repair_stays_closed_once_its_directory_is_removed() {
    let (_dir, common) = world("closed-feature");
    let checkout = common.parent().unwrap();
    git(checkout, &["init", "-q", "-b", "main"]);
    git(checkout, &["config", "user.email", "t@t"]);
    git(checkout, &["config", "user.name", "t"]);
    // before the close: every task ticked in 461's own directory, every entry landed
    main_holds(
        &common,
        &[(
            "specs/open/features/461-landing-lane",
            "- [x] T13 one\n- [x] T14 two\n- [x] T16 four\n",
        )],
    );
    assert!(open(&common).is_empty());
    // a feature no move names whose directory `origin/main` lacks (not landed there yet) is not closed: its entries stay open
    main_holds(
        &common,
        &[("specs/open/features/489-next", "- [ ] T07 x\n")],
    );
    assert_eq!(ids(&open(&common)), ["r1", "r2", "r3"]);
    // the close: T16 was moved into 489 as T08 and ticked there, T13 and T14 left (ticked, so never moved), 461's directory removed
    let map = "461 T15\t489 T07\t2026-12-17\n461 T16\t489 T08\t2026-12-17\n";
    main_holds(
        &common,
        &[
            ("specs/task-map.tsv", map),
            (
                "specs/open/features/489-next",
                "- [ ] T07 x\n- [x] T08 four\n",
            ),
        ],
    );
    assert_eq!(ids(&open(&common)), Vec::<&str>::new());
    // a moved task not yet ticked in its successor is not landed
    main_holds(
        &common,
        &[
            ("specs/task-map.tsv", map),
            (
                "specs/open/features/489-next",
                "- [ ] T07 x\n- [ ] T08 four\n",
            ),
        ],
    );
    assert_eq!(ids(&open(&common)), ["r3"]);
    // the closed directory still on `origin/main` (between the move and its removal): its own ticks read
    main_holds(
        &common,
        &[
            ("specs/task-map.tsv", map),
            (
                "specs/open/features/461-landing-lane",
                "- [x] T13 one\n- [ ] T14 two\n",
            ),
            (
                "specs/open/features/489-next",
                "- [ ] T07 x\n- [x] T08 four\n",
            ),
        ],
    );
    assert_eq!(ids(&open(&common)), ["r2"]);
    // where `develop` stands its ticks alone are read, whatever main holds
    let tasks = "- [x] T13 one\n- [x] T14 two\n- [x] T16 four\n";
    main_holds(&common, &[("specs/open/features/461-landing-lane", tasks)]);
    git(checkout, &["update-ref", "refs/heads/develop", "HEAD"]);
    main_holds(
        &common,
        &[("specs/open/features/489-next", "- [ ] T07 x\n")],
    );
    assert_eq!(ids(&open(&common)), Vec::<&str>::new());
}
