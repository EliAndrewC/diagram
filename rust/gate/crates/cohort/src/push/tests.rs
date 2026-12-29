// What each push gate judges, and the push's runner. The tests of a kept pass are parts of one story, kept apart because each test
// must end within a tenth of a second.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::{
    binary_id, checks_cli, gate_cli, holds, judged, judges, parse_skips, run_checks, run_every,
    scripts_version, skip, Row, Tool, Tools, CHECKS,
};
use crate::checks::scratch;
use karo_base::sha256;

fn git(repo: &Path, args: &[&str]) -> String {
    let who = ["-c", "user.email=t@t", "-c", "user.name=t"];
    let mut ask = Command::new("git");
    let done = karo_os::spawn::output(ask.arg("-C").arg(repo).args(who).args(args)).unwrap();
    assert!(done.status.success(), "{args:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

// A clone at its first commit with `origin/main` there, written by `crate::fixture::built`. The ref is written directly, with no
// origin to push to: the push reads only the ref, and each git process costs time in a test that must end within a tenth of a
// second.
fn repo() -> karo_os::tempdir::Held<PathBuf> {
    // set before a script is started, which inherits it
    karo_os::log::quiet();
    let (dir, _) = crate::fixture::built(
        "push",
        &[&[("scripts/g.sh", "gate\n"), ("ledgers/a.py", "x = 1\n")]],
        0,
    );
    let path = dir.to_path_buf();
    dir.hold(path)
}

fn ask(work: &Path, gate: &str) -> String {
    let (prefixes, what) = judges(gate).unwrap();
    skip(work, gate, &prefixes, what)
}

fn pass(work: &Path, gate: &str) {
    gate_cli(&["pass".to_owned(), gate.to_owned()], work);
}

fn covered(gate: &str, path: &str) -> bool {
    let probe = if crate::checks::has_ext(path, "json") || crate::checks::has_ext(path, "md") {
        path.to_owned()
    } else {
        format!("{}/x", path.trim_end_matches('/'))
    };
    !judged(&judges(gate).unwrap().0, &[probe]).is_empty()
}

#[test]
fn each_gate_judges_every_path_its_own_constants_name() {
    karo_project::testkit::shop();
    assert!(
        covered("claims", "specs/open/features/430-x/tasks.md")
            && covered("claims", "specs/open/features/430-x/gm-review.jsonl")
    );
    // a Rust engine crate, a new one too, and the program sections
    assert!(
        covered("claims", "rust/phases/src/sink.rs")
            && covered("claims", "rust/building_maps/src/lib.rs")
            && covered("claims", "ledgers/buildings/programs/bakeries.md")
            && covered("claims", "ledgers/buildings/types.json")
    );
    // a split procedure document's parts, which the claims tools read whole under its path
    assert!(
        covered("claims", "ledgers/buildings/drawing.md")
            && covered("claims", "ledgers/buildings/programs/bakeries/part-1.md")
    );
    // what the record gate judges: the questions and the registry's modal files
    for p in [
        "research/source-attempts.jsonl",
        "ledgers/interactive/assets/texts",
        "ledgers/interactive/classes",
    ] {
        assert!(covered("entry", p), "{p}");
    }
    for p in [
        "ledgers/x/law.py",
        "ledgers/buildings/types.json",
        "pool/hamlets/m/m.json",
        "pool/hamlets/m/m.gen.py",
    ] {
        assert!(!judged(&judges("cohort").unwrap().0, &[p.to_owned()]).is_empty());
    }
    assert!(judges("nothing").is_none());
    assert!(covered("claims", ".settings/claims-deferred.json"));
    assert!(!covered("claims", ".settings/knobs.json"));
}

#[test]
fn a_records_only_delta_skips_every_gate() {
    karo_project::testkit::shop();
    let work = repo();
    std::fs::create_dir_all(work.join("dev/run-log")).unwrap();
    std::fs::write(work.join("dev/run-log/r.json"), "{}").unwrap();
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "-qm", "a record"]);
    for gate in ["claims", "entry", "cohort"] {
        assert!(ask(&work, gate).contains("nothing to judge"), "{gate}");
    }
}

// Code moved out of what a gate judges is still its to judge, staged on the tree or committed.
#[test]
fn code_moved_out_of_a_gate_s_paths_is_judged() {
    karo_project::testkit::shop();
    let work = repo();
    std::fs::create_dir_all(work.join("dev")).unwrap();
    git(&work, &["mv", "ledgers/a.py", "dev/a.py"]);
    assert_eq!(ask(&work, "claims"), "");
    git(&work, &["commit", "-qm", "moved"]);
    assert_eq!(ask(&work, "claims"), "");
}

// At a hand-in the delta is read from the base it names: a staged batch's code below that base is not the work's, and the work
// applied on it, still uncommitted, is.
#[test]
fn at_a_hand_in_the_delta_is_read_from_the_base_it_names() {
    karo_project::testkit::shop();
    let work = repo();
    std::fs::write(work.join("ledgers/a.py"), "x = 2\n").unwrap();
    git(&work, &["commit", "-qam", "another task's staged code"]);
    let base = git(&work, &["rev-parse", "HEAD"]);
    std::fs::create_dir_all(work.join("dev/run-log")).unwrap();
    std::fs::write(work.join("dev/run-log/r.json"), "{}").unwrap();
    assert_eq!(ask(&work, "claims"), "");
    let got = karo_gate_core::delta_base::with(&base, || ask(&work, "claims"));
    assert!(got.contains("nothing to judge"), "{got}");
    // ...and the work's own code, uncommitted on the base, is judged
    std::fs::write(work.join("ledgers/a.py"), "x = 3\n").unwrap();
    assert_eq!(
        karo_gate_core::delta_base::with(&base, || ask(&work, "claims")),
        ""
    );
}

#[test]
fn a_pass_is_served_only_for_the_same_committed_content() {
    karo_project::testkit::shop();
    let work = repo();
    std::fs::write(work.join("ledgers/a.py"), "x = 2\n").unwrap();
    assert_eq!(ask(&work, "claims"), "");
    pass(&work, "claims");
    assert_eq!(ask(&work, "claims"), "");
    git(&work, &["commit", "-qam", "code"]);
    assert_eq!(ask(&work, "claims"), "");
    pass(&work, "claims");
    assert!(ask(&work, "claims").contains("passed already"));
}

#[test]
fn a_pass_is_not_served_once_the_code_moves() {
    karo_project::testkit::shop();
    let work = repo();
    std::fs::write(work.join("ledgers/a.py"), "x = 2\n").unwrap();
    git(&work, &["commit", "-qam", "code"]);
    pass(&work, "claims");
    assert!(ask(&work, "claims").contains("passed already"));
    std::fs::write(work.join("ledgers/a.py"), "x = 3\n").unwrap();
    assert_eq!(ask(&work, "claims"), "");
    git(&work, &["commit", "-qam", "more code"]);
    assert_eq!(ask(&work, "claims"), "");
}

#[test]
fn a_pass_stored_after_the_gate_s_own_scripts_move_is_served() {
    karo_project::testkit::shop();
    let work = repo();
    std::fs::write(work.join("ledgers/a.py"), "x = 2\n").unwrap();
    git(&work, &["commit", "-qam", "code"]);
    pass(&work, "claims");
    std::fs::write(work.join("ledgers/a.py"), "x = 3\n").unwrap();
    git(&work, &["commit", "-qam", "more code"]);
    std::fs::write(work.join("scripts/g.sh"), "gate, changed\n").unwrap();
    git(&work, &["commit", "-qam", "the gate's own code"]);
    pass(&work, "claims");
    assert!(ask(&work, "claims").contains("passed already"));
}

#[test]
fn with_no_merge_base_nothing_is_skipped() {
    karo_project::testkit::shop();
    let tmp = scratch("nobase");
    // held in memory, the files on disk
    karo_os::testkit::git::run(&tmp.to_string_lossy(), &["init", "-q", "-b", "main"]);
    std::fs::write(tmp.join("a.txt"), "a\n").unwrap();
    git(&tmp, &["add", "-A"]);
    git(&tmp, &["commit", "-qm", "only"]);
    assert_eq!(ask(&tmp, "claims"), "");
    pass(&tmp, "claims");
    assert_eq!(ask(&tmp, "claims"), "");
}

#[test]
fn the_gate_verbs_answer_and_say_how_to_use_them() {
    karo_project::testkit::shop();
    let work = repo();
    let run = |words: &[&str]| {
        gate_cli(
            &words.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            &work,
        )
    };
    assert_eq!(run(&["skip", "claims"]).code, 0);
    std::fs::write(work.join("ledgers/a.py"), "x = 9\n").unwrap();
    let judged = run(&["skip", "claims"]);
    assert_eq!((judged.code, judged.stdout.as_str()), (1, ""));
    assert_eq!(run(&["pass", "claims"]).code, 0);
    assert_eq!(run(&["what", "claims"]).code, 2);
    assert_eq!(run(&["skip", "nope"]).code, 2);
    assert_eq!(run(&[]).code, 2);
}

fn tools(tree: &Path, off: bool) -> Tools {
    Tools {
        tree: tree.to_owned(),
        off,
        hold: |_| None,
        binary: Some(tree.join("gate-binary")),
    }
}

fn tree() -> karo_os::tempdir::Held<PathBuf> {
    let root = repo();
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    crate::write_executable(
        &root.join("scripts/gates/karo-gate.sh"),
        "#!/usr/bin/env bash\necho gate \"$@\" >> gate.log\n[ \"$1\" = says ] && printf '%s\\n' \"$2\" \"\" \"pre-existing: not shown\" \"$3\"\n[ \"$1\" != bad ] && [ \"$1\" != says ]\n",
    );
    std::fs::write(
        root.join("scripts/ok.sh"),
        "a script whose change moves the scripts' version\n",
    )
    .unwrap();
    std::fs::write(
        root.join("gate-binary"),
        "the binary a kept self-test is kept against\n",
    )
    .unwrap();
    root
}

// the fixture's gate logs each run, and `bad` refuses
const OK: Row = Row("ok", Tool::Gate, &["ok", "{root}"], "unused", false, "");
const KEPT: Row = Row("kept", Tool::Gate, &["kept"], "unused", true, "");
const BAD: Row = Row("no", Tool::Gate, &["bad"], "no refused", false, "");
const CLOSING: Row = Row(
    "closing",
    Tool::Gate,
    &["bad"],
    "closing refused",
    false,
    "",
);
const GATE_OK: Row = Row("gate", Tool::Gate, &["good", "{root}"], "unused", false, "");
const GATE_NEEDS: Row = Row(
    "needs",
    Tool::Gate,
    &["good"],
    "unused",
    false,
    "no/such/path",
);

fn lines(path: &Path) -> usize {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .count()
}

// The landing's first pass: every refusing row said, in the table's order, and a self-test past a refusal kept.
#[test]
fn a_run_of_every_row_says_each_refusal_and_keeps_what_passed() {
    karo_project::testkit::shop();
    let root = tree();
    let rows = [OK, BAD, CLOSING, KEPT];
    let got = run_every(&tools(&root, false), &rows, &root, &[], true);
    assert_eq!(got.code, 1);
    assert_eq!(
        got.stderr,
        "sync-with-main: no refused\nsync-with-main: closing refused\n"
    );
    let stamps =
        std::fs::read_to_string(super::stamps_file(&root, false).unwrap()).unwrap_or_default();
    assert!(stamps.contains("\"kept\""));
    // the command's word for it, beside a skip: every row skipped, the run passes; one left, it is run
    let cli = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        checks_cli(&words, &root, true, |_| None)
    };
    let top = root.display().to_string();
    assert_eq!(cli(&[&top, "--every", "--skip", "nothing"]).code, 2);
    let mut words = vec![top.as_str(), "--every"];
    for row in CHECKS {
        words.extend(["--skip", row.0]);
    }
    assert_eq!(cli(&words).code, 0);
}

// A refusing row's own lines ride its `sync-with-main:` line under `--every`, so that a later row's output cannot cut them away and
// leave a row that names no file. A row that says nothing keeps its bare line, and the push's own run (no `--every`) prints the
// bare line of its first refusal.
#[test]
fn under_every_each_refusing_row_s_own_last_lines_ride_its_line() {
    karo_project::testkit::shop();
    let root = tree();
    let loud = Row(
        "loud",
        Tool::Gate,
        &["says", "y", LOUD],
        "loud refused",
        false,
        "",
    );
    assert!(LOUD.len() > 300);
    let got = run_every(&tools(&root, false), &[ITEM, BAD, loud], &root, &[], true);
    assert_eq!(got.code, 1);
    let lines: Vec<&str> = got.stderr.lines().collect();
    assert_eq!(lines.len(), 3, "{}", got.stderr);
    assert_eq!(
        lines[0],
        "sync-with-main: says refused - it said: the long detail of the row | docs/process/audits/x.md: no entry"
    );
    assert_eq!(lines[1], "sync-with-main: no refused");
    // a row's own lines are bounded by their heads: a long line keeps its first 240 characters
    let cut = format!(
        "sync-with-main: loud refused - it said: y | {}...",
        "z".repeat(240)
    );
    assert_eq!(lines[2], cut);
    let first = run_checks(&tools(&root, false), &[ITEM], &root, &[]);
    assert_eq!(first.stderr, "sync-with-main: says refused\n");
}

// The finding names its file first and explains at length, and the summary line follows it, so a cut that kept only the end of the
// row's output would name no path. A row's own lines are its first lines, each cut to its head, and its last (summary) line.
#[test]
fn under_every_a_refusing_row_keeps_its_first_line_s_path_and_its_summary() {
    karo_project::testkit::shop();
    let root = tree();
    let row = Row(
        "lint",
        Tool::Gate,
        &["says", LANE_63_FINDING, LANE_63_SUMMARY],
        "spec-lint found something",
        false,
        "",
    );
    let got = run_every(&tools(&root, false), &[row], &root, &[], true);
    let line = got.stderr.lines().next().unwrap_or_default().to_owned();
    let opens = line.starts_with("sync-with-main: spec-lint found something - it said: specs/open/features/358-x/research.md:41: the figure");
    assert!(opens, "{line}");
    assert!(line.ends_with(LANE_63_SUMMARY), "{line}");
    // bounded however many findings: the first OWN_FIRST lines, a count of the rest, the summary
    let many: Vec<&str> = std::iter::repeat_n(LANE_63_FINDING, 40)
        .chain([LANE_63_SUMMARY])
        .collect();
    let said = super::bounded(&many);
    assert!(said.chars().count() < 1200, "{}", said.chars().count());
    let counted = said.contains("(+37 more line(s))") && said.ends_with(LANE_63_SUMMARY);
    assert!(counted, "{said}");
}

// The problem lines come before the owed notices, the summary closing. With the notices first, the one line that names the file at
// fault would be cut to a count of lines left out.
#[test]
fn a_refusing_row_s_problems_come_before_its_owed_notices() {
    karo_project::testkit::shop();
    let owed =
        "check-process-idents: owed: SOME_RULE: its date trigger fell due - measure it again";
    let problem =
        "check-process-idents: docs/records/trials/a.md:109 cites CLAUDE.md, not an ident's form";
    let summary = "check-process-idents: 1 problem(s); 110 ident(s)";
    let counts = "check-process-idents: 110 ident(s); 2 owed";
    let said = super::heads(&[owed, owed, counts, problem, summary].join("\n"));
    let want = format!("{counts} | {problem} | {owed} | (+1 more line(s)) | {summary}");
    assert_eq!(said, want);
    // a row of notices alone keeps them
    assert_eq!(super::heads(owed), owed);
}

const LANE_63_FINDING: &str = "specs/open/features/358-x/research.md:41: the figure '0.5 ft' carries no `m:<key>` - record it with the harness that measured it, or label it as a one-shot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)`";
const LANE_63_SUMMARY: &str = "spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply).";

const ITEM: Row = Row(
    "says",
    Tool::Gate,
    &[
        "says",
        "the long detail of the row",
        "docs/process/audits/x.md: no entry",
    ],
    "says refused",
    false,
    "",
);
const LOUD: &str = "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz";

#[test]
fn the_runner_stops_at_the_first_refusal_with_the_shell_s_line() {
    karo_project::testkit::shop();
    let root = tree();
    let got = run_checks(&tools(&root, false), &[OK, BAD, KEPT], &root, &[]);
    assert_eq!(got.code, 1);
    assert_eq!(got.stderr, "sync-with-main: no refused\n");
    // the rows run side by side, so a self-test after the refusal ran too, but a refusal ends the run: it keeps nothing
    assert_eq!(lines(&root.join("gate.log")), 3);
    let stamps =
        std::fs::read_to_string(super::stamps_file(&root, false).unwrap()).unwrap_or_default();
    assert!(!stamps.contains("\"kept\""));
}

#[test]
fn a_row_that_needs_what_the_tree_does_not_hold_is_not_run_and_a_skip_is_honored() {
    karo_project::testkit::shop();
    let root = tree();
    assert_eq!(
        run_checks(
            &tools(&root, true),
            &[GATE_NEEDS, GATE_OK],
            &root,
            &["gate".to_owned()]
        )
        .code,
        0
    );
    assert!(!root.join("gate.log").exists());
    assert_eq!(
        run_checks(&tools(&root, true), &[GATE_OK], &root, &[]).code,
        0
    );
    assert!(std::fs::read_to_string(root.join("gate.log"))
        .unwrap()
        .contains(&format!("gate good {}", root.display())));
    assert!(holds(&root, "scripts") && !holds(&root, "nope") && holds(&root, ""));
    assert!(holds(&root, "delta:unknown-check"));
}

// Asserts MODAL_ENTRY_DRIFT_CHECKED.selftest_first.
#[test]
fn a_passed_self_test_is_kept_until_its_code_changes_and_a_failure_never_is() {
    karo_project::testkit::shop();
    let root = tree();
    assert_eq!(
        run_checks(&tools(&root, false), &[KEPT], &root, &[]).code,
        0
    );
    assert_eq!(
        run_checks(&tools(&root, false), &[KEPT], &root, &[]).code,
        0
    );
    assert_eq!(lines(&root.join("gate.log")), 1, "kept");
    git(&root, &["add", "scripts"]);
    assert_eq!(
        run_checks(&tools(&root, false), &[KEPT], &root, &[]).code,
        0
    );
    assert_eq!(lines(&root.join("gate.log")), 2, "the index moved");
    std::fs::write(root.join("scripts/ok.sh"), "changed\n").unwrap();
    assert_eq!(
        run_checks(&tools(&root, false), &[KEPT], &root, &[]).code,
        0
    );
    assert_eq!(lines(&root.join("gate.log")), 3, "its code changed");
    assert_eq!(run_checks(&tools(&root, true), &[KEPT], &root, &[]).code, 0);
    assert_eq!(lines(&root.join("gate.log")), 4, "the cache off runs it");
    assert_ne!(scripts_version(&root), "");
    let failing = Row("kept-fails", Tool::Gate, &["bad"], "failed", true, "");
    assert_eq!(
        run_checks(&tools(&root, false), &[failing], &root, &[]).code,
        1
    );
}

const GATE_KEPT: Row = Row("gate-kept", Tool::Gate, &["good"], "unused", true, "");

// A Rust self-test is kept per binary and per version of `scripts/`: run again when the binary is rebuilt, when the scripts move,
// with the cache off, and every time where the binary's file cannot be read.
#[test]
fn a_passed_rust_self_test_is_kept_until_the_binary_or_the_scripts_change() {
    karo_project::testkit::shop();
    let root = tree();
    let binary = root.join("gate-binary");
    std::fs::write(&binary, "one").unwrap();
    let runs = || lines(&root.join("gate.log"));
    let push = |tools: &Tools| run_checks(tools, &[GATE_KEPT], &root, &[]).code;
    assert_eq!(push(&tools(&root, false)), 0);
    assert_eq!(push(&tools(&root, false)), 0);
    assert_eq!(runs(), 1, "kept");
    // a rebuild writes a new file
    std::fs::remove_file(&binary).unwrap();
    std::fs::write(&binary, "two").unwrap();
    assert_eq!(push(&tools(&root, false)), 0);
    assert_eq!(runs(), 2, "the binary was rebuilt");
    std::fs::write(root.join("scripts/moved.sh"), "# moved\n").unwrap();
    git(&root, &["add", "scripts"]);
    assert_eq!(push(&tools(&root, false)), 0);
    assert_eq!(runs(), 3, "the scripts moved");
    assert_eq!(push(&tools(&root, false)), 0);
    assert_eq!(runs(), 3, "kept again");
    assert_eq!(push(&tools(&root, true)), 0);
    assert_eq!(runs(), 4, "the cache off runs it");
    let unread = Tools {
        binary: Some(root.join("no-binary")),
        ..tools(&root, false)
    };
    // no binary, no keeping
    let twice = (push(&unread), push(&unread), runs());
    assert_eq!(twice, (0, 0, 6));
    assert!(binary_id(&root.join("no-binary")).is_none());
}

// The closing row's refusal ends the run, and its guard-log row lands in the crate's scratch log, never under `$HOME`.
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_closing_refusal_ends_the_run() {
    karo_project::testkit::shop();
    let root = tree();
    assert_eq!(
        run_checks(&tools(&root, true), &[CLOSING], &root, &[]).code,
        1
    );
    let dir = karo_os::log::dir();
    let home = std::env::var("HOME").unwrap_or_default();
    let outside = home.is_empty() || !dir.starts_with(&home);
    assert!(outside, "{}", dir.display());
    let rows = std::fs::read_dir(&dir).into_iter().flatten().flatten();
    let texts: Vec<String> = rows
        .map(|e| std::fs::read_to_string(e.path()).unwrap_or_default())
        .collect();
    assert!(texts.iter().any(|t| t.contains("closing-owes")));
}

#[test]
fn a_tool_that_cannot_start_refuses() {
    karo_project::testkit::shop();
    let root = tree();
    let tool = Tools {
        tree: root.join("no/such/tree"),
        off: true,
        hold: |_| None,
        binary: None,
    };
    assert_eq!(run_checks(&tool, &[OK], &root, &[]).code, 1);
}

#[test]
fn the_table_lists_its_rows_and_the_arguments_are_checked() {
    karo_project::testkit::shop();
    assert_eq!(CHECKS.len(), 30);
    let root = tree();
    let run = |words: &[&str]| {
        checks_cli(
            &words.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            &root,
            true,
            |_| None,
        )
    };
    assert!(run(&["--list"]).stdout.starts_with("file-scale selftest\n"));
    assert_eq!(run(&[]).code, 2);
    assert_eq!(run(&["/tmp", "--nope"]).code, 2);
    assert!(run(&["/tmp", "--skip", "nothing"])
        .stderr
        .contains("no check named nothing"));
    assert_eq!(
        parse_skips(&["--skip".to_owned(), "conflict".to_owned()]),
        Ok(vec!["conflict".to_owned()])
    );
    assert!(parse_skips(&["--skip".to_owned()]).is_err());
    let all: Vec<String> = CHECKS.iter().map(|r| r.0.to_owned()).collect();
    let mut args = vec![root.display().to_string()];
    for name in &all {
        args.extend(["--skip".to_owned(), name.clone()]);
    }
    assert_eq!(checks_cli(&args, &root, true, |_| None).code, 0);
    args[0] = "/no/such/root".to_owned();
    assert_eq!(checks_cli(&args, &root, true, |_| None).code, 0);
}

#[test]
fn a_key_is_the_sha_of_the_gate_the_base_the_scripts_tree_and_the_listing_with_its_newline() {
    karo_project::testkit::shop();
    let work = repo();
    let head = git(&work, &["rev-parse", "HEAD"]);
    let (head, scripts) = (head.trim(), git(&work, &["rev-parse", "HEAD:scripts"]));
    let listing = git(&work, &["ls-tree", "-r", "HEAD", "--", "ledgers/a.py"]);
    let want =
        sha256::hex(format!("claims\n{head}\n{}\n{}\n", scripts.trim(), listing.trim()).as_bytes());
    assert_eq!(
        super::store_key(&work, "claims", head, &["ledgers/a.py".to_owned()]),
        want
    );
    let none = sha256::hex(format!("claims\n{head}\n{}\n", scripts.trim()).as_bytes());
    assert_eq!(
        super::store_key(&work, "claims", head, &["nope".to_owned()]),
        none
    );
}

// The checks of the real table whose `delta:` need the tree holds.
fn delta_rows_that_run(root: &Path) -> Vec<&'static str> {
    let mut ran: Vec<&str> = CHECKS
        .iter()
        .filter(|r| r.5.starts_with("delta:") && holds(root, r.5))
        .map(|r| r.0)
        .collect();
    ran.retain(|n| !n.ends_with("selftest"));
    ran.sort_unstable();
    ran
}

#[test]
fn the_checks_still_in_python_do_not_start_on_a_rust_only_change() {
    karo_project::testkit::shop();
    let root = repo();
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::fs::write(root.join("rust/a.rs"), "fn f() {}\n").unwrap();
    assert_eq!(delta_rows_that_run(&root), Vec::<&str>::new());
    std::fs::create_dir_all(root.join("research/questions")).unwrap();
    std::fs::write(
        root.join("research/questions").join("0001-a.notes.html"),
        "y",
    )
    .unwrap();
    assert_eq!(
        delta_rows_that_run(&root),
        ["entry-headings", "partial-citations"]
    );
}

#[test]
fn the_push_runs_the_make_page_check_and_the_money_check() {
    karo_project::testkit::shop();
    let row = |name: &str| CHECKS.iter().find(|r| r.0 == name).unwrap();
    assert!(
        matches!(row("make-docs").1, Tool::InProcess(_))
            && row("make-docs").2 == ["make-docs", "{root}", "--check"]
    );
    assert!(row("make-docs").3.contains("make docs"));
    assert!(
        matches!(row("money-candidates").1, Tool::Gate)
            && row("money-candidates").2 == ["record", "money-candidates", "--check"]
    );
    assert!(row("money-candidates").3.contains("backfill.md"));
}

#[test]
fn every_makefile_line_starting_a_retained_python_check_asks_first() {
    karo_project::testkit::shop();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let text = karo_text::makefile::text(&root).unwrap();
    let names = ["partial-citations"].map(|n| format!("karo-gate.sh\" check {n} "));
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with('\t') && names.iter().any(|n| l.contains(n.as_str())))
        .collect();
    assert_eq!(lines.len(), 1);
    assert!(lines.iter().all(|l| l.contains("check needs ")));
}

#[test]
fn the_timing_rows_start_with_the_one_process_run() {
    karo_project::testkit::shop();
    let work = repo();
    let rows = super::timing_rows(&work, &work);
    assert_eq!(rows[0].0, "push checks (one process)");
    assert!(rows[0].1.is_some() && rows.len() == CHECKS.len() + 1);
}

// The make-targets page is asked in process: a current page passes, and a stale one refuses with the row's line. Its timing form is
// the gate command.
#[test]
fn the_make_page_row_runs_in_process() {
    karo_project::testkit::shop();
    let root = tree();
    let docs = std::slice::from_ref(CHECKS.iter().find(|r| r.0 == "make-docs").unwrap());
    std::fs::write(
        root.join("Makefile"),
        "a:   ## [tests] a target\n\techo a\n",
    )
    .unwrap();
    assert_eq!(crate::make_docs::write(&root).code, 0);
    assert_eq!(run_checks(&tools(&root, true), docs, &root, &[]).code, 0);
    std::fs::write(root.join("Makefile"), "b:   ## [tests] another\n\techo b\n").unwrap();
    let refused = run_checks(&tools(&root, true), docs, &root, &[]);
    assert_eq!(
        (refused.code, refused.stderr.contains("make docs")),
        (1, true)
    );
    let timed = super::row_command(&tools(&root, true), &docs[0], &root);
    assert!(timed
        .get_program()
        .to_string_lossy()
        .ends_with("karo-gate.sh"));
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    karo_os::testkit::tools_elsewhere(&root, &root.join("kept"));
    let served = super::row_command(&tools(&root, true), &docs[0], &root);
    let kept = root.join("kept/scripts/gates/karo-gate.sh");
    assert_eq!(served.get_program(), kept.as_os_str());
}

// Would catch a row of the record's asked by a call into its crate, which the push is not built on.
// Asserts MAP_DECISIONS_MARKED_APART.new_tie_refused.
#[test]
fn the_record_and_glossary_rows_are_the_gate_s_commands() {
    karo_project::testkit::shop();
    for name in ["record", "glossary"] {
        let row = CHECKS.iter().find(|r| r.0 == name).unwrap();
        assert!(matches!(row.1, Tool::Gate) && row.2 == ["record", "check", name]);
    }
}

// The words each in-process row asked a place for, and the one place this test hands out, held or not when the check runs.
static ASKED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
static PLACE: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

// Whether another call could take the test's place now.
fn place_free() -> bool {
    let at = PLACE.lock().unwrap().clone().unwrap();
    karo_os::tool::flock_within(&at, 0.0).unwrap().is_some()
}

// A row asked in process holds what the caller hands it for its command form, from before its check to its end, and a row run as a
// command asks for nothing: it takes its own place where it needs one.
#[test]
fn a_row_in_process_holds_its_place_while_its_check_runs() {
    karo_project::testkit::shop();
    const HEAVY: Row = Row(
        "heavy",
        Tool::InProcess(|_| super::Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: i32::from(place_free()),
        }),
        &["record", "check", "record"],
        "its check ran with no place held",
        false,
        "",
    );
    const COMMAND: Row = Row("command", Tool::Gate, &["ok"], "refused", false, "");
    let root = tree();
    *PLACE.lock().unwrap() = Some(root.join("place"));
    let tools = Tools {
        hold: |words| {
            ASKED.lock().unwrap().push(words.join(" "));
            let at = PLACE.lock().unwrap().clone()?;
            karo_os::tool::flock_within(&at, 0.0)
                .unwrap()
                .map(karo_os::tool::Held)
        },
        ..tools(&root, true)
    };
    let ran = run_checks(&tools, &[HEAVY, COMMAND], &root, &[]);
    assert_eq!((ran.code, ran.stderr.as_str()), (0, ""));
    assert_eq!(*ASKED.lock().unwrap(), ["record check record"]);
    assert!(place_free());
}
