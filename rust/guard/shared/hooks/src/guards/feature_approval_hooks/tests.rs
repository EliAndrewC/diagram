// The decider over a tree on disk and a fixture transcript. `tests/hooks/test-feature-approval-hooks.sh` tests the hook as a
// session runs it.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::json;

use super::{decide, form_problem, is_new, judge, judge_staging, problem, standing, why};
use crate::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::testkit::launcher as launcher_says;

mod unreached;

const QUOTE: &str = "please file the widget cache";

// The repository is held in memory: no process is started, and the guard's own questions to git are answered from it.
fn git(dir: &str, args: &[&str]) {
    assert!(karo_os::testkit::git::run(dir, args).ok(), "git {args:?}");
}

fn spec(root: &str, feature: &str, text: &str) {
    let d = format!("{root}/specs/open/features/{feature}");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(format!("{d}/spec.md"), text).unwrap();
}

fn line(words: &str) -> String {
    format!("# x\n\n**Approved**: the GM, 2026-11-08, \"{words}\"\n")
}

// A repository holding feature 376 and 377, and a transcript of what the GM typed.
fn repo(tag: &str) -> (karo_os::tempdir::TempDir, String, String) {
    repo_with(tag, &[])
}

// `repo` with more specs in its first commit and `origin/main` at it. One commit rather than two for a push test's base keeps
// each test under the tenth of a second a unit test may take.
fn based(tag: &str, specs: &[(&str, &str)]) -> (karo_os::tempdir::TempDir, String, String) {
    let made = repo_with(tag, specs);
    git(&made.1, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    made
}

fn repo_with(tag: &str, specs: &[(&str, &str)]) -> (karo_os::tempdir::TempDir, String, String) {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-approval-{tag}"));
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    git(&at, &["init", "-q", "-b", "main"]);
    spec(&at, "376-older", "# 376\n");
    spec(&at, "377-held", "# 377\n");
    for (feature, text) in specs {
        spec(&at, feature, text);
    }
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "one"]);
    let transcript = format!("{at}/.git/t.jsonl");
    let typed = json!({"type": "user", "origin": {"kind": "human"}, "promptSource": "typed", "message": {"content": format!("Yes, {QUOTE} now")}});
    std::fs::write(&transcript, typed.to_string()).unwrap();
    (d, at, transcript)
}

fn run(cmd: &str, at: &str, transcript: &str) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "transcript_path": transcript, "tool_input": {"command": cmd}}),
    };
    judge(&e, &Session::from_input(&e.input), at)
}

fn commit(at: &str, message: &str) {
    git(at, &["add", "."]);
    git(at, &["commit", "-q", "-m", message]);
}

// The feature directory `from` moved to `to` in the tree and the index, as `git mv` leaves it.
fn moved(at: &str, from: &str, to: &str) {
    let to = Path::new(at).join(to);
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::rename(Path::new(at).join(from), to).unwrap();
    git(at, &["add", "."]);
}

fn run_push(at: &str, transcript: &str) -> Vec<Answer> {
    run("scripts/sync-with-main.sh done", at, transcript)
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
#[test]
fn an_approval_needs_its_line_three_words_and_the_gms_own_message() {
    let said = [format!("yes, {QUOTE} now")];
    assert_eq!(problem("# no line\n", &said), "no-line");
    assert_eq!(problem(&line("ok go"), &said), "short");
    assert_eq!(
        problem(&line("something he never wrote"), &said),
        "not-found"
    );
    assert_eq!(problem(&line(QUOTE), &said), "");
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.overflow_line.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.hidden_task.
#[test]
fn every_reason_has_its_words() {
    for (kind, words) in [
        ("no-line", "no approval line"),
        ("short", "under three words"),
        ("not-found", "in no message"),
        ("reopened", "closed before"),
        ("reopened-not-found", "reopened and left open"),
        ("hidden-open", "an unticked task added"),
        (
            "hidden-open-not-found",
            "a task added under a closed status",
        ),
        ("other-kind", "other-kind"),
    ] {
        assert!(why(kind, "p").contains(words), "{kind}");
    }
    // a feature closed only because its one open box was the GM review is not the pusher's to close again
    for kind in ["reopened-gm-box", "reopened-gm-box-unasked"] {
        let said = why(kind, "p");
        assert!(said.contains("the GM's to tick") && !said.contains("finish"));
    }
    // an unasked close check is kept in the kind for the guard log, not said
    assert_eq!(
        why("reopened-gm-box-unasked", "p"),
        why("reopened-gm-box", "p")
    );
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
#[test]
fn a_new_feature_is_refused_without_an_approval() {
    let (_dir, at, tr) = repo("new");
    spec(&at, "380-widget", "# 380\n");
    let got = run("git add specs/open/features/380-widget/spec.md", &at, &tr);
    assert!(
        refused(
            &got,
            "specs/open/features/380-widget/spec.md: no approval line"
        ) && refused(&got, "There is no escape variable")
    );
    assert!(refused(&got, "This command itself touches a spec.md"));
    spec(&at, "380-widget", &line("something he never wrote"));
    let not_found = run("git add -A", &at, &tr);
    assert!(
        refused(&not_found, "in no message the GM wrote") && refused(&not_found, "standing words")
    );
    spec(&at, "380-widget", &line(QUOTE));
    assert!(run("git add -A", &at, &tr).is_empty());
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
#[test]
fn only_a_new_feature_at_or_above_the_first_number_is_judged() {
    let (_dir, at, tr) = repo("old");
    spec(&at, "370-older", "# 370\n");
    assert!(run("git add -A", &at, &tr).is_empty());
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "two"]);
    spec(&at, "377-held", "# changed\n");
    assert!(run("git add -A", &at, &tr).is_empty());
    assert!(run("ls", &at, &tr).is_empty());
    let none = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash"}),
    };
    assert!(decide(&none, &Session::from_input(&none.input)).is_empty());
    let no_cmd = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "note": "git add"}),
    };
    assert!(decide(&no_cmd, &Session::from_input(&no_cmd.input)).is_empty());
}

// A commit or push that stages no new feature never reads the transcript, which takes seconds on a long session's. A new spec
// still reads it.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
#[test]
fn a_commit_staging_no_new_feature_reads_no_transcript() {
    let (_dir, at, tr) = based("lazy", &[]);
    let judged = |cmd: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "transcript_path": tr, "tool_input": {"command": cmd}}),
        };
        let session = Session::from_input(&e.input);
        let got = judge(&e, &session, &at);
        (got, session.reads.get())
    };
    assert_eq!(judged("git -C . commit -q -m x").1, 0);
    assert_eq!(judged("scripts/sync-with-main.sh done").1, 0);
    spec(&at, "380-widget", &line(QUOTE));
    let (got, reads) = judged("git add -A");
    assert!(got.is_empty() && reads == 1);
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
#[test]
fn a_commit_is_read_from_the_index_unless_it_takes_the_tree() {
    let (_dir, at, _) = repo("index");
    spec(&at, "381-index", &line(QUOTE));
    git(&at, &["add", "."]);
    std::fs::write(
        format!("{at}/specs/open/features/381-index/spec.md"),
        "# no line now\n",
    )
    .unwrap();
    let said = [format!("yes, {QUOTE}")];
    let asked = || &said[..];
    assert!(judge_staging("git commit -m x", &at, asked).is_empty());
    assert_eq!(
        judge_staging("git commit -a -m x", &at, asked)[0].0,
        "no-line"
    );
    assert!(judge_staging("git commit -m x", "/no/such/dir", asked).is_empty());
}

// A commit naming paths takes their copies on disk, whatever is staged, so a line dropped after the staging is seen.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
#[test]
fn a_commit_naming_paths_is_read_from_the_disk() {
    let (_dir, at, _) = repo("named");
    let on_disk = |text: &str| spec(&at, "381-named", text);
    on_disk(&line(QUOTE));
    git(&at, &["add", "."]);
    on_disk("# no line now\n");
    let said = [format!("yes, {QUOTE}")];
    let kinds = |cmd: &str| -> Vec<String> {
        let bad = judge_staging(cmd, &at, || &said[..]);
        bad.into_iter().map(|(kind, _)| kind).collect()
    };
    for named in [
        "git commit -m x -- specs/open/features/381-named/",
        "git commit -m x specs/open/features/381-named/spec.md",
        "git commit -i -m x -- specs/open/features/381-named/spec.md",
        // the staged copy is committed, then the one on disk staged
        "git commit -m x && git add specs",
    ] {
        assert_eq!(kinds(named), ["no-line"], "{named}");
    }
    assert!(kinds("git commit -m 'x -- specs/open/features/381-named/'").is_empty());
    // the other way round: the bad copy is the staged one
    git(&at, &["add", "."]);
    on_disk(&line(QUOTE));
    assert_eq!(kinds("git commit -m x"), ["no-line"]);
    assert_eq!(kinds("git commit -m x && git add specs"), ["no-line"]);
    assert!(kinds("git commit -m x -- specs/open/features/381-named/").is_empty());
    assert!(kinds("git add specs && git commit -m x").is_empty());
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
#[test]
fn a_rename_a_renumber_and_a_copy() {
    let (_dir, at, _) = repo("rename");
    assert!(!is_new(&at, "specs/open/features/377-held/spec.md", "held"));
    assert!(is_new(&at, "specs/open/features/390-new/spec.md", "new"));
    assert!(is_new(&at, "specs/open/features/391-held/spec.md", "held"));
    git(
        &at,
        &[
            "rm",
            "-q",
            "--cached",
            "specs/open/features/377-held/spec.md",
        ],
    );
    assert!(!is_new(&at, "specs/open/features/393-held/spec.md", "held"));
    git(&at, &["add", "specs/open/features/377-held/spec.md"]);
    std::fs::rename(
        format!("{at}/specs/open/features/377-held"),
        format!("{at}/specs/open/features/392-held"),
    )
    .unwrap();
    assert!(!is_new(&at, "specs/open/features/392-held/spec.md", "held"));
    git(&at, &["add", "-A"]);
    assert!(!is_new(&at, "specs/open/features/392-held/spec.md", "held"));
}

// Catches the commit of a moved feature refused as a new one when it is run from another repository: the spec's old directory is gone, and
// the session's own repository holds no such spec. One truly new there is still asked for its approval.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
#[test]
fn a_moved_feature_committed_from_another_repository_is_not_new() {
    let (_dir, at, _) = repo("moved-there");
    let (_other, here, _) = repo("moved-here");
    git(
        &here,
        &[
            "mv",
            "specs/open/features/377-held",
            "specs/open/features/300-other",
        ],
    );
    git(&here, &["commit", "-q", "-m", "none of that name"]);
    moved(
        &at,
        "specs/open/features/377-held",
        "specs/open/features/377-held",
    );
    // too little left alike for git to call it a rename
    let to = format!("{at}/specs/open/features/377-held/spec.md");
    std::fs::write(to, "another text of the same feature\n").unwrap();
    git(&at, &["add", "-A"]);
    let cmd = format!("cd {at} && git commit -m x");
    let none: [String; 0] = [];
    assert_eq!(judge_staging(&cmd, &here, || &none[..]), []);
    spec(&at, "390-new", "# new\n");
    git(&at, &["add", "-A"]);
    let new = judge_staging(&cmd, &here, || &none[..]);
    assert_eq!(new.len(), 1);
    assert!(new[0].1.contains("390-new"));
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.asked_is_approved.
#[test]
fn an_issue_filed_for_the_gm_is_approved_by_his_standing_words() {
    let std = "you should treat features that I have asked to be filed as automatic approval";
    let req = "# Request: EliAndrewC/karo#7\n\n**[gm-assistant]** the body\n";
    assert!(standing(&line(std), req));
    // the heading quoted further down files nothing
    let later = format!("# Request: my own idea\n\nLike this one:\n\n{req}");
    assert!(!standing(&line(std), &later));
    assert!(
        !standing(&line(std), "# Request: other\n**[gm-assistant]**")
            && !standing(&line("other words here"), req)
    );
    let (_dir, at, tr) = repo("standing");
    spec(&at, "382-issue", &line(std));
    std::fs::write(
        format!("{at}/specs/open/features/382-issue/request.md"),
        req,
    )
    .unwrap();
    assert!(run("git add -A", &at, &tr).is_empty());
}

const OVERFLOW: &str = "# x\n\n**Approved**: overflow of 477 (the GM, 2026-12-18)\n";

// `repo` with a feature 477 of `n` tasks, half of them archived, its spec `spec_477`.
fn overflowed(tag: &str, n: usize, spec_477: &str) -> (karo_os::tempdir::TempDir, String, String) {
    let made = repo_with(tag, &[("477-long", spec_477)]);
    let boxes = |from: usize, to: usize| -> String {
        (from..=to).fold(String::new(), |mut folded, i| {
            let _ = writeln!(folded, "- [x] T{i:02} x");
            folded
        })
    };
    let d = format!("{}/specs/open/features/477-long", made.1);
    karo_os::testkit::tasks::put(std::path::Path::new(&d), boxes(n / 2 + 1, n));
    std::fs::write(format!("{d}/tasks-done.md"), boxes(1, n / 2)).unwrap();
    made
}

fn mapped(at: &str, line: &str) {
    std::fs::write(format!("{at}/specs/task-map.tsv"), line).unwrap();
}

// The successor that `make task-move` claimed is committed on its overflow line, the transcript never read.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.overflow_line.
#[test]
fn a_successor_the_move_claimed_needs_no_words_of_the_gm() {
    let (_dir, at, tr) = overflowed("moved", 99, "# 477\n");
    mapped(&at, "477 T9\t492 T01\t2026-12-18\n");
    spec(&at, "492-long-3", OVERFLOW);
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "transcript_path": tr, "tool_input": {"command": "git add -A"}}),
    };
    let session = Session::from_input(&e.input);
    assert!(judge(&e, &session, &at).is_empty());
    assert_eq!(session.reads.get(), 0);
    // a plain commit reads the map and the spec from the index
    git(&at, &["add", "specs/open/features/492-long-3"]);
    assert!(refused(
        &run("git commit -m x", &at, &tr),
        "is no successor"
    ));
    git(&at, &["add", "-A"]);
    assert!(run("git commit -m x", &at, &tr).is_empty());
    // the map names 492 alone: a number beside it, or the line naming another feature, is no successor
    git(&at, &["commit", "-q", "-m", "two"]);
    spec(&at, "493-long-4", OVERFLOW);
    assert!(refused(
        &run("git add -A", &at, &tr),
        "specs/open/features/493-long-4/spec.md: is no successor"
    ));
    spec(&at, "493-long-4", &OVERFLOW.replace("477", "377"));
    assert!(refused(&run("git add -A", &at, &tr), "is no successor"));
}

// A successor claimed at the cap, which its predecessor's **Successors**: line names, is committed on its overflow line too.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.overflow_line.
#[test]
fn a_successor_claimed_at_the_task_cap_needs_no_words_of_the_gm() {
    let (_dir, at, tr) = overflowed("cap", 98, "# 477\n\n**Successors**: 489, 492\n");
    spec(&at, "492-long-3", OVERFLOW);
    assert!(refused(
        &run("git add -A", &at, &tr),
        "holds fewer than 99 tasks"
    ));
    // the 99th id handed out to another tree, which the cap counts too
    std::fs::write(
        format!("{at}/.git/task-ids.txt"),
        "477-long T99\n490-other T5\nbad\n",
    )
    .unwrap();
    assert!(run("git add -A", &at, &tr).is_empty());
    // a feature claimed any other way still needs the GM's words, and they still approve one
    spec(&at, "492-long-3", "# x\n");
    assert!(refused(
        &run("git add -A", &at, &tr),
        "**Approved**: overflow of <predecessor's number> (the GM, 2026-12-18)"
    ));
    std::fs::remove_dir_all(format!("{at}/specs/open/features/492-long-3")).unwrap();
    for feature in ["477", "999"] {
        spec(&at, "499-new", &OVERFLOW.replace("477", feature));
        assert!(refused(&run("git add -A", &at, &tr), "is no successor"));
    }
    spec(&at, "499-new", &format!("{}{OVERFLOW}", line(QUOTE)));
    assert!(run("git add -A", &at, &tr).is_empty());
}

// The push's and the lint's reading: the line's form alone, and only as printed.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.overflow_line.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.form_at_push.
#[test]
fn the_overflow_line_is_well_formed_only_as_printed() {
    assert_eq!(form_problem(OVERFLOW), "");
    for bad in [
        "**Approved**: overflow of 477\n",
        "**Approved**: overflow of a long feature (the GM, 2026-12-18)\n",
        "see **Approved**: overflow of 477 (the GM, 2026-12-18)\n",
    ] {
        assert_eq!(form_problem(bad), "no-line", "{bad}");
    }
}

const CLOSED: (&str, &str) = (
    "300-closed",
    "# 300\n\n**Status**: Done 2026-10-01 - measured\n",
);
const OPEN: (&str, &str) = ("301-open", "# 301\n\n**Status**: Filed\n");

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.hidden_task.
#[test]
fn a_feature_landed_open_or_with_a_hidden_task_is_refused_at_a_push() {
    let (_dir, at, tr) = based("push", &[CLOSED, OPEN]);
    assert!(run_push(&at, &tr).is_empty());
    spec(
        &at,
        "300-closed",
        "# 300\n\n**Status**: Filed - more work\n",
    );
    spec(&at, "301-open", "# 301\n\n**Status**: Filed - edited\n");
    commit(&at, "reopen");
    let got = run_push(&at, &tr);
    assert!(
        refused(&got, "open/features/300-closed/spec.md: closed before")
            && refused(&got, "Reopening a feature")
            && !refused(&got, "301-open")
    );
}

// The approval of a reopening: words the GM never wrote are refused, his own pass. It is apart from
// `a_feature_landed_open_or_with_a_hidden_task_is_refused_at_a_push` so that each test stays under the tenth of a second a unit
// test may take.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_reopened_feature_needs_the_gm_s_own_words_at_a_push() {
    let (_dir, at, tr) = based("push-words", &[CLOSED, OPEN]);
    spec(
        &at,
        "300-closed",
        &format!("**Status**: Filed\n{}", line("words he never wrote")),
    );
    commit(&at, "foreign");
    assert!(refused(&run_push(&at, &tr), "reopened and left open"));
    spec(
        &at,
        "300-closed",
        &format!("**Status**: Filed\n{}", line(QUOTE)),
    );
    commit(&at, "approved");
    assert!(run_push(&at, &tr).is_empty());
}

const SUPERSEDED: (&str, &str) = ("300-closed", "**Status:** Superseded by 400\n");

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.hidden_task.
#[test]
fn a_task_hidden_under_a_closed_status_and_the_gm_review_box() {
    let (_dir, at, tr) = based("hidden", &[SUPERSEDED]);
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/300-closed")),
        "- [ ] T05 hidden\n",
    );
    commit(&at, "hide");
    let got = run_push(&at, &tr);
    assert!(
        refused(&got, "an unticked task added")
            && refused(&got, "If you will do the task now, do it, tick it")
    );
    spec(
        &at,
        "300-closed",
        &format!("**Status**: Withdrawn\n{}", line("words he never wrote")),
    );
    commit(&at, "foreign");
    assert!(refused(
        &run_push(&at, &tr),
        "a task added under a closed status"
    ));
}

// The one unticked box that a closed feature may carry is its review by the GM. It is apart from
// `a_task_hidden_under_a_closed_status_and_the_gm_review_box` so that each test stays under the tenth of a second a unit test may
// take.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.hidden_task.
#[test]
fn the_gm_review_box_under_a_closed_status_passes_a_push() {
    let (_dir, at, tr) = based("box", &[SUPERSEDED]);
    std::fs::write(
        format!("{at}/specs/open/features/300-closed/tasks.md"),
        "- [ ] GM review (make gm-reviewed F=300)\n",
    )
    .unwrap();
    spec(&at, "300-closed", "**Status**: Done\n");
    commit(&at, "box");
    assert!(run_push(&at, &tr).is_empty());
}

// Catches the GM's box, given to a feature that has no task yet, read as its finished work: the first task filed after it would be refused
// as a feature reopened.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_first_task_beside_the_gms_box_reopens_nothing() {
    let (_dir, at, tr) = based("alone", &[]);
    spec(&at, "308-new", "**Status**: Filed\n");
    let feature = Path::new(&at).join("specs/open/features/308-new");
    let file = |name: &str, text: &str| std::fs::write(feature.join(name), text).unwrap();
    for (mark, row) in [(" ", "{\"row\": 1}\n"), ("x", "{\"reviewed\": 1}\n")] {
        let boxed = format!("- [{mark}] GM review (make gm-reviewed F=308)\n");
        karo_os::testkit::tasks::put(&feature, &boxed);
        file("gm-review.jsonl", row);
        git(&at, &["add", "."]);
        git(&at, &["commit", "-q", "-m", "a row"]);
        git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        assert_eq!(super::at_rev(&at, "HEAD", "308-new").unwrap().state, "open");
        karo_os::testkit::tasks::put(&feature, format!("- [ ] T01 a\n{boxed}"));
        commit(&at, "a task");
        assert!(run_push(&at, &tr).is_empty());
    }
}

// A push is read wherever the command runs the script, and a mention of it runs nothing.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn every_run_of_the_push_script_is_read_and_no_mention_of_it() {
    let (_dir, at, _) = based("runs", &[]);
    let read = |cmd: &str| super::push_repos(cmd, &at).len();
    for run in [
        "timeout 600 scripts/sync-with-main.sh push",
        "timeout -k 5 600 bash -x ./scripts/sync-with-main.sh done",
        "if true; then\n    scripts/sync-with-main.sh push 2>&1 | tee log\nfi",
        "A=1 nohup \"$PWD/scripts/sync-with-main.sh\" push &",
        "(cd specs && ../scripts/sync-with-main.sh push)",
        "bash -c 'scripts/sync-with-main.sh push'",
        "D=specs; cd $D; ../scripts/sync-with-main.sh done",
    ] {
        assert_eq!(read(run), 1, "{run}");
    }
    for mention in [
        "echo scripts/sync-with-main.sh push",
        "grep -n 'x; scripts/sync-with-main.sh push' notes",
        "# scripts/sync-with-main.sh push",
        "cat > notes <<'EOF'\nscripts/sync-with-main.sh push\nEOF",
        "scripts/sync-with-main.sh sync-in",
        "scripts/sync-with-main.sh",
        "make done",
        "cd /no/such && scripts/sync-with-main.sh push",
    ] {
        assert_eq!(read(mention), 0, "{mention}");
    }
}

// A run behind a wrapper is judged as a plain one is.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_push_behind_a_wrapper_is_refused_as_a_plain_one_is() {
    let (_dir, at, tr) = based("wrapped", &[CLOSED]);
    spec(&at, "300-closed", "**Status**: Filed - more work\n");
    commit(&at, "reopen");
    let push = "set -e\n  timeout 600 scripts/sync-with-main.sh push";
    assert!(refused(
        &run(push, &at, &tr),
        "open/features/300-closed/spec.md: closed before"
    ));
}

// A work task added to a feature closed by its ticks reopens it, though a row waits for the GM's review.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_task_added_beside_an_unreviewed_row_lands_the_feature_open() {
    let (_dir, at, tr) = repo("row-waits");
    spec(&at, "307-tasks", "**Status**: In progress\n");
    let feature = Path::new(&at).join("specs/open/features/307-tasks");
    let file = |name: &str, text: &str| std::fs::write(feature.join(name), text).unwrap();
    karo_os::testkit::tasks::put(&feature, "- [x] T01 a\n");
    file("gm-review.jsonl", "{\"row\": 1}\n");
    commit(&at, "base");
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    karo_os::testkit::tasks::put(&feature, "- [x] T01 a\n- [ ] T02 new\n");
    commit(&at, "a task");
    assert_eq!(
        super::at_rev(&at, "HEAD", "307-tasks").unwrap().state,
        "open"
    );
    assert!(refused(
        &run_push(&at, &tr),
        "open/features/307-tasks/spec.md: closed before"
    ));
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_feature_one_gm_box_from_done_stays_settled() {
    let (_dir, at, tr) = repo("pending");
    spec(&at, "305-pending", "**Status**: Filed\n");
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/305-pending")),
        "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=305)\n",
    );
    std::fs::write(
        format!("{at}/specs/open/features/305-pending/gm-review.jsonl"),
        "{\"row\": 1}\n{\"reviewed\": 1}\n\n",
    )
    .unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "base"]);
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/305-pending")),
        "- [x] T01 a\n- [ ] T02 b\n- [ ] GM review (make gm-reviewed F=305)\n",
    );
    commit(&at, "a task");
    // its one open box was the GM's, so the refusal says to take the task out again
    let got = run_push(&at, &tr);
    assert!(refused(&got, "the GM's to tick") && !refused(&got, "finish the work and close"));
    assert!(refused(
        &got,
        "open/features/305-pending/spec.md: closed before"
    ));
    assert_eq!(
        run(
            &format!("cd {at} && scripts/sync-with-main.sh push"),
            "/",
            &tr
        )
        .len(),
        1
    );
    git(&at, &["update-ref", "-d", "refs/remotes/origin/main"]);
    assert!(run_push(&at, &tr).is_empty());
    assert!(run("scripts/sync-with-main.sh done", "/no/such", &tr).is_empty());
    assert!(run("echo sync-with-main.sh", &at, &tr).is_empty());
}

// With the GM's box alone open, a feature reads pending while a row waits for him and closed once none does (none filed, or every
// row reviewed), so that his reviewing the last row reopens nothing.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_feature_whose_one_open_box_is_the_gm_review_closes_as_its_rows_are_reviewed() {
    let (_dir, at, tr) = repo("gm-box");
    launcher(&at); // its close check passes
    spec(&at, "305-pending", "**Status**: Filed\n");
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/305-pending")),
        "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=305) [lands-open]\n",
    );
    std::fs::write(
        format!("{at}/specs/open/features/305-pending/gm-review.jsonl"),
        "{\"row\": 1}\n",
    )
    .unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "base"]);
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(
        format!("{at}/specs/open/features/305-pending/gm-review.jsonl"),
        "{\"row\": 1, \"reviewed\": 1}\n",
    )
    .unwrap();
    commit(&at, "reviewed");
    let state = |rev: &str| super::at_rev(&at, rev, "305-pending").unwrap().state;
    assert_eq!(
        (state("origin/main"), state("HEAD")),
        ("done - GM review pending", "closed")
    );
    assert!(run_push(&at, &tr).is_empty());
    // no gm-review.jsonl at all
    std::fs::remove_file(format!(
        "{at}/specs/open/features/305-pending/gm-review.jsonl"
    ))
    .unwrap();
    commit(&at, "no rows");
    assert_eq!(state("HEAD"), "closed");
    assert!(run_push(&at, &tr).is_empty());
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_feature_closed_by_every_task_and_one_removed() {
    let (_dir, at, tr) = repo("gone");
    spec(&at, "306-gone", "**Status**: Done\n");
    spec(&at, "307-tasks", "**Status**: In progress\n");
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/307-tasks")),
        "- [x] T01 a\n",
    );
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "base"]);
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::remove_dir_all(format!("{at}/specs/open/features/306-gone")).unwrap();
    karo_os::testkit::tasks::put(
        std::path::Path::new(&format!("{at}/specs/open/features/307-tasks")),
        "- [x] T01 a\n- [ ] T02 new\n",
    );
    commit(&at, "gone");
    assert!(refused(
        &run_push(&at, &tr),
        "open/features/307-tasks/spec.md: closed before"
    ));
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.form_at_push.
#[test]
fn the_push_reads_the_form_of_the_approval_line() {
    assert_eq!(super::form_problem("no line here"), "no-line");
    assert_eq!(
        super::form_problem("**Approved**: the GM, 2026-10-10, \"Yes\"\n"),
        "short"
    );
    assert_eq!(
        super::form_problem("**Approved**: the GM, 2026-10-10, \"please file it then\"\n"),
        ""
    );
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_feature_whose_ticked_tasks_were_archived_reads_as_it_did() {
    // tasks-done.md is read beside tasks.md at the revision, so archiving closes nothing and reopens nothing
    let (_dir, at, _tr) = repo("archived");
    let d = format!("{at}/specs/open/features/376-older");
    karo_os::testkit::tasks::put(std::path::Path::new(&d), "- [x] T1 a\n- [ ] T2 b\n");
    commit(&at, "two tasks");
    let before = super::at_rev(&at, "HEAD", "376-older").unwrap();
    karo_os::testkit::tasks::put(std::path::Path::new(&d), "- [ ] T2 b\n");
    std::fs::write(format!("{d}/tasks-done.md"), "# h\n\n- [x] T1 a\n").unwrap();
    commit(&at, "archived");
    let after = super::at_rev(&at, "HEAD", "376-older").unwrap();
    assert_eq!((before.state, before.open), (after.state, after.open));
    karo_os::testkit::tasks::put(std::path::Path::new(&d), "# t\n");
    std::fs::write(format!("{d}/tasks-done.md"), "- [x] T1 a\n- [x] T2 b\n").unwrap();
    commit(&at, "all archived");
    assert_eq!(
        super::at_rev(&at, "HEAD", "376-older").unwrap().state,
        "closed"
    );
    // split into parts at the revision, it reads closed as it did in one file
    karo_records::features::archive::fold(std::path::Path::new(&d), true).unwrap();
    assert!(!std::path::Path::new(&format!("{d}/tasks-done.md")).exists());
    commit(&at, "split");
    assert_eq!(
        super::at_rev(&at, "HEAD", "376-older").unwrap().state,
        "closed"
    );
}

// A stand-in for the tree's gate launcher: its `close-check --reasons-json specs/open/features/<dir> specs` owes one entry where the feature's
// `close-owed` file is there, and nothing where it is not. The tests of `features` hand the state rule the same fixture as the
// gate's close check, so a feature reads alike whichever of the two this process asks.
fn launcher(at: &str) {
    let d = format!("{at}/scripts/gates");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        format!("{d}/karo-gate.sh"),
        "[ \"$1 $2 $4\" = 'close-check --reasons-json specs' ] || exit 2\n\
         if [ -s \"$3/close-owed\" ]; then echo '[\"owed\"]'; else echo '[]'; fi\n",
    )
    .unwrap();
}

// A feature whose only open box is the GM review reads closed only when its close check passes, as `make open-features` reads it.
// One that owes the check reads open, so a task added to it reopens nothing, while one whose check passes is refused as reopened.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_gm_box_feature_owing_its_close_check_reads_open_so_a_task_added_reopens_nothing() {
    let (_dir, at, tr) = repo("gm-owes");
    launcher(&at);
    for f in ["385-owes", "386-passes", "387-pending"] {
        spec(&at, f, "**Status**: In progress\n");
        karo_os::testkit::tasks::put(
            std::path::Path::new(&format!("{at}/specs/open/features/{f}")),
            "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=385)\n",
        );
    }
    std::fs::write(
        format!("{at}/specs/open/features/385-owes/close-owed"),
        "385 owes one\n",
    )
    .unwrap();
    // a row waits for the GM, so 387 reads pending at the base
    std::fs::write(
        format!("{at}/specs/open/features/387-pending/gm-review.jsonl"),
        "{\"row\": 1}\n",
    )
    .unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "base"]);
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let state = |dir: &str| super::at_rev(&at, "HEAD", dir).unwrap().state;
    assert_eq!((state("385-owes"), state("386-passes")), ("open", "closed"));
    for f in ["385-owes", "386-passes", "387-pending"] {
        karo_os::testkit::tasks::put(
            std::path::Path::new(&format!("{at}/specs/open/features/{f}")),
            "- [x] T01 a\n- [ ] T02 new\n- [ ] GM review (make gm-reviewed F=385)\n",
        );
    }
    commit(&at, "a task added to each");
    let got = run_push(&at, &tr);
    assert!(refused(
        &got,
        "open/features/386-passes/spec.md: closed before"
    ));
    // closed by a passing check over the GM's one box: the refusal says that the box is the GM's, and no check went unasked
    assert!(refused(
        &got,
        "open/features/386-passes/spec.md: closed before only because its one open box"
    ));
    assert!(refused(
        &got,
        "open/features/387-pending/spec.md: closed before only because its one open box"
    ));
    assert!(matches!(&got[..], [Answer::Refuse(t)] if !t.contains("385-owes")));
}

// The close check is asked by the check the process was handed, else by the tree's launcher. An empty list passes, a list with
// entries or the check's own error owes, and a launcher that fails, answers no list or outlasts its limit leaves it unasked.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn the_close_check_is_the_handed_one_else_the_launchers_and_only_nothing_owed_passes() {
    use super::Close::{Owes, Passes, Unasked};
    let (_dir, at, _tr) = repo("close-ask");
    let limit = std::time::Duration::from_secs(20);
    let ask = |dir: &str, handed| super::owes_close(&at, dir, handed, limit);
    assert_eq!(ask("376-older", None), Unasked);
    launcher(&at);
    std::fs::write(
        format!("{at}/specs/open/features/376-older/close-owed"),
        "owed\n",
    )
    .unwrap();
    assert_eq!(ask("376-older", None), Owes);
    assert_eq!(ask("377-new", None), Passes);
    let passes: karo_records::features::CloseOwed = |_| Ok(Vec::new());
    let owes: karo_records::features::CloseOwed = |_| Ok(vec!["owed".to_owned()]);
    let raises: karo_records::features::CloseOwed = |_| Err("raised".to_owned());
    assert_eq!(ask("376-older", Some(passes)), Passes);
    assert_eq!(ask("377-new", Some(owes)), Owes);
    assert_eq!(ask("377-new", Some(raises)), Owes);
    // kept for the process: the launcher's answer for the tree and directory is asked once
    assert_eq!(super::close_owed(&at, "376-older"), Owes);
    std::fs::remove_file(format!("{at}/specs/open/features/376-older/close-owed")).unwrap();
    assert_eq!(super::close_owed(&at, "376-older"), Owes);
    // each answer the launcher can give, asked of the same feature; the launcher is a stand-in, and `tool`'s own tests hold its
    // time limit
    let script = std::path::PathBuf::from(format!("{at}/scripts/gates/karo-gate.sh"));
    let says = |code: i32, out: &'static str, err: &'static str| {
        launcher_says(&script, move |_| karo_os::tool::Said {
            code,
            out: out.to_owned(),
            err: err.to_owned(),
        });
    };
    // the check's own error, as `close-check` reports one, owes
    let raise = "Traceback (most recent call last):\n  karo-gate close-check\nboom";
    says(1, "", raise);
    assert_eq!(ask("377-new", None), Owes);
    // a launcher that fails, answers what is no list, or is stopped at its limit (-1), as one rebuilding a stale gate can be,
    // leaves the check unasked
    for (code, out, err) in [
        (101, "", "building"),
        (0, "not json", ""),
        (1, "", ""),
        (-1, "", ""),
    ] {
        says(code, out, err);
        assert_eq!(ask("377-new", None), Unasked, "{code} {out}");
    }
}

// A launcher that never answers leaves the close check unasked, and the feature reads closed: a task added to it is refused as
// reopened, the refusal saying that its one open box was the GM's. An error that the close check itself reports still owes.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_close_check_the_launcher_never_answers_reads_the_feature_closed() {
    let (_dir, at, tr) = repo("close-unasked");
    let d = format!("{at}/scripts/gates");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(format!("{d}/karo-gate.sh"), "exit 0\n").unwrap();
    spec(&at, "431-quiet", "**Status**: In progress\n");
    let feature = Path::new(&at).join("specs/open/features/431-quiet");
    karo_os::testkit::tasks::put(
        &feature,
        "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=431)\n",
    );
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "base"]);
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert_eq!(
        super::at_rev(&at, "HEAD", "431-quiet").unwrap().state,
        "closed"
    );
    karo_os::testkit::tasks::put(
        &feature,
        "- [x] T01 a\n- [ ] T02 new\n- [ ] GM review (make gm-reviewed F=431)\n",
    );
    commit(&at, "a task added");
    let got = run_push(&at, &tr);
    assert!(refused(
        &got,
        "open/features/431-quiet/spec.md: closed before"
    ));
    assert!(refused(
        &got,
        "open/features/431-quiet/spec.md: closed before only because its one open box"
    ));
    // its one open box is the GM's, so the advice is to tick or remove the task added, never to close it
    assert!(
        refused(&got, "tick or remove the task it adds")
            && !refused(&got, "finish the work and close")
    );
    assert!(!refused(&got, "Reopening a feature"));
}

// A feature moved to the other folder is no new one, is read there at a revision that holds it so, and is named where it stands
// when the push reopens it. A new feature filed there still owes its approval.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
#[test]
fn a_feature_that_changed_folder_is_read_where_it_stands() {
    let closed = "# 308\n\n**Status**: Done 2026-12-01\n";
    let (_dir, at, tr) = based("new-layout", &[("308-done", closed)]);
    for f in ["308-done", "377-held"] {
        moved(
            &at,
            &format!("specs/open/features/{f}"),
            &format!("specs/closed/features/{f}"),
        );
    }
    assert!(run("git commit -m x", &at, &tr).is_empty());
    commit(&at, "moved");
    let state = |rev: &str| super::at_rev(&at, rev, "308-done").unwrap().state;
    assert_eq!((state("origin/main"), state("HEAD")), ("closed", "closed"));
    assert!(super::at_rev(&at, "HEAD", "308").is_none());
    assert!(run_push(&at, &tr).is_empty());
    let new = "specs/open/features/391-held/spec.md";
    assert!(is_new(&at, new, "held"));
    let open = "# 308\n\n**Status**: Open\n";
    std::fs::write(format!("{at}/specs/closed/features/308-done/spec.md"), open).unwrap();
    commit(&at, "reopened");
    let named = "specs/closed/features/308-done/spec.md: closed before";
    assert!(refused(&run_push(&at, &tr), named));
    spec(&at, "391-held", "# no line\n");
    git(&at, &["add", "."]);
    assert!(refused(&run("git commit -m x", &at, &tr), new));
}

// An overflow line's predecessor is read where it stands, its **Successors** line there.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.overflow_line.
#[test]
fn a_moved_predecessor_names_its_successor() {
    let (_dir, at, tr) = overflowed("moved-477", 99, "# 477\n\n**Successors**: 492\n");
    git(&at, &["add", "."]);
    moved(
        &at,
        "specs/open/features/477-long",
        "specs/closed/features/477-long",
    );
    commit(&at, "moved");
    spec(&at, "492-long-3", OVERFLOW);
    git(&at, &["add", "."]);
    let got = run("git commit -m x", &at, &tr);
    assert!(got.is_empty(), "{got:?}");
}
