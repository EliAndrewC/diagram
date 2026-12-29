// The filings kept on the real `git`, `make`, `sh` and `flock`: one whole filing on them, which also holds what `held.rs` says of the
// fixture's quick to the real one, and the filings made at once, whose wait for the real lock is the thing tested.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_os::tempdir::TempDir;

use super::concurrent::own_lines;
use super::own_file::{file, STANDALONE};
use super::{archived_first, bytes, cli, common_of, landed, tree, words};

// A fixture's `make quick`: an EARLY check, red where `early-red` exists, as a linter's failure reads; a LINT, its recipe line
// continued, red on each `FR-4nn` of the feature's tasks.md and its tasks' own files, as spec-lint reads a bare id that another feature defines; a check
// that reads no specs/ file and leaves a file when it runs, since such a check is run all the same; the closing `printf` and the
// stamp, each leaving a file if it runs.
const QUICK_MAKEFILE: &str = "quick:\n\t@sh early.sh\n\t@sh lint.sh \\\n\t  specs/open/features/9001-x/tasks.md\n\t@touch ruffed # python3 -m ruff check karo/\n\t@printf 'clean\\n' > printed\n\t@touch stamped # state write green-local quick\n";
const EARLY: &str =
    "[ -f early-red ] || exit 0\necho 'karo/a.py:3:1: F401 unused import'\nexit 1\n";
const LINT: &str = "for f in \"$1\" \"${1%.md}\"/*.md; do [ -f \"$f\" ] && grep -nH 'FR-4[0-9][0-9]' \"$f\"; done | sed 's/^\\([^:]*:[0-9]*\\):.*\\(FR-4[0-9][0-9]\\).*/\\1: cites \\2, which spec.md does not define/' | grep . && exit 1\nexit 0\n";

// [`super::quick_repo`] on disk and in the real git, its quick the Makefile and scripts above.
fn quick_repo(tag: &str) -> (TempDir, PathBuf) {
    let (dir, root) = crate::world::layout_world(tag);
    put(&root, "Makefile", QUICK_MAKEFILE);
    put(&root, "early.sh", EARLY);
    put(&root, "lint.sh", LINT);
    super::own_file::put_lists(&root);
    (dir, root)
}

// A task line citing a bare requirement id that another feature defines would fail `make quick` at the landing, so it is withdrawn
// and refused at its filing, its file gone. A clean line stays. The
// stamp and the closing line never run, and every other line does, the one that reads no specs/ file too: a list of lines to skip
// would go stale (the one exception, the building programs check, is in `tests/programs.rs`).
#[test]
fn a_line_quick_refuses_is_withdrawn_and_a_clean_line_stays() {
    let (_dir, root) = quick_repo("task-add-quick");
    let before = archived_first(&root);
    let refused = cli(&words(&["9001"]), &root, "cite FR-404 bare");
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.contains("T10 withdrawn"),
        "{}",
        refused.stderr
    );
    assert!(
        refused
            .stderr
            .contains("sh lint.sh specs/open/features/9001-x/tasks.md: specs/open/features/9001-x/tasks/F9001.T10.md:"),
        "{}",
        refused.stderr
    );
    assert!(refused
        .stderr
        .contains("cites FR-404, which spec.md does not define"));
    assert!(refused.stderr.contains("QUICK_OK=\"<reason>\""));
    assert_eq!(bytes(&root), before);
    let kept = cli(&words(&["9001"]), &root, "a clean line");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(kept.stdout.contains("make quick's checks over it: clean"));
    assert!(super::listed(&root).contains("- [ ] T10 [rule: unsettled] a clean line\n"));
    for never in ["printed", "stamped"] {
        assert!(!root.join(never).exists(), "{never} ran");
    }
    assert!(root.join("ruffed").exists(), "the ruff line did not run");
}

// Two `make task-add` of one feature at once, its quick red already and slow. The second starts a tenth of a second into the
// first's run of quick, which takes three tenths: both are kept, the second under the next id. The second waits on the feature's
// filing lock until the first's end; without it, each could take the other's id.
// Asserts TASK_ID_FROM_ONE_WRITER.one_filing_at_a_time.
#[test]
fn two_filings_at_once_are_both_kept_under_two_ids() {
    let (_dir, root) = quick_repo("task-add-two-at-once");
    put(&root, "Makefile", "quick:\n\t@sh slow.sh\n");
    put(
        &root,
        "slow.sh",
        "touch running; sleep 0.3; echo 'karo/a.py:3:1: F401 unused import'; exit 1\n",
    );
    let first = {
        let root = root.clone();
        std::thread::spawn(move || cli(&words(&["9001"]), &root, "the first filing"))
    };
    let started = std::time::Instant::now();
    while !root.join("running").exists() {
        assert!(started.elapsed().as_secs() < 20, "quick never ran");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    std::thread::sleep(std::time::Duration::from_millis(100));
    let second = cli(&words(&["9001"]), &root, "the second filing");
    let first = first.join().unwrap();
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(second.code, 0, "{}", second.stderr);
    assert!(first.stdout.contains("T10 filed"), "{}", first.stdout);
    assert!(second.stdout.contains("T11 filed"), "{}", second.stdout);
    let (first_own, second_own) = (
        own_lines(&root, "T10", "the first filing"),
        own_lines(&root, "T11", "the second filing"),
    );
    assert_eq!(first_own, (1, 1), "the first filing lost");
    assert_eq!(second_own, (1, 1), "the second filing lost");
}

// Two trees of one checkout filing AT ONCE, the second starting while the first holds the filing lock through its slow quick, take
// two ids, and each writes its file into its own tree only: the lock and the reservations are both in the git common
// directory.
// Asserts TASK_ID_FROM_ONE_WRITER.one_filing_at_a_time, TASK_ID_FROM_ONE_WRITER.reserved_before_written.
#[test]
fn two_worktrees_filing_at_once_take_two_ids_each_in_its_own_tree() {
    let (_dir, root) = quick_repo("task-add-two-trees-at-once");
    put(&root, "Makefile", "quick:\n\t@sh slow.sh\n");
    put(&root, "slow.sh", "touch running; sleep 0.3\n");
    crate::git(&root, &["add", "-A"]);
    crate::git(&root, &["commit", "-qm", "a slow quick"]);
    let other = tree(&root, "b1");
    let first = {
        let root = root.clone();
        std::thread::spawn(move || cli(&words(&["9001"]), &root, "the first tree's"))
    };
    let started = std::time::Instant::now();
    while !root.join("running").exists() {
        assert!(started.elapsed().as_secs() < 20, "quick never ran");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let second = cli(&words(&["9001"]), &other, "the second tree's");
    let first = first.join().unwrap();
    assert!(first.stdout.contains("T10 filed"), "{}", first.stdout);
    assert!(second.stdout.contains("T11 filed"), "{}", second.stdout);
    assert_eq!(own_lines(&root, "T10", "the first tree's"), (1, 1));
    assert_eq!(own_lines(&other, "T11", "the second tree's"), (1, 1));
    assert_eq!(own_lines(&root, "T11", "the second tree's"), (0, 0));
    assert_eq!(own_lines(&other, "T10", "the first tree's"), (0, 0));
}

// Would catch a filing whose half-checked file a hand-in could take: a new task's, or a note's. The hand-in takes the same lock.
#[test]
fn a_filing_and_a_note_hold_the_tree_s_lock_while_their_checks_run() {
    let (_dir, root) = quick_repo("task-add-tree-lock");
    put(&root, "Makefile", "quick:\n\t@sh asks.sh\n");
    let asks = "at=$(git rev-parse --absolute-git-dir)/karo-filing.lock\nflock -n \"$at\" true && echo free >> asked || echo held >> asked\n";
    put(&root, "asks.sh", asks);
    assert_eq!(cli(&words(&["9001"]), &root, "a find").code, 0);
    let env = super::env_of(&[("TASK_FOLD_INTO", "T10")]);
    let note = super::super::cli_with(&words(&["9001"]), &root, "a note", &env);
    assert_eq!(note.code, 0, "{}", note.stderr);
    let asked = std::fs::read_to_string(root.join("asked")).unwrap();
    assert_eq!(asked, "held\nheld\n");
    crate::task_add::in_flight::hold(&root).unwrap().unwrap();
}

// Two trees filing at once, tasks of each kind, and an id that stands only on `staging`.
// Asserts TASK_ID_FROM_ONE_WRITER.id_past_every_branch, TASK_ID_FROM_ONE_WRITER.standing_id_refused.
#[test]
fn two_trees_filing_at_once_never_get_one_id() {
    let (_dir, root) = quick_repo("own-file-two");
    put(&root, "Makefile", "quick:\n\t@true\n");
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Open\n",
    );
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 one\n");
    landed(&root);
    let other = tree(&root, "b1");
    for args in [&[][..], &["9001"]] {
        let kind = [("TASK_KIND", "mechanism/tooling")];
        let ids: Vec<String> = std::thread::scope(|s| {
            let filings = [&root, &other].map(|at| s.spawn(move || file(at, args, "t", &kind).0));
            let said = filings.map(|f| f.join().unwrap());
            said.map(|r| r.stdout.split(' ').nth(1).unwrap_or(&r.stderr).to_owned())
                .to_vec()
        });
        assert_ne!(ids[0], ids[1]);
        let mut ids = ids;
        ids.sort();
        let want = if args.is_empty() {
            ["S1", "S2"]
        } else {
            ["T10", "T11"]
        };
        assert_eq!(ids, want);
    }
    // on a branch alone: another tree's landed file, its reservation gone
    put(&other, &format!("{STANDALONE}/S8.md"), "x");
    put(
        &other,
        "specs/open/features/9001-x/tasks/closed/F9001.T18.md",
        "x",
    );
    crate::git(&other, &["add", "-A"]);
    crate::git(&other, &["commit", "-qm", "filed"]);
    crate::git(&other, &["branch", "-f", "staging", "HEAD"]);
    let _ = std::fs::remove_file(common_of(&root).join("task-ids.txt"));
    let kind = [("TASK_KIND", "mechanism/tooling")];
    assert!(file(&root, &[], "t", &kind).0.stdout.contains("S9 filed"));
    assert!(file(&root, &["9001"], "t", &kind)
        .0
        .stdout
        .contains("T19 filed in specs/open/features/9001-x/tasks/F9001.T19.md"));
    // ...and an id that stands is refused wherever it does
    let free = |id: &str| super::super::id::free(&root, id);
    assert_eq!(free("S10"), Ok(()));
    assert_eq!(free("S8").unwrap_err(), format!("S8 is taken at refs/heads/staging ({STANDALONE}/S8.md): an id is never given twice (498 D2)"));
    assert!(free("F9001.T01")
        .unwrap_err()
        .contains("is taken in this tree (specs/open/features/9001-x/tasks/"));
    put(&root, "specs/closed/standalone-tasks/S9.md", "x");
    assert!(free("S9").unwrap_err().contains("found twice"));
}

// What the other tests are told of the fixture's quick is what the real one lists and says, clean and red.
#[test]
fn the_quick_held_in_memory_answers_as_the_real_one() {
    use crate::task_add::quick::{lines, run};
    let asked = |root: &Path| {
        put(root, "early-red", "");
        let tasks = "- [ ] T01 FR-4x\n- [ ] T02 cite FR-401 and FR-402\n- [ ] T03 FR-403, FR-4\n";
        task_files(&root.join("specs/open/features/9001-x"), tasks);
        let listed = lines(root).unwrap();
        let red = run(root, &listed);
        std::fs::remove_file(root.join("early-red")).unwrap();
        task_files(
            &root.join("specs/open/features/9001-x"),
            "- [ ] T01 clean\n",
        );
        (listed.clone(), red, run(root, &listed))
    };
    let (_dir, root) = quick_repo("task-add-quick-real");
    let real = asked(&root);
    let (_dir, root) = super::quick_repo("task-add-quick-held");
    assert_eq!(asked(&root), real);
    assert_eq!((real.0.len(), real.1.len(), real.2.len()), (3, 5, 0));
}
