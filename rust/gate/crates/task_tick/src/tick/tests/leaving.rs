// A tick that leaves its feature only lookups: judged as if they were gone, and moved once the tick is written.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_os::tempdir::TempDir;

use super::super::leaving::{Leaving, Lookups};
use super::super::{cli_letting, tick, Raise};
use crate::ask::ask;
use crate::tests::{env_of, held_repo, root_of, REASON};
use crate::Reply;

const LOOKUP: &str = "tasks/F9001.T08.md";

// T08 goes once nothing else but `after`'s task is left; the move takes its file away, or fails as told.
struct Going {
    after: &'static str,
    fails: bool,
    asked: RefCell<Vec<String>>,
}

impl Lookups for Going {
    fn leaving(&self, _: &Path, task: &str) -> Raise<Leaving> {
        self.asked.borrow_mut().push(task.to_owned());
        let goes = task == self.after;
        Ok(Leaving {
            going: goes.then(|| "T8".to_owned()).into_iter().collect(),
            said: if goes { "" } else { "T08 stays\n" }.to_owned(),
        })
    }

    fn let_go(&self, dir: &Path, task: &str) -> Raise<String> {
        if self.fails {
            return Err("the lock is held\n".to_owned());
        }
        std::fs::remove_file(dir.join(LOOKUP)).unwrap();
        Ok(format!("{task}: T08 went\n"))
    }
}

fn going(after: &'static str, fails: bool) -> Going {
    Going {
        after,
        fails,
        asked: RefCell::default(),
    }
}

// Feature 9001 with T02 its one open box, T08 a lookup, `more` its list's further lines, and a report where `reported`.
fn world(tag: &str, more: &str, reported: bool) -> (TempDir, PathBuf, PathBuf) {
    let dir = held_repo(tag);
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let lookup = "---\nid: F9001.T08\ntitle: how long a hut ran\ntype: Research\nresearch: physical\n---\n\nWhy.\n";
    put(&d, LOOKUP, lookup);
    put(&d, "tasks.md", &format!("- [x] T01 a\n- [ ] T02 b\n{more}"));
    if reported {
        put(&d, "report.md", "# r\n");
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001: T08"]);
    (dir, root, d)
}

fn ticked(root: &Path, d: &Path, lookups: &Going) -> Reply {
    let mut asked = ask(root, d, "T02", "n");
    asked.lookups = Some(lookups);
    tick(&asked, false, false)
}

// The closing check is asked with the lookup counted as gone, so a feature with no report refuses the tick, and nothing is written.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_refused_by_the_closing_check_writes_nothing_and_moves_nothing() {
    let (_dir, root, d) = world("leaving-refused", "", false);
    let said = ticked(&root, &d, &going("T02", false));
    assert_eq!(said.code, 2, "{}", said.stdout);
    let why = "tick: refused - this tick would close the feature, and:\n  9001-x has no report.md";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

// With its report the feature closes: the lookup's line is out of the count, the GM's box is ticked with the last task, and the move
// follows the tick. A lookup that does not go, since the feature has more to do, is counted as before.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_that_leaves_only_lookups_closes_the_feature_and_moves_them() {
    let gm = "- [ ] GM review (make gm-reviewed F=9001) [lands-open]\n";
    let (_dir, root, d) = world("leaving-goes", gm, true);
    let said = ticked(&root, &d, &going("T02", false));
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    for words in [
        "0 task(s) still open",
        "GM review box ticked too",
        "T02: T08 went",
    ] {
        assert!(said.stdout.contains(words), "{}", said.stdout);
    }
    assert!(!d.join(LOOKUP).exists());

    let (_dir, root, d) = world("leaving-stays", "", true);
    let said = ticked(&root, &d, &going("T77", false));
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    for words in ["1 task(s) still open", "T08 stays"] {
        assert!(said.stdout.contains(words), "{}", said.stdout);
    }
    assert!(d.join(LOOKUP).is_file());
}

// A move that fails leaves the box ticked, exit 1, and names the two commands that finish it.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_move_that_fails_after_the_tick_is_said_with_what_finishes_it() {
    let (_dir, root, d) = world("leaving-fails", "", true);
    let at = root.to_string_lossy().into_owned();
    let env = [("PLAN_REVIEW_OK", REASON), ("L7R_GATE_TREE", at.as_str())];
    let words = ["9001", "T02", "n"].map(str::to_owned);
    let lookups = going("T02", true);
    let said = cli_letting(&words, &root, &env_of(&env), Some(&lookups));
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert_eq!(said.stderr, "tick: T02 stands ticked, nothing committed; 9001-x's last open tasks only look something up, and could not be made standalone:\nthe lock is held\nanswer it, then: make task-move F=9001 TO=standalone, and make file-staged MSG=\"<subject>\" files both\n");
    let tasks = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    assert!(tasks.contains("- [x] T02"), "{tasks}");
    assert_eq!(*lookups.asked.borrow(), ["T02"]);
}

// Where the question itself cannot be answered, nothing is ticked.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn lookups_that_cannot_be_read_refuse_the_tick() {
    struct Unread;
    impl Lookups for Unread {
        fn leaving(&self, _: &Path, _: &str) -> Raise<Leaving> {
            Err("tasks unread".to_owned())
        }
        fn let_go(&self, _: &Path, _: &str) -> Raise<String> {
            Ok(String::new())
        }
    }
    let (_dir, root, d) = world("leaving-unread", "", true);
    assert_eq!(Unread.let_go(&d, "T02"), Ok(String::new()));
    let mut asked = ask(&root, &d, "T02", "n");
    asked.lookups = Some(&Unread);
    let said = tick(&asked, false, false);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains("tasks unread"), "{}", said.stderr);
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}
