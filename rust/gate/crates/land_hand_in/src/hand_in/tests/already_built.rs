// `make builder-done ... ALREADY_BUILT="<commit or evidence>"` closes a task its builder found already built, from the builder's
// own tree - the withdrawal written onto `staging`'s tip and `staging` moved to it by the swap, the tree freed, one line printed -
// and refuses, nothing done, a tree that carries any change.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool::{self, Base, Started};

use super::super::super::tests::has;
use super::super::staged::BETWEEN;
use super::super::{built, Close};
use super::{commit, filed, held, holds, pool, DONE, HOME};

const STAGING: &str = "refs/heads/staging";

// 9001's tasks at commit `at`, as every reader lists them.
fn listed(root: &Path, at: &str) -> String {
    l7r_records::features::tasks::all_text_at(root, at, "9001")
}

// The lines [`listed`] has of the task `id`.
fn of(root: &Path, at: &str, id: &str) -> String {
    let all = listed(root, at);
    let mut lines = all.lines().skip_while(|l| !l.contains(&format!("] {id} ")));
    let first = lines.next().unwrap_or_default().to_owned();
    let under = lines.take_while(|l| l.starts_with(' '));
    under.fold(first, |all, l| all + "\n" + l)
}

// A pool tree held by 9001 T01 at the clone's first commit (the tree's start), and a later commit filing 9001's tasks, which only
// `staging` holds - as a brief reads a task's line from `staging` while its tree stands at `develop`.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = pool(tag);
    filed(&root, "9001 filed", &["T01 one", "T02 two"], &[]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    (dir, root, tree)
}

// A feature report written as `make feature-report WRITE=1` writes it: report.md in the feature's directory.
#[expect(clippy::unnecessary_wraps, reason = "a `Close::report`")]
fn reported(tree: &Path, feature: &str) -> Result<(), String> {
    put(
        tree,
        &format!("specs/open/features/{feature}-x/report.md"),
        "# report\n",
    );
    Ok(())
}

// No lane here: a test that reaches the moot fails.
fn no_moot(r: &str, _: &str) -> Reply {
    panic!("moot asked of {r}")
}

const CLOSE: Close = Close {
    moot: &no_moot,
    report: &reported,
};

mod e2e;
mod kept_report;
mod lookups;

fn ran(tree: &Path, evidence: &str, knob: Base) -> Reply {
    ran_with(tree, evidence, knob, &CLOSE)
}

fn ran_with(tree: &Path, evidence: &str, knob: Base, close: &Close) -> Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    built(&args, tree, (evidence, "claude-opus-5-5"), &Ok(knob), close)
}

fn tip(root: &Path) -> String {
    git(root, &["rev-parse", STAGING])
}

// A refusal with nothing done: staging unmoved, the tree still held at its HEAD, no done ref.
fn refused(root: &Path, tree: &Path, said: &Reply, why: &str, (was, head): (&str, &str)) {
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(&said.stderr, why);
    assert_eq!(tip(root), was);
    assert_eq!(git(tree, &["rev-parse", "HEAD"]), head);
    assert!(held(root));
    assert!(!holds(root, DONE));
}

#[test]
fn an_already_built_task_is_withdrawn_onto_staging_and_its_tree_freed() {
    let (_dir, root, tree) = world("built-plain");
    let was = tip(&root);
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    // one line for the session
    assert_eq!(said.stdout.lines().count(), 1, "{}", said.stdout);
    has(&said.stdout, "9001 T01 withdrawn as already built");
    has(&said.stdout, "refs/heads/staging moved to it");
    // staging moved one commit on, the task's file closed, withdrawn with the evidence, nothing else changed
    let now = tip(&root);
    assert_eq!(git(&root, &["rev-parse", &format!("{now}^")]), was);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &now]),
        format!("{HOME}/tasks/closed/F9001.T01.md")
    );
    let line = of(&root, &now, "T01");
    assert!(line.starts_with("- [x] T01 "), "{line}");
    has(&line, " one Withdrawn ");
    has(&line, ": already built - commit 0123abcd holds it");
    has(&of(&root, &now, "T02"), "- [ ] T02 ");
    let subject = git(&root, &["log", "-1", "--format=%s", &now]);
    has(&subject, "withdrawn as already built: 9001 T01");
    // it names the model the hand-in was given
    let trailer = git(&root, &["log", "-1", "--format=%B", &now]);
    has(&trailer, "Co-Authored-By: Claude Opus 5.5 <");
    // the tree freed, no done ref (the lane has nothing of it to land), the pool's log says it
    assert!(!held(&root));
    assert!(!holds(&root, DONE));
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    assert!(log.contains("\"event\":\"withdrawn\""), "{log}");
}

// A task built by a commit on `staging` whose plan section was filled in: ticked, its section kept, beside one closed withdrawn in
// the same command.
#[test]
fn a_built_task_with_a_section_of_its_own_is_ticked_and_its_section_kept() {
    let (_dir, root, tree) = world("built-decided");
    let section = "### T01 (why)\n\n- **Approach**: the lock, kept.\n";
    l7r_gate_core::ci::fixtures::task_text(&root, HOME, "T01", section);
    filed(
        &root,
        "9001 T01: built by hand",
        &["T03 three"],
        &[
            ("rust/lib.rs", "fn built() {}\n"),
            ("specs/open/features/9001-x/plan.md", "# Plan\n"),
        ],
    );
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    // a second directory of the feature, no single one to close it in: refused, nothing done
    commit(
        &root,
        "a twin",
        &[("specs/open/features/9001-y/tasks.md", "# Tasks\n")],
    );
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let twin = tip(&root);
    let said = ran(&tree, "built by hand", Base::Staged);
    refused(
        &root,
        &tree,
        &said,
        "no single feature 9001",
        (&twin, &head),
    );
    git(&root, &["update-ref", STAGING, &was]);
    let held_both = builder_pool::Tree {
        tree: tree.clone(),
        feature: "9001".to_owned(),
        tasks: vec!["T01".to_owned(), "T02".to_owned()],
        since: String::new(),
    };
    super::register(&root, held_both);
    let args = ["T01,T02".to_owned(), "9001".to_owned()];
    let said = built(
        &args,
        &tree,
        ("built by hand", ""),
        &Ok(Base::Staged),
        &CLOSE,
    );
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "T01 ticked, its plan section kept");
    let now = tip(&root);
    has(&of(&root, &now, "T01"), "- [x] T01 ");
    let note = format!("already built - built by hand (its code: {})", &was[..10]);
    has(&of(&root, &now, "T01"), &note);
    has(&of(&root, &now, "T02"), " two Withdrawn ");
    let own = git(
        &root,
        &["show", &format!("{now}:{HOME}/tasks/closed/F9001.T01.md")],
    );
    has(&own, "the lock, kept");
    assert!(!held(&root));
}

// A task whose own commit is on `staging` with its box left open: the commit is the evidence, so the box closes and names it.
#[test]
fn a_task_whose_own_commit_staging_holds_is_closed_naming_it() {
    let (_dir, root, tree) = world("built-own-commit");
    commit(
        &root,
        "9001 T01 and a deadlock: built by hand",
        &[("rust/lib.rs", "fn built() {}\n")],
    );
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let was = tip(&root);
    let said = ran(&tree, "the coordinator built it", Base::Staged);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let now = tip(&root);
    assert_eq!(git(&root, &["rev-parse", &format!("{now}^")]), was);
    let line = of(&root, &now, "T01");
    assert!(line.starts_with("- [x] T01 "), "{line}");
    has(&line, " one Withdrawn ");
    let named = format!("the coordinator built it (its code: {})", &was[..10]);
    has(&line, &named);
    assert!(!held(&root));
}

#[test]
fn a_tree_that_carries_any_change_is_refused_with_nothing_done() {
    let (_dir, root, tree) = world("built-changed");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    put(&tree, "rust/lib.rs", "fn changed() {}\n");
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    refused(&root, &tree, &said, "carries a change", (&was, &head));
    has(&said.stderr, "rust/lib.rs");
    has(&said.stderr, "make builder-done T=T01 F=9001 MSG=");
    // code is work to hand in: no filing route named
    assert!(!said.stderr.contains("CANDIDATES"), "{}", said.stderr);
    // the change is left where it was
    assert_eq!(
        std::fs::read_to_string(tree.join("rust/lib.rs")).unwrap(),
        "fn changed() {}\n"
    );
}

#[test]
fn a_filing_alone_is_refused_with_the_route_for_it_named() {
    // a builder that found its task already built may have filed another with `make task-add`, which leaves its tree a change, so
    // the refusal names the way on: the filing put back, the task listed for the session to file
    let (_dir, root, tree) = world("built-filed");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    l7r_gate_core::ci::fixtures::tasks(&tree, HOME, &["T03 found"]);
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    refused(&root, &tree, &said, "carries a change", (&was, &head));
    has(&said.stderr, "CANDIDATES as NOT filed");
    // the discard guard refuses that checkout over the changed tasks.md without its escape, so the command holds it
    has(
        &said.stderr,
        &format!(
            "`DISCARD_OK=\"a filing put back for the session\" git -C {} checkout -- specs/",
            tree.display()
        ),
    );
    has(
        &said.stderr,
        &format!("git -C {} clean -fdq -- specs/", tree.display()),
    );
}

#[test]
fn a_commit_in_the_tree_since_its_start_is_a_change_too() {
    let (_dir, root, tree) = world("built-committed");
    let start = git(&tree, &["rev-parse", "HEAD"]);
    let at = Started {
        start: "develop".to_owned(),
        base: start,
    };
    builder_pool::set_started(&root.join(".git"), &tree, &at).unwrap();
    commit(&tree, "by hand", &[("rust/lib.rs", "fn mine() {}\n")]);
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    refused(&root, &tree, &said, "carries a change", (&was, &head));
    has(&said.stderr, "1 commit(s) since its start");
}

#[test]
fn no_evidence_and_a_withdrawal_task_withdraw_refuses_are_refused_with_nothing_done() {
    let (_dir, root, tree) = world("built-refused");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    refused(
        &root,
        &tree,
        &ran(&tree, "  ", Base::Staged),
        "ALREADY_BUILT names the commit or the evidence",
        (&was, &head),
    );
    // a task never filed: task-withdraw's own refusal, the tree put back where it stood
    let one = l7r_gate_core::ci::fixtures::task_file(HOME, "T01");
    std::fs::remove_file(root.join(one)).unwrap();
    commit(&root, "T01 gone", &[]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let was = tip(&root);
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    refused(&root, &tree, &said, "T01 is no open task", (&was, &head));
}

// A box another hand-in ticked on `staging` while this builder was at work (527 T77): nothing is committed and the tree is freed. It
// would catch the refusal that left the tree held.
#[test]
fn a_task_ticked_on_staging_meanwhile_commits_nothing_and_frees_the_tree() {
    let (_dir, root, tree) = world("built-ticked");
    l7r_gate_core::ci::fixtures::tick(&root, HOME, &["T01"]);
    commit(&root, "T01 ticked", &[]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let was = tip(&root);
    let said = ran(&tree, "T02's hand-in", Base::Staged);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(
        &said.stdout,
        "9001 T01 ticked on refs/heads/staging already, nothing committed",
    );
    assert_eq!(said.stdout.lines().count(), 1, "{}", said.stdout);
    assert_eq!(tip(&root), was);
    assert!(!held(&root) && !holds(&root, DONE));
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    let line = log.lines().find(|l| l.contains("\"withdrawn\"")).unwrap();
    assert!(line.contains("ticked_on"), "{line}");
}

// Two tasks held, one ticked on `staging` meanwhile: the other alone is withdrawn, the ticked line left as it stands.
#[test]
fn of_two_tasks_the_one_ticked_meanwhile_is_left_and_the_other_withdrawn() {
    let (_dir, root, tree) = world("built-ticked-one");
    l7r_gate_core::ci::fixtures::tick(&root, HOME, &["T01"]);
    filed(&root, "T01 ticked", &["T03 three"], &[]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let was = of(&root, STAGING, "T01");
    let both = builder_pool::Tree {
        tree: tree.clone(),
        feature: "9001".to_owned(),
        tasks: vec!["T01".to_owned(), "T02".to_owned()],
        since: String::new(),
    };
    super::register(&root, both);
    let args = ["T01,T02".to_owned(), "9001".to_owned()];
    let words = ("commit 0123abcd holds it", "claude-opus-5-5");
    let said = built(&args, &tree, words, &Ok(Base::Staged), &CLOSE);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "; T01 ticked there already; ");
    assert_eq!(of(&root, STAGING, "T01"), was);
    has(&of(&root, STAGING, "T02"), " two Withdrawn ");
    assert!(!held(&root));
}

// The staging that holds T01 as 9001's last open box.
fn last_box(root: &Path) -> String {
    l7r_gate_core::ci::fixtures::tick(root, HOME, &["T02"]);
    commit(root, "T02 done", &[]);
    git(root, &["update-ref", STAGING, "HEAD"]);
    tip(root)
}

// The feature's last open box, which a withdrawal refuses (its last tick runs the closing check), is ticked, its report written
// first, committed onto staging and the tree freed.
// Asserts FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report.
#[test]
fn the_feature_s_last_open_box_is_ticked_with_its_report_written() {
    let (_dir, root, tree) = world("built-last");
    let was = last_box(&root);
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    assert_eq!(said.stdout.lines().count(), 1, "{}", said.stdout);
    has(&said.stdout, "the feature's last box, its report written");
    let now = tip(&root);
    assert_eq!(git(&root, &["rev-parse", &format!("{now}^")]), was);
    let subject = git(&root, &["log", "-1", "--format=%s", &now]);
    has(&subject, "ticked as already built: 9001 T01");
    let files = git(&root, &["show", "--name-only", "--format=", &now]);
    has(&files, "specs/closed/features/9001-x/report.md");
    // the task closed with the evidence as its verify note
    let ticked = of(&root, &now, "T01");
    has(&ticked, "- [x] T01 ");
    has(
        &ticked,
        "verify: DONE. already built - commit 0123abcd holds it",
    );
    assert!(!held(&root));
    assert!(!holds(&root, DONE));
}

// In the open folder, that last box takes the feature to the closed ones in the same commit; one that cannot move refuses it all.
#[test]
fn the_last_box_of_a_feature_in_the_open_folder_moves_it_to_the_closed_ones() {
    let report = |t: &Path, _: &str| {
        put(t, "specs/open/features/9001-x/report.md", "# report\n");
        Ok(())
    };
    let close = Close {
        moot: &no_moot,
        report: &report,
    };
    let shelved = |tag: &str, files: &[(&str, &str)]| {
        let (dir, root, tree) = world(tag);
        last_box(&root);
        if !files.is_empty() {
            commit(&root, "beside its last box", files);
        }
        git(&root, &["update-ref", STAGING, "HEAD"]);
        (dir, root, tree)
    };
    let (_dir, root, tree) = shelved("built-last-shelved", &[]);
    let said = ran_with(&tree, "commit 0123abcd holds it", Base::Staged, &close);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let files = git(
        &root,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            STAGING,
            "specs/open",
            "specs/closed",
        ],
    );
    has(&files, "specs/closed/features/9001-x/report.md");
    assert!(!files.contains("specs/open/features/9001-x/"), "{files}");
    // a file stands where the folder of the closed ones would be made
    let (_dir, root, tree) = shelved("built-last-unmoved", &[("specs/closed", "x\n")]);
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let said = ran_with(&tree, "c 0123", Base::Staged, &close);
    refused(
        &root,
        &tree,
        &said,
        "refused - nothing done: specs/closed/features: ",
        (&was, &head),
    );
    assert_eq!(git(&tree, &["status", "--porcelain", "-uall"]), "");
}

// A report that cannot be written, or a tick the closing check refuses: nothing done, and what was written cleaned from the tree.
#[test]
fn a_last_box_whose_report_or_tick_is_refused_leaves_nothing_behind() {
    let (_dir, root, tree) = world("built-last-refused");
    let was = last_box(&root);
    let head = git(&tree, &["rev-parse", "HEAD"]);
    let unwritten = |_: &Path, _: &str| Err("no event log\n".to_owned());
    let close = Close {
        moot: &no_moot,
        report: &unwritten,
    };
    let said = ran_with(&tree, "c 0123", Base::Staged, &close);
    refused(
        &root,
        &tree,
        &said,
        "the feature report could not be written: no event log",
        (&was, &head),
    );
    // a report written where the closing check does not find it: the tick refused, the stray file gone
    let stray = |t: &Path, _: &str| {
        put(t, "specs/open/features/9001-x/stray.md", "x\n");
        Ok(())
    };
    let close = Close {
        moot: &no_moot,
        report: &stray,
    };
    let said = ran_with(&tree, "c 0123", Base::Staged, &close);
    refused(
        &root,
        &tree,
        &said,
        "T01 is the feature's last open box, and its tick refused",
        (&was, &head),
    );
    has(&said.stderr, "report.md");
    assert_eq!(git(&tree, &["status", "--porcelain", "-uall"]), "");
    // a second specs/open/features/9001-* directory beside the feature's: no single one to tick in, refused, the stray directory gone
    let twin = |t: &Path, _: &str| {
        put(t, "specs/open/features/9001-y/tasks.md", "# Tasks\n");
        Ok(())
    };
    let close = Close {
        moot: &no_moot,
        report: &twin,
    };
    let said = ran_with(&tree, "c 0123", Base::Staged, &close);
    refused(
        &root,
        &tree,
        &said,
        "no single feature 9001 under",
        (&was, &head),
    );
    assert_eq!(git(&tree, &["status", "--porcelain", "-uall"]), "");
}

// A pool tree held for the lane's repair r9 (`main r9`), briefed with `REPAIR=r9`.
fn repair_world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = world(tag);
    let held = builder_pool::Tree {
        tree: tree.clone(),
        feature: "main".to_owned(),
        tasks: vec!["r9".to_owned()],
        since: String::new(),
    };
    super::register(&root, held);
    let brief = serde_json::json!({"utc": "2026-12-03T00:00:00Z", "event": "brief", "tree": tree, "detail": "main r9", "kind": "fix", "repair": "r9"});
    put(&root, ".git/builder-pool.log", &format!("{brief}\n"));
    (dir, root, tree)
}

fn repair_ran(tree: &Path, moot: &dyn Fn(&str, &str) -> Reply) -> Reply {
    let close = Close {
        moot,
        report: &reported,
    };
    let args = ["r9".to_owned(), "main".to_owned()];
    built(
        &args,
        tree,
        ("fixed by 9b15 (r197)", ""),
        &Ok(Base::Staged),
        &close,
    )
}

// A lane repair found already built is answered moot, as `make repair-moot` answers it, with no commit and staging unmoved, and its
// tree freed. It has no spec directory, so the way a task is withdrawn would refuse it.
#[test]
fn an_already_built_repair_is_answered_moot_and_its_tree_freed() {
    let (_dir, root, tree) = repair_world("built-repair");
    let was = tip(&root);
    let asked = std::cell::RefCell::new(Vec::new());
    let moot = |r: &str, why: &str| {
        asked.borrow_mut().push(format!("{r}: {why}"));
        Reply {
            stdout: "repair-moot: r9 answered moot (on staging), a moot line of x\n".to_owned(),
            stderr: String::new(),
            code: 0,
        }
    };
    let said = repair_ran(&tree, &moot);
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    assert_eq!(said.stdout.lines().count(), 1, "{}", said.stdout);
    has(
        &said.stdout,
        "repair r9 answered moot as already built (repair-moot: r9 answered moot (on staging)",
    );
    assert_eq!(
        *asked.borrow(),
        ["r9: already built - fixed by 9b15 (r197)"]
    );
    assert_eq!(tip(&root), was);
    assert!(!held(&root));
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    assert!(log.contains("\"moot\":\"r9\""), "{log}");
}

// The moot refused (its change on neither main nor staging): said, nothing done, the tree still held.
#[test]
fn a_repair_the_lane_will_not_moot_is_refused_with_its_tree_held() {
    let (_dir, root, tree) = repair_world("built-repair-refused");
    let was = tip(&root);
    let moot = |_: &str, _: &str| Reply {
        stdout: String::new(),
        stderr: "repair-moot: r9 is not moot - its change is not on origin/main\n".to_owned(),
        code: 1,
    };
    let said = repair_ran(&tree, &moot);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(&said.stderr, "refused - nothing done");
    has(&said.stderr, "r9 is not moot");
    assert_eq!(tip(&root), was);
    assert!(held(&root));
}

// The process's path for a repair: `ALREADY_BUILT` set, the moot asked of the lane's hold - here none, so refused, the tree held.
#[test]
fn the_process_asks_a_repair_s_moot_of_the_lane_s_hold() {
    let (_dir, root, tree) = repair_world("built-repair-cli");
    let was = tip(&root);
    let args = ["r9".to_owned(), "main".to_owned()];
    let var = |n: &str| {
        if n == "ALREADY_BUILT" {
            "fixed by 9b15 (r197)".to_owned()
        } else {
            String::new()
        }
    };
    let said = crate::hand_in::cli_held(&args, &tree, &var, &crate::NoHold);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(&said.stderr, "no lane answers r9 here");
    assert_eq!(tip(&root), was);
    assert!(held(&root));
}

// A hand-in that ended 0 writes its tasks' line of the usage log, one found already built too; one refused writes none.
// Asserts TASK_USAGE_LOGGED.logged_as_task_finishes.
#[test]
fn a_hand_in_that_ended_0_writes_its_line_of_the_usage_log() {
    let (_dir, root, tree) = world("built-used");
    let common = root.join(".git");
    let log = common.join(l7r_gate_measure_usage::measure::usage_log::FILE);
    let args = ["T01".to_owned(), "9001".to_owned()];
    let var = |n: &str| {
        if n == "ALREADY_BUILT" {
            "commit 0123abcd holds it".to_owned()
        } else {
            String::new()
        }
    };
    let ran = || crate::hand_in::cli_held(&args, &tree, &var, &crate::NoHold);
    // the knob unset: the withdrawal has no staging to go to
    assert_eq!(ran().code, 2);
    assert!(!log.exists());
    put(
        &root,
        "docs/settings/switches.json",
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    let said = ran();
    assert_eq!(said.code, 0, "{}", said.stderr);
    let text = std::fs::read_to_string(&log).unwrap();
    let line: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(line["feature"], "9001");
    assert_eq!(line["tasks"], serde_json::json!(["T01"]));
}

// A tree a stopped hand-in left at staging's tip: the commits since its start that staging holds are no change of its own.
#[test]
fn commits_since_the_start_that_staging_holds_are_no_change() {
    let (_dir, root, tree) = world("built-at-tip");
    let start = git(&tree, &["rev-parse", "HEAD"]);
    let at = Started {
        start: "develop".to_owned(),
        base: start,
    };
    builder_pool::set_started(&root.join(".git"), &tree, &at).unwrap();
    git(&tree, &["checkout", "-q", "--detach", STAGING]);
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    has(&said.stdout, "9001 T01 withdrawn as already built");
}

#[test]
fn a_hand_in_base_off_staging_is_refused_naming_the_steps_by_hand() {
    let (_dir, root, tree) = world("built-origin");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let said = ran(&tree, "commit 0123abcd holds it", Base::Origin);
    refused(&root, &tree, &said, "hand-in-base is origin", (&was, &head));
    has(&said.stderr, "make builder-tree-release T=T01 F=9001");
    has(&said.stderr, "make task-withdraw F=9001 T=T01 WHY=");
}

#[test]
fn a_lost_swap_writes_the_withdrawal_again_on_the_tip_that_stands() {
    let (_dir, root, tree) = world("built-race");
    let other = root.clone();
    let once = Rc::new(Cell::new(false));
    let once_ = Rc::clone(&once);
    BETWEEN.with(|b| {
        *b.borrow_mut() = Some(Box::new(move || {
            if !once_.replace(true) {
                commit(
                    &other,
                    "another filing",
                    &[("specs/open/features/9001-x/notes.md", "n\n")],
                );
                git(&other, &["update-ref", STAGING, "HEAD"]);
            }
        }));
    });
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    BETWEEN.with(|b| *b.borrow_mut() = None);
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    let now = tip(&root);
    // the withdrawal stands on the other filing, which staging still holds
    let parent = git(&root, &["log", "-1", "--format=%s", &format!("{now}^")]);
    assert_eq!(parent, "another filing");
    has(&of(&root, &now, "T01"), " one Withdrawn ");
}

// The hand-in's arm: `ALREADY_BUILT` set sends `make builder-done` here, the base read from the clone's switch record.
#[test]
fn the_hand_in_s_already_built_variable_takes_this_path() {
    let (_dir, root, tree) = world("built-cli");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let args = ["--hand-in".to_owned(), "T01".to_owned(), "9001".to_owned()];
    let var = |n: &str| {
        if n == "ALREADY_BUILT" {
            "commit 0123abcd".to_owned()
        } else {
            String::new()
        }
    };
    let said = crate::hand_in::cli_with(&args[1..], &tree, &var, &CLOSE);
    refused(&root, &tree, &said, "refused - nothing done", (&was, &head));
}

// No base, no task named, and no staging branch: each refused, nothing done.
#[test]
fn an_unread_base_no_task_and_no_staging_are_refused_with_nothing_done() {
    let (_dir, root, tree) = world("built-unread");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let no_base = built(
        &["T01".to_owned(), "9001".to_owned()],
        &tree,
        ("c", ""),
        &Err("no switch record".to_owned()),
        &CLOSE,
    );
    refused(
        &root,
        &tree,
        &no_base,
        "hand-in: refused - nothing done: no switch record",
        (&was, &head),
    );
    let no_task = built(
        &[String::new(), "9001".to_owned()],
        &tree,
        ("c", ""),
        &Ok(Base::Staged),
        &CLOSE,
    );
    assert_eq!(no_task.code, 2, "{}", no_task.stderr);
    has(&no_task.stderr, "usage: make builder-done");
    git(&root, &["update-ref", "-d", STAGING]);
    let said = ran(&tree, "c", Base::Staged);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(&said.stderr, "refs/heads/staging does not exist");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(held(&root));
}

// Every swap lost: STOPPED, the tree back at its HEAD and still held.
#[test]
fn a_swap_lost_every_time_stops_with_the_tree_held() {
    let (_dir, root, tree) = world("built-lost");
    let head = git(&tree, &["rev-parse", "HEAD"]);
    let other = root.clone();
    let n = Rc::new(Cell::new(0));
    let n_ = Rc::clone(&n);
    BETWEEN.with(|b| {
        *b.borrow_mut() = Some(Box::new(move || {
            n_.set(n_.get() + 1);
            commit(
                &other,
                "another",
                &[(
                    "specs/open/features/9001-x/notes.md",
                    &format!("{}\n", n_.get()),
                )],
            );
            git(&other, &["update-ref", STAGING, "HEAD"]);
        }));
    });
    let said = ran(&tree, "c", Base::Staged);
    BETWEEN.with(|b| *b.borrow_mut() = None);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(
        &said.stderr,
        "builder-done: STOPPED - nothing done: the swap of refs/heads/staging was lost",
    );
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(held(&root));
}

// The process's report is `make feature-report F= WRITE=1`'s, written into the tree; a feature with no directory is its refusal.
#[test]
fn the_process_s_report_is_the_feature_report_written_into_the_tree() {
    let (_dir, _root, tree) = world("built-report");
    git(&tree, &["checkout", "-q", "--detach", STAGING]);
    let wrote = crate::closing_report::write(&tree, "9001", "");
    assert_eq!(wrote, Ok(()));
    assert!(tree.join("specs/open/features/9001-x/report.md").is_file());
    let none = crate::closing_report::write(&tree, "9404", "").unwrap_err();
    has(&none, "no feature 9404");
}

mod moot;

// `staging`'s lock held past the wait puts the tree back at its HEAD, so the next run withdraws the task; left on the withdrawal's
// commit, it would not.
#[test]
fn a_swap_git_refuses_on_a_held_lock_puts_the_tree_back_at_its_head() {
    let (_dir, root, tree) = world("built-lock");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let lock = root.join(".git/refs/heads/staging.lock");
    let at = lock.clone();
    BETWEEN.with(|b| *b.borrow_mut() = Some(Box::new(move || std::fs::write(&at, "").unwrap())));
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    BETWEEN.with(|b| *b.borrow_mut() = None);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert_eq!((said.code, tip(&root)), (1, was));
    has(&said.stderr, "staging.lock");
    assert!(held(&root));
    std::fs::remove_file(lock).unwrap();
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!held(&root));
}

// The tree's own git directory, where its `index.lock` stands.
fn own(tree: &Path) -> PathBuf {
    PathBuf::from(git(tree, &["rev-parse", "--absolute-git-dir"]))
}

// Catches a step between the move to `staging`'s tip and the swap whose failure leaves the withdrawal half written: here the
// commit's message cannot be written, a directory standing in its place.
#[test]
fn a_step_that_fails_outright_puts_the_tree_back() {
    let (_dir, root, tree) = world("built-step");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let message = own(&tree).join("already-built-message");
    std::fs::create_dir(&message).unwrap();
    let said = ran(&tree, "c 0123", Base::Staged);
    assert_eq!((said.code, tip(&root)), (1, was));
    has(
        &said.stderr,
        "nothing committed, the tree back at its HEAD and still held",
    );
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&tree, &["status", "--porcelain", "-uall"]), "");
    // so the next run withdraws the task
    std::fs::remove_dir(&message).unwrap();
    let said = ran(&tree, "c 0123", Base::Staged);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!held(&root));
}

// Catches a put-back that fails with git's words alone, as on 2026-12-25: the tree's index lock taken while the withdrawal is
// written and held past every try. What stopped the withdrawal, each path left and the commands that put them back are said, and
// those commands do it.
#[test]
fn a_put_back_that_fails_names_the_paths_left_and_how_to_put_them_back() {
    let (_dir, root, tree) = world("built-left");
    let was = last_box(&root);
    let head = git(&tree, &["rev-parse", "HEAD"]);
    let lock = own(&tree).join("index.lock");
    let locked = |t: &Path, f: &str| {
        std::fs::write(&lock, "").unwrap();
        reported(t, f)?;
        Err("no event log\n".to_owned())
    };
    let close = Close {
        moot: &no_moot,
        report: &locked,
    };
    let said = ran_with(&tree, "c 0123", Base::Staged, &close);
    assert_eq!((said.code, tip(&root)), (1, was));
    has(&said.stderr, "could not be written: no event log");
    has(&said.stderr, "index.lock");
    has(&said.stderr, "?? specs/open/features/9001-x/report.md");
    let back = format!("checkout -q -f --detach {head} && ");
    has(&said.stderr, &back);
    assert!(held(&root));
    std::fs::remove_file(&lock).unwrap();
    let (_, command) = said.stderr.split_once("put it back with `").unwrap();
    let (command, _) = command.split_once('`').unwrap();
    let at = format!("git -C {} ", tree.display());
    let ran = command.split(" && ").map(|one| {
        let (_, args) = one.split_once(&at).unwrap();
        git(&tree, &args.split(' ').collect::<Vec<_>>())
    });
    assert_eq!(ran.count(), 2);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&tree, &["status", "--porcelain", "-uall"]), "");
}

// What stopped a withdrawal is said whichever way it stopped, where the put-back's own failure is added to it.
#[test]
fn each_way_a_withdrawal_stops_says_its_cause() {
    use super::super::already_built::{stopped, Onto};
    let base = Reply {
        code: 2,
        stdout: String::new(),
        stderr: "no staging\n".to_owned(),
    };
    let says = |came: Result<Onto, String>, why: &str| assert_eq!(stopped(&came), why);
    says(Err("git add failed".to_owned()), "git add failed");
    says(Ok(Onto::Refused("a refusal\n".to_owned())), "a refusal");
    says(Ok(Onto::Base(base)), "no staging");
    says(Ok(Onto::Nothing), "nothing was left to write");
    let lost = "the swap of refs/heads/staging was lost every time";
    says(Ok(Onto::Lost), lost);
}
