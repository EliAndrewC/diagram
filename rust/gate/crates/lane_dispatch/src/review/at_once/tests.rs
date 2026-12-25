// A coordinator's kept filing at `staged`, its box and plan stub, is committed alone on the tree's HEAD, beside another writer's
// uncommitted draft of the same plan.md, and filed onto `staging` by `land --file-staged` with `COMMITTED=1`. Filed later, the
// box would reach `staging` first and its stub only after its builder's section, beside it.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_task_tree::told::repo;

use crate::dispatch::stand::{self, Stand};
use l7r_gate_core::Reply;
use l7r_gate_task_add::task_add::wrote::Wrote;

const STUB: &str = "\n### T09 (<why: the finding>)\n\nits stub\n";

// A repository holding feature 461's tasks.md and plan.md, committed; a draft line of another writer appended to plan.md,
// uncommitted; then the filing's box and stub written, and what it wrote. A stand-in gate binary exiting `code` beside it.
fn world(tag: &str, code: i32) -> (Stand, Wrote, PathBuf) {
    let dir = stand::over(repo(tag));
    put(
        &dir,
        "specs/461-x/tasks.md",
        "- [ ] T01 a\n- [ ] GM review\n",
    );
    put(&dir, "specs/461-x/plan.md", "## T01 a\n");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "the feature"]);
    put(
        &dir,
        "specs/461-x/plan.md",
        "## T01 a\n\na draft of the session's\n",
    );
    let (tasks, plan) = (
        dir.join("specs/461-x/tasks.md"),
        dir.join("specs/461-x/plan.md"),
    );
    let boxed = "- [ ] T09 a finding\n".to_owned();
    put(
        &dir,
        "specs/461-x/tasks.md",
        &format!("- [ ] T01 a\n{boxed}- [ ] GM review\n"),
    );
    put(
        &dir,
        "specs/461-x/plan.md",
        &format!("## T01 a\n\na draft of the session's\n{STUB}"),
    );
    let wrote = Wrote {
        inserted: vec![(tasks, boxed), (plan, STUB.to_owned())],
        moved: Vec::new(),
    };
    let gate = dir.join("gate.sh");
    let log = dir.join("gate.log");
    stand::script(
        &gate,
        &format!("#!/bin/sh\necho \"$* COMMITTED=$COMMITTED MSG=$MSG\" >> {}\necho 'file-staged: the stand-in filed it'\nexit {code}\n", log.display()),
    );
    (dir, wrote, gate)
}

fn kept() -> Reply {
    Reply {
        stdout: "task-add: T09 filed in specs/461-x/tasks.md\n".to_owned(),
        stderr: String::new(),
        code: 0,
    }
}

fn shown(dir: &Path, rel: &str) -> String {
    git(dir, &["show", &format!("HEAD:{rel}")])
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
#[test]
fn a_coordinator_s_filing_is_committed_alone_beside_a_draft_and_filed_at_once() {
    let (dir, wrote, gate) = world("at-once", 0);
    let said = super::filed(&dir, (kept(), wrote), true, &gate);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&dir, &["log", "-1", "--format=%s"]),
        "T09 filed from the coordinator's tree with its plan stub, onto staging at once (477 T542)"
    );
    let plan = shown(&dir, "specs/461-x/plan.md");
    assert!(plan.contains("### T09 (<why: the finding>)"), "{plan}");
    assert!(!plan.contains("a draft"), "the draft was committed: {plan}");
    assert!(shown(&dir, "specs/461-x/tasks.md").contains("- [ ] T09 a finding\n"));
    // the draft stays in the tree, uncommitted
    let left = git(&dir, &["diff", "HEAD", "--", "specs/461-x/plan.md"]);
    assert!(left.contains("+a draft of the session's"), "{left}");
    let ran = std::fs::read_to_string(dir.join("gate.log")).unwrap();
    assert_eq!(ran.trim_end(), "land --file-staged COMMITTED=1 MSG=");
    assert!(
        said.stdout
            .contains("committed alone on the coordinator's tree's HEAD"),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout.contains("file-staged: the stand-in filed it"),
        "{}",
        said.stdout
    );
}

// A task's own file, no line of it on HEAD yet, is committed whole and alone.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
#[test]
fn a_task_s_own_file_is_committed_alone_and_filed_at_once() {
    let (dir, _, gate) = world("at-once-own-file", 0);
    let (rel, text) = (
        "specs/open/standalone-tasks/S1.md",
        "---\nid: S1\n---\n\ntext\n",
    );
    put(&dir, rel, text);
    let mut wrote = Wrote::default();
    wrote.moved.push(l7r_gate_task_add::task_add::wrote::Moved {
        path: dir.join(rel),
        before: None,
        after: Some(text.to_owned()),
    });
    let reply = Reply {
        stdout: format!("task-add: S1 filed in {rel}\n"),
        ..kept()
    };
    let said = super::filed(&dir, (reply, wrote), true, &gate);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(shown(&dir, rel).trim_end(), text.trim_end());
    let files = git(&dir, &["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(files.trim(), rel);
    assert!(git(&dir, &["log", "-1", "--format=%s"]).starts_with("S1 filed from "));
}

// Off `staged` (or out of the coordinator's tree), a refused filing, and a kept one that wrote nothing: as they stand, nothing
// committed or run.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
#[test]
fn a_filing_off_staged_refused_or_writing_nothing_is_left_as_it_stands() {
    let (dir, wrote, gate) = world("at-once-off", 0);
    let head = git(&dir, &["rev-parse", "HEAD"]);
    let said = super::filed(&dir, (kept(), wrote), false, &gate);
    assert_eq!(said, kept());
    let refused = || Reply { code: 2, ..kept() };
    assert_eq!(
        super::filed(&dir, (refused(), Wrote::default()), true, &gate),
        refused()
    );
    assert_eq!(
        super::filed(&dir, (kept(), Wrote::default()), true, &gate),
        kept()
    );
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), head);
    assert!(!dir.join("gate.log").exists());
}

// A text no longer in its file commits nothing and names `make file-staged`; a door that refuses, or a gate that cannot start,
// names `make file-staged COMMITTED=1`.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
#[test]
fn a_commit_or_a_filing_that_fails_says_the_command_that_does_it() {
    let (dir, mut wrote, gate) = world("at-once-gone", 0);
    wrote.inserted[0].1 = "- [ ] T10 not written\n".to_owned();
    let said = super::filed(&dir, (kept(), wrote), true, &gate);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr.contains("T09 is written but NOT committed (")
            && said
                .stderr
                .contains("make file-staged MSG=\"T09 filed from"),
        "{}",
        said.stderr
    );
    let (dir, wrote, gate) = world("at-once-door", 1);
    let said = super::filed(&dir, (kept(), wrote), true, &gate);
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("file-staged: the stand-in filed it\ntask-add: T09 is committed but NOT filed onto staging - run in "), "{}", said.stderr);
    assert!(
        said.stderr
            .contains(": make file-staged COMMITTED=1 (477 T542)"),
        "{}",
        said.stderr
    );
    let (dir, wrote, _) = world("at-once-nogate", 0);
    let said = super::filed(&dir, (kept(), wrote), true, &dir.join("no-such-gate"));
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("could not run"), "{}", said.stderr);
}

// A filing that stops on another commit of the tree and files the task's own alone, dropping its ref, is the task filed (526 T37).
// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
#[test]
fn a_task_filed_alone_past_another_commit_s_stop_is_filed() {
    use std::os::unix::process::ExitStatusExt;
    let ran = std::process::Output {
        status: std::process::ExitStatus::from_raw(256),
        stdout: b"filed alone\n".to_vec(),
        stderr: b"STOPPED on another commit\n".to_vec(),
    };
    let at = Path::new("/none");
    let said = super::answered(kept(), Ok(ran), true, ("T09", at, at));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("filed alone"), "{}", said.stdout);
    assert!(said.stderr.contains("STOPPED on another commit"));
}

// The command's own entry: a filing refused (no feature named) comes back as the task crate says it.
#[test]
fn the_entry_answers_a_refused_filing_as_it_stands() {
    let dir = stand::over(repo("at-once-entry"));
    let said = super::task_add(&[], &dir);
    assert_eq!(said.code, 2, "{}", said.stdout);
}

// A filing whose only write is a record changed whole, its reply naming no id: the record is committed alone, its subject "a task".
// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
#[test]
fn an_archive_move_alone_is_committed_and_a_reply_naming_no_id_says_a_task() {
    let (dir, _, gate) = world("at-once-moved", 0);
    let done = dir.join("specs/461-x/tasks-done.md");
    put(&dir, "specs/461-x/tasks-done.md", "- [x] T00 archived\n");
    let wrote = Wrote {
        inserted: Vec::new(),
        moved: vec![l7r_gate_task_add::task_add::wrote::Moved {
            path: done,
            before: None,
            after: Some("- [x] T00 archived\n".to_owned()),
        }],
    };
    let reply = Reply {
        stdout: String::new(),
        ..kept()
    };
    let said = super::filed(&dir, (reply, wrote), true, &gate);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&dir, &["log", "-1", "--format=%s"]),
        "a task filed from the coordinator's tree with its plan stub, onto staging at once (477 T542)"
    );
    assert_eq!(
        shown(&dir, "specs/461-x/tasks-done.md"),
        "- [x] T00 archived"
    );
}

// Where a step of the filing staged plan.md before the stub went in (here a roll-over, `write_room`), the index is left at the commit
// the filing made. Left at the rolled text without the stub, it would hold the next `make file-staged` as unfinished work.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
#[test]
fn a_filing_whose_roll_over_staged_the_plan_leaves_the_index_at_its_commit() {
    let dir = stand::over(repo("at-once-rolled"));
    put(
        &dir,
        "specs/461-x/tasks.md",
        "- [ ] T01 a\n- [ ] GM review\n",
    );
    put(&dir, "specs/461-x/plan.md", "## T01 a\n\nits long body\n");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "the feature"]);
    let plan = dir.join("specs/461-x/plan.md");
    // the roll-over: plan.md's body moved into a part, both staged as `write_room` stages them
    put(
        &dir,
        "specs/461-x/plan/01-t01.md",
        "## T01 a\n\nits long body\n",
    );
    put(&dir, "specs/461-x/plan.md", "## T01 a (rolled over)\n");
    git(
        &dir,
        &["add", "-A", "--", "specs/461-x/plan.md", "specs/461-x/plan"],
    );
    put(
        &dir,
        "specs/461-x/plan.md",
        &format!("## T01 a (rolled over)\n{STUB}"),
    );
    let boxed = "- [ ] T09 a finding\n".to_owned();
    put(
        &dir,
        "specs/461-x/tasks.md",
        &format!("- [ ] T01 a\n{boxed}- [ ] GM review\n"),
    );
    let moved =
        |path: &str, before: Option<&str>, after: &str| l7r_gate_task_add::task_add::wrote::Moved {
            path: dir.join(path),
            before: before.map(str::to_owned),
            after: Some(after.to_owned()),
        };
    let wrote = Wrote {
        inserted: vec![
            (dir.join("specs/461-x/tasks.md"), boxed),
            (plan, STUB.to_owned()),
        ],
        moved: vec![
            moved(
                "specs/461-x/plan.md",
                Some("## T01 a\n\nits long body\n"),
                "## T01 a (rolled over)\n",
            ),
            moved(
                "specs/461-x/plan/01-t01.md",
                None,
                "## T01 a\n\nits long body\n",
            ),
        ],
    };
    let gate = dir.join("gate.sh");
    stand::script(&gate, "#!/bin/sh\nexit 0\n");
    let said = super::filed(&dir, (kept(), wrote), true, &gate);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(shown(&dir, "specs/461-x/plan.md").contains("### T09"));
    assert_eq!(git(&dir, &["diff", "--cached", "--name-only"]), "");
    assert_eq!(git(&dir, &["status", "--porcelain", "--", "specs"]), "");
}

// A paperwork dispatch's filing is committed and filed the same, its subject naming the tree it came from.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
#[test]
fn a_paperwork_tree_s_filing_names_its_tree() {
    let (dir, wrote, gate) = world("at-once-paperwork", 0);
    l7r_gate_task_base::paperwork_tree::mark(&dir, "close-out-490-T02", "t").unwrap();
    let said = super::filed(&dir, (kept(), wrote), true, &gate);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&dir, &["log", "-1", "--format=%s"]),
        "T09 filed from a paperwork tree with its plan stub, onto staging at once (477 T542)"
    );
    assert!(
        said.stdout
            .contains("committed alone on a paperwork tree's HEAD"),
        "{}",
        said.stdout
    );
}

// A note put into an open task is committed as a filing is, its commit's subject naming the task it went into.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once.
#[test]
fn a_note_s_commit_names_the_task_it_went_into() {
    let (dir, wrote, gate) = world("at-once-note", 0);
    let reply = Reply {
        stdout: "task-add: folded into S7 - a note in its file specs/open/standalone-tasks/S7.md\n"
            .to_owned(),
        ..kept()
    };
    let said = super::filed(&dir, (reply, wrote), true, &gate);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let subject = git(&dir, &["log", "-1", "--format=%s"]);
    assert!(subject.starts_with("a note in S7 filed from"), "{subject}");
}
