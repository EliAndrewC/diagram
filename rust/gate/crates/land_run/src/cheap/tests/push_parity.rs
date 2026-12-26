// The push's questions as the first pass asks them: its unrelated-history refusal and its in-progress rule over every spec
// directory the delta touches and the feature pointer. And two cases that would otherwise be met only at the push: a ledger row
// owed for a pass made after the first pass, and a block of a batch's second task changed since its review.

use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{git, plan_files, put, whole_plan};

use super::super::super::tests::{fx, has, Fx, NOTE};
use super::tasks;

// The first pass of `T` over the fixture's feature.
fn first_pass(fx: &Fx, t: &[&str]) -> Vec<String> {
    let d = fx.root.join("specs/open/features/449-x");
    fx.land
        .cheap_refusals(&d, &tasks(t), NOTE, &crate::Pass::Landing, None)
        .unwrap()
}

// The push's `refuse_unrelated_history`: a tree on a history main no longer shares is refused in the first pass, before the pass
// writes anything of its own - the cure is a fresh worktree from origin/main.
// Asserts UNRELATED_HISTORY_REFUSED.first_pass_says_it_alone.
// Asserts UNRELATED_HISTORY_REFUSED.unrelated_tree_refused.
// Asserts UNRELATED_HISTORY_REFUSED.remade_never_merged.
#[test]
fn a_tree_whose_history_shares_no_commit_with_main_s_is_refused_before_anything_is_written() {
    let fx = fx("parity-unrelated");
    git(&fx.root, &["checkout", "-q", "--orphan", "old"]);
    git(&fx.root, &["commit", "-qm", "the old history"]);
    let before = git(&fx.root, &["rev-parse", "HEAD"]);
    let stops = first_pass(&fx, &["T1"]);
    assert_eq!(stops.len(), 1, "{stops:?}");
    // the main checkout named as the shell's `$MAIN` names it, by the layout resolver: the fixture's root, the common directory's
    // parent, the coordinator's tree its registry names; the whole refusal pinned, its words the shell's
    let (main, root) = (fx.root.canonicalize().unwrap(), fx.root.display());
    let main = main.display();
    let words = format!("this tree's history shares no commit with main's - main's history was rewritten (feature 301's scrub, .tooling/logs/history-rewrite-301/). A pull would merge the old history back in. Remake it as a fresh worktree from origin/main, never a clone (docs/process/worktrees.md):
  git -C {main} worktree add --detach {root}.new origin/main  # BUILDER_TREE_OK: unrelated history remade
then cherry-pick into it any unpushed commits that record does not list (git -C {root} log --oneline HEAD --not --remotes) and retire {root} - a pool tree by make builder-tree-drop TREE={root} REASON=\"unrelated history\", then make builder-tree-adopt TREE={root}.new");
    assert_eq!(stops[0], words);
    assert!(!stops[0].contains("git clone"), "{}", stops[0]);
    let remake = format!("git -C {main} worktree add --detach {root}.new origin/main");
    assert_eq!(git(&fx.root, &["rev-parse", "HEAD"]), before);
    // with a coordinator's tree apart from it in the registry: still the main checkout, the common directory's parent
    let coordinator = l7r_text::builder_pool::Tree {
        tree: fx.dir.path().join("coordinator"),
        feature: String::new(),
        tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_text::builder_pool::write(&fx.root.join(".git"), &[coordinator]).unwrap();
    let said = fx.land.unrelated_history().unwrap();
    has(&said, &remake);
    assert!(!said.contains(".clones/"), "{said}");
    // no origin/main to judge against (a fresh repository's case, as the shell's first line has it): nothing refused
    git(&fx.root, &["remote", "remove", "origin"]);
    assert_eq!(fx.land.unrelated_history(), Ok(String::new()));
}

// main's rewrite kept its early commits, so a tree left on the old history shares them with it and has a merge base: 3,768 of main's
// 6,972 in the rewrite of 2026-10-01. Such a tree passed, and its next merge brought the dropped files back (526 T70). It is told by a
// commit of its own that the record on origin/main gives another id; one the record gives its own id, and one it does not hold, are no
// sign of the old history.
// Asserts UNRELATED_HISTORY_REFUSED.unrelated_tree_refused.
#[test]
fn a_tree_holding_a_commit_main_s_rewrite_replaced_is_refused_though_they_share_commits() {
    let fx = fx("parity-replaced");
    let commit = |file: &str| {
        put(&fx.root, file, "x\n");
        git(&fx.root, &["add", "-A"]);
        git(&fx.root, &["commit", "-qm", file]);
        git(&fx.root, &["rev-parse", "HEAD"])
    };
    let tip = git(&fx.root, &["rev-parse", "HEAD"]);
    let (old, newer, own) = (commit("old"), commit("newer"), commit("own"));
    // main's record of the rewrite, pushed: `rows` of an old id and a new one
    let record = |rows: &[(&str, &str)]| {
        git(&fx.root, &["checkout", "-q", "--detach", "origin/main"]);
        let rows: String = rows.iter().map(|(a, b)| format!("    {a} {b}\n")).collect();
        let head = "    old commit                               new commit\n";
        put(
            &fx.root,
            ".tooling/logs/history-rewrite-301/00-ff.md",
            &(head.to_owned() + &rows),
        );
        git(&fx.root, &["add", "-A"]);
        git(&fx.root, &["commit", "-qm", "the record"]);
        git(&fx.root, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        git(&fx.root, &["fetch", "-q", "origin"]);
        git(&fx.root, &["checkout", "-q", "--detach", &own]);
    };
    // no record on main, then one that keeps the tree's commits: nothing refused
    assert_eq!(fx.land.unrelated_history(), Ok(String::new()));
    record(&[(&old, &old), (&newer, &newer)]);
    assert_eq!(fx.land.unrelated_history(), Ok(String::new()));
    record(&[(&old, &tip), (&newer, &tip)]);
    let stops = first_pass(&fx, &["T1"]);
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(&stops[0], &format!("this tree is on the history that main's rewrite replaced (2 of its commits, the newest {newer}) - main's history was rewritten (feature 301's scrub, .tooling/logs/history-rewrite-301/)."));
    has(
        &stops[0],
        "then cherry-pick into it any unpushed commits that record does not list (git -C ",
    );
    // a tree at main's own tip holds none
    git(&fx.root, &["checkout", "-q", "--detach", "origin/main"]);
    assert_eq!(fx.land.unrelated_history(), Ok(String::new()));
}

// A git that cannot answer either question is an error, never a clear.
// Asserts UNRELATED_HISTORY_REFUSED.unrelated_tree_refused.
#[test]
fn a_tree_whose_commits_or_record_cannot_be_read_is_not_passed() {
    let fx = fx("parity-replaced-unread");
    fx.in_delta("own", "x\n");
    for (sub, says) in [
        (
            "rev-list",
            "could not list the tree's own commits: fatal: unread\n",
        ),
        (
            "grep",
            "could not read main's rewrite records: fatal: unread\n",
        ),
    ] {
        let before = l7r_os::spawn::answering(None);
        let given = before.clone().unwrap();
        l7r_os::spawn::answering(Some(Rc::new(move |cmd: &Command, input: &str| {
            let unread = cmd.get_program() == "git" && cmd.get_args().any(|a| a == sub);
            let fatal = || Output {
                status: ExitStatus::from_raw(128 << 8),
                stdout: Vec::new(),
                stderr: b"fatal: unread\n".to_vec(),
            };
            unread.then(fatal).or_else(|| given(cmd, input))
        })));
        assert_eq!(fx.land.unrelated_history(), Err(says.to_owned()));
        l7r_os::spawn::answering(before);
    }
}

// The two ids of a record's row, as `^ +[0-9a-f]{40} [0-9a-f]{40}$` reads it.
fn ids(line: &str) -> Option<(&str, &str)> {
    let (old, new) = line.strip_prefix(' ')?.trim_start().split_once(' ')?;
    let id = |s: &str| s.len() == 40 && s.bytes().all(|b| b"0123456789abcdef".contains(&b));
    (id(old) && id(new)).then_some((old, new))
}

// The record both copies read stands where they look for it, in the form they read: moved or reformatted, they would pass every tree.
// Asserts UNRELATED_HISTORY_REFUSED.unrelated_tree_refused.
#[test]
fn the_record_of_main_s_rewrite_is_where_the_question_reads_it() {
    let at =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.tooling/logs/history-rewrite-301");
    let mut replaced = 0;
    for part in std::fs::read_dir(at).unwrap() {
        let text = std::fs::read_to_string(part.unwrap().path()).unwrap();
        let rows = text.lines().filter_map(ids);
        replaced += rows.filter(|(old, new)| old != new).count();
    }
    assert_eq!(replaced, 3204);
}

// The push's in-progress rule over every touched spec directory: another feature the delta touches with a task in progress
// refuses the push. It is asked with none of the landing's tasks (here T1), which the push's environment names for the landed
// feature alone, so feature 449's landing of T5 would leave 450's started T5 holding. A status line that closes the feature holds
// nothing, and a holding answer that fails holds, as the push fails closed.
#[test]
fn another_feature_in_progress_that_the_delta_touches_is_refused_unless_its_status_closes_it() {
    let fx = fx("parity-other");
    l7r_gate_core::ci::fixtures::tasks(&fx.root, "specs/open/features/450-y", &["T5 five"]);
    fx.in_delta("specs/open/features/450-y/notes.md", "y\n");
    let held = "T5 five  <- the active task (make task-start)\n";
    fx.answers
        .holding_by
        .borrow_mut()
        .insert("450-y".to_owned(), held.to_owned());
    let stops = first_pass(&fx, &["T1"]);
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(
        &stops[0],
        "specs/open/features/450-y has a task IN PROGRESS",
    );
    has(&stops[0], "T5 five");
    let asked = fx.answers.asked.borrow().join("\n");
    has(
        &asked,
        &format!("holding {}/specs/open/features/450-y []", fx.root.display()),
    );
    drop(asked);
    // a feature the delta touches whose holding answer is clean holds nothing
    l7r_gate_core::ci::fixtures::tasks_done(&fx.root, "specs/open/features/450-w", &["T1 done"]);
    fx.in_delta("specs/open/features/450-w/notes.md", "w\n");
    // a spec directory with no tasks.md asks nothing
    fx.in_delta("specs/open/features/450-z/notes.md", "z\n");
    fx.in_delta(
        "specs/open/features/450-y/spec.md",
        "# y\n\n**Status**: Done - closed\n",
    );
    assert_eq!(first_pass(&fx, &["T1"]), Vec::<String>::new());
    fx.in_delta(
        "specs/open/features/450-y/spec.md",
        "# y\n\n**Status**: Open\n",
    );
    fx.answers
        .holding_by
        .borrow_mut()
        .insert("450-y".to_owned(), "fails".to_owned());
    let stops = first_pass(&fx, &["T1"]);
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(
        &stops[0],
        "specs/open/features/450-y has a task IN PROGRESS",
    );
}

// The feature pointer too: `.tooling/feature.json` naming a feature in progress the delta does not touch refuses the push; the
// pointer naming the landed feature asks nothing more.
#[test]
fn the_feature_pointer_naming_a_feature_in_progress_is_refused() {
    let fx = fx("parity-pointer");
    l7r_gate_core::ci::fixtures::tasks(&fx.root, "specs/open/features/450-y", &["T5 five"]);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "450 on main"]);
    git(&fx.root, &["push", "-q", "origin", "HEAD:main"]);
    fx.answers
        .holding_by
        .borrow_mut()
        .insert("450-y".to_owned(), "T5 five\n".to_owned());
    let pointer = ".tooling/feature.json";
    fx.in_delta(
        pointer,
        "{\"feature_directory\": \"specs/open/features/450-y/\"}\n",
    );
    let stops = first_pass(&fx, &["T1"]);
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(
        &stops[0],
        "specs/open/features/450-y has a task IN PROGRESS",
    );
    fx.in_delta(
        pointer,
        "{\"feature_directory\": \"specs/open/features/449-x\"}\n",
    );
    assert_eq!(first_pass(&fx, &["T1"]), Vec::<String>::new());
    // an empty pointer (`json-field`'s `-`) names none
    fx.in_delta(pointer, "{\"feature_directory\": \"\"}\n");
    assert_eq!(first_pass(&fx, &["T1"]), Vec::<String>::new());
    // a pointer kept from before its feature's directory moved is read where the feature stands now, as the push's `find` reads it
    // (S1183): read as written it names no tasks, and the refusal came only at the push, after the gate
    let point = |at: &str| {
        let text = format!("{{\"feature_directory\": \"{at}\"}}\n");
        fx.in_delta(pointer, &text);
        first_pass(&fx, &["T1"])
    };
    let stops = point("specs/450-y/");
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(
        &stops[0],
        "specs/open/features/450-y has a task IN PROGRESS",
    );
    // the landed feature's old path is left to its own hold; one that stands nowhere names no tasks
    assert_eq!(point("specs/449-x"), Vec::<String>::new());
    assert_eq!(point("specs/777-gone"), Vec::<String>::new());
}

// A landing ruled ready beside the active task is told so to the push in `L7R_LAND_READY`, which exempts the landed feature's
// hold alone: the first pass still asks every other feature, and refuses one that holds, as the push does.
#[test]
fn a_landing_ruled_ready_still_asks_every_other_feature_as_the_push_does() {
    let fx = fx("parity-ready");
    l7r_gate_core::ci::fixtures::tasks(&fx.root, "specs/open/features/450-y", &["T5 five"]);
    fx.in_delta("specs/open/features/450-y/notes.md", "y\n");
    fx.answers
        .holding_by
        .borrow_mut()
        .insert("450-y".to_owned(), "T5 five\n".to_owned());
    fx.land
        .ready
        .borrow_mut()
        .push(fx.root.join("specs/open/features/449-x"));
    let stops = first_pass(&fx, &["T1"]);
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(
        &stops[0],
        "specs/open/features/450-y has a task IN PROGRESS",
    );
    let asked = fx.answers.asked.borrow().join("\n");
    assert!(asked.contains("450-y"), "{asked}");
}

// A check pass made while the gate ran that the landing's last write does not take (traced to no task it lands) would be met by
// the push's ledger row. Asked again after that write, it refuses before the push, naming the cure.
#[test]
fn a_pass_the_landing_s_last_write_does_not_take_refuses_before_the_push() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
    let fx = fx("parity-ledger");
    *fx.answers.ledger_seq.borrow_mut() = vec![String::new(), "| ? | owed |\n".to_owned()];
    let d = fx.root.join("specs/open/features/449-x");
    assert_eq!(fx.land.land(&d, &tasks(&["T1"]), NOTE), Ok(2));
    let err = fx.said().1;
    has(&err, "land: refused before the push - nothing pushed");
    has(&err, "make ledger-owed WRITE=");
    assert!(!fx.subjects().contains("T1 ticked"));
    assert!(!fx.log().contains("sync-with-main.sh done"));
    let asked = fx.answers.asked.borrow().join("\n");
    // the landing writes none: no `staging` here, so nothing is filed onto it either
    assert_eq!(asked.matches("ledger --write").count(), 0);
}

// What the landing's write does with each pass, through the real ledger: its own task's pass is written whatever its reply (no
// transcript: `see reply`), and a pass traced to nothing it lands is left owed - the one row its refusal then names.
#[test]
fn the_landing_s_write_takes_its_own_pass_and_leaves_an_untraced_one_owed() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    use super::super::super::inproc::{Inproc as _, Real};
    let fx = fx("parity-ledger-real");
    let root = fx.root.clone();
    let line = |agent: &str, check: &str, subject: &str| {
        format!("{{\"date\": \"2026-11-27\", \"check\": \"{check}\", \"subject\": \"{subject}\", \"agent\": \"{agent}\", \"segment\": 0, \"wall\": \"5 s\", \"tokens\": \"1k in (0k cached) / 0.5k out\"}}\n")
    };
    let own = line(
        "m1",
        "quote-check",
        "449 T1 quote-check of the landing's own page",
    );
    let other = line("o1", "glyph-check", "the well glyph of pool/a.svg");
    let start = "{\"feature\": \"449-x\", \"task\": \"T1\", \"utc\": \"2026-11-27T01:00:00Z\"}\n";
    put(&root, ".git/task-starts.jsonl", start);
    let heading = l7r_records::ledger::MEASURED_HEADING;
    put(
        &root,
        ".tooling/logs/review-ledger.md",
        &format!("{heading}\n\n"),
    );
    put(&root, "passes.jsonl", &[own, other].concat());
    let (log, ledger) = (
        root.join("passes.jsonl"),
        root.join(".tooling/logs/review-ledger.md"),
    );
    let (log, ledger) = (log.to_string_lossy(), ledger.to_string_lossy());
    let none = root.join("no-transcripts");
    let none = none.to_string_lossy();
    let ask = |head: &[&str]| {
        let mut words: Vec<String> = head.iter().map(|s| (*s).to_owned()).collect();
        let tail = [
            "--log",
            &log,
            "--transcripts",
            &none,
            "--ledger",
            &ledger,
            "--landing",
            "449-x",
            "--tasks",
            "T1",
        ];
        words.extend(tail.map(str::to_owned));
        Real::default().ledger(&words, &root)
    };
    let wrote = ask(&["--write", "specs/open/features/449-x/"]);
    has(
        &wrote.stdout,
        "ledger-owed: 1 row(s) written for feature 449",
    );
    let rows = std::fs::read_to_string(root.join(".tooling/logs/review-ledger.md")).unwrap();
    has(&rows, "| quote-check |");
    has(&rows, "see reply");
    let left = ask(&["--refuse"]);
    assert_eq!(left.code, 1);
    has(&left.stderr, "| glyph-check |");
    assert!(!left.stderr.contains("| quote-check |"), "{}", left.stderr);
}

// The plan of two decided task sections, its review recorded whole and CLEAR (`record`'s own digest of every block).
fn reviewed_plan(fx: &Fx) {
    let d = fx.root.join("specs/open/features/449-x");
    let plan = "# Plan\n\nThe fixture's plan.\n\n## T1 one\n\n- one decided\n\n## T2 two\n\n- two decided\n";
    plan_files(&d, plan);
    let sha = l7r_base::sha256::hex(whole_plan(&d).as_bytes());
    let review = format!("{{\"plan_sha256\": \"{sha}\", \"decisions\": []}}");
    put(&fx.root, "review-in.json", &review);
    let src = fx
        .root
        .join("review-in.json")
        .to_string_lossy()
        .into_owned();
    let words = ["record", "449", &src, "--as", "spec-fidelity"].map(str::to_owned);
    let recorded = l7r_gate_plan::plan::cli(&words, &fx.root);
    has(&recorded.stdout, "CLEAR recorded");
    std::fs::remove_file(fx.root.join("review-in.json")).unwrap();
    fx.in_delta(
        "specs/open/features/449-x/reviewed.md",
        "the plan is reviewed\n",
    );
}

// A batch landing of two tasks, the second's section changed since its review, is refused in the first pass, naming `make
// plan-delta`: each task's tick check asks its own section (`held_for`), so the second is asked as the push will ask it. The
// first task, its section unchanged, is not refused.
#[test]
fn a_batch_landing_whose_second_task_s_block_changed_since_its_review_is_refused_in_the_first_pass()
{
    let fx = fx("parity-plan-batch");
    // the feature's report, so the batch's tick of its last open boxes is not refused for the closing check
    fx.in_delta("specs/open/features/449-x/report.md", "# r\n");
    reviewed_plan(&fx);
    assert_eq!(first_pass(&fx, &["T1", "T2"]), Vec::<String>::new());
    let d = fx.root.join("specs/open/features/449-x");
    let changed = whole_plan(&d).replace("- two decided", "- two decided again, another way");
    plan_files(&d, changed);
    fx.in_delta(
        "specs/open/features/449-x/changed.md",
        "the second's section is changed\n",
    );
    let stops = first_pass(&fx, &["T1", "T2"]);
    assert_eq!(stops.len(), 1, "{stops:?}");
    assert!(stops[0].starts_with("T2: "), "{stops:?}");
    has(&stops[0], "block(s) of plan.md changed since their review");
    has(&stops[0], "make plan-delta F=");
    has(&stops[0], "## T2 two");
}
