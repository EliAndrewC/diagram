// A landing of T1 with T2's open plan review owed refuses nothing for T2, writes T1's own row, and still refuses a ticked task's, a
// block review's and any other pass.

use std::fmt::Write as _;

use serde_json::json;

use super::super::super::tests::put;
use super::super::cli;
use super::super::tests::{args, pass, transcript, world};

const L: [&str; 2] = ["--ledger", ".tooling/logs/review-ledger.md"];

// A plan review of `task` by agent `agent`, whose reply quotes no recorded verdict and whose record holds none.
fn review(agent: &str, subject: &str) -> String {
    pass("spec-fidelity", agent, subject, &json!({}))
}

#[test]
fn a_landing_of_t1_leaves_t2_s_open_plan_review_and_writes_its_own() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let log = [
        review(
            "p1",
            "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T1 (a decision",
        ),
        review(
            "p2",
            "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T2 (a decision",
        ),
        review(
            "p3",
            "MODE 4: PLAN REVIEW of one task's section - feature 451-y, task T9 (a decision",
        ),
    ];
    let (d, env) = world("left", &log);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [ ] T1 one\n- [ ] T2 two\n",
    );
    put(
        &env.cwd,
        "specs/open/features/451-y/tasks.md",
        "- [ ] T9 nine\n",
    );
    let sub = d.join("home/.claude/projects/p/s/subagents");
    for a in ["p1", "p2", "p3"] {
        put(
            &sub,
            &format!("agent-{a}.jsonl"),
            &transcript(&json!("MODE 4: PLAN REVIEW"), "CLEAR"),
        );
    }
    let landing = [&L[..], &["--refuse", "--landing", "449-x", "--tasks", "T1"]].concat();
    // before the landing's writes: T1's own pass refuses; T2's and 451's T9 are their own landings'
    let before = cli(&args(&landing), &env);
    let owed_t1 = before.stderr.contains("feature 449-x, task T1");
    let owed_t2 = before.stderr.contains("task T2") || before.stderr.contains("task T9");
    assert_eq!((before.code, owed_t1, owed_t2), (1, true, false));
    assert!(before.stdout.contains("2 open task(s) left to their own landings and sessions (451 T147, T157), which write their rows: 449-x T2, 451-y T9"));
    // the landing's own write (a 449 landing's), then its check: nothing refused, T1's row written
    let wrote = cli(
        &args(
            &[
                &L[..],
                &["--write", "specs/open/features/449-x/ (make land)"],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(wrote.code, 0);
    let after = cli(&args(&landing), &env);
    assert_eq!((after.code, after.stderr.as_str()), (0, ""));
    let rows = std::fs::read_to_string(env.cwd.join(".tooling/logs/review-ledger.md")).unwrap();
    let own_row = rows
        .lines()
        .filter(|r| {
            r.contains("feature 449-x, task T1 (")
                && r.contains("applied or filed as specs/open/features/449-x/ (make land) records")
        })
        .count();
    assert_eq!(own_row, 1);
    // another feature's landing (451, landing T8) leaves 449's open T1 and T2 too, though its write traces neither
    let other = cli(
        &args(&[&L[..], &["--refuse", "--landing", "451-y", "--tasks", "T8"]].concat()),
        &env,
    );
    assert_eq!(other.code, 0);
}

#[test]
fn a_ticked_task_s_a_block_review_s_and_any_other_pass_still_refuse() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let log = [
        review(
            "q1",
            "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T3 (a decision",
        ),
        review(
            "q2",
            "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T4 (a decision",
        ),
        review(
            "q3",
            "MODE 4: PLAN REVIEW of feature 449-x's changed blocks",
        ),
        review(
            "q4",
            "MODE 4: PLAN REVIEW of one task's section - feature 452-gone, task T1 (a decision",
        ),
        pass(
            "impl-drift",
            "q5",
            "DECIDE_OK=\"a claims check\"",
            &json!({}),
        ),
    ];
    let (_d, env) = world("left-refused", &log);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [x] T3 three\n",
    );
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks-done.md",
        "- [X] T4 four\n",
    );
    let got = cli(&args(&[&L[..], &["--refuse"]].concat()), &env);
    let named = [
        "task T3",
        "task T4",
        "changed blocks",
        "452-gone",
        "DECIDE_OK",
    ]
    .map(|s| got.stderr.contains(s));
    assert_eq!((got.code, named), (1, [true; 5]));
    assert!(got.stderr.contains("make ledger-owed WRITE="));
    assert_eq!(got.stdout, "");
    // the listing by hand (no --refuse, no --landing) still names every pass
    let listed = cli(&args(&L), &env);
    assert!(listed.stdout.starts_with("ledger-owed: 5 check pass(es)"));
}

#[test]
fn an_open_task_s_plan_review_alone_refuses_no_other_landing_and_refuses_a_push() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
    // two rounds of one task's review, the task named once
    let subject = "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T2 (a decision";
    let log = [
        review("r1", subject),
        review("r2", subject).replace("\"5 s\"", "\"9 s\""),
    ];
    let (_d, env) = world("left-only", &log);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [ ] T2 two\n- [x] T20 twenty\n",
    );
    let other = ["--refuse", "--landing", "449-x", "--tasks", "T5"];
    let got = cli(&args(&[&L[..], &other].concat()), &env);
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    let said = got.stdout.contains(
        "1 open task(s) left to their own landings and sessions (451 T147, T157), which write their rows: 449-x T2",
    );
    assert!(said);
    // a push that names no landing lets neither by, and says whose hand-in writes them
    let push = cli(&args(&[&L[..], &["--refuse"]].concat()), &env);
    assert_eq!(push.code, 1);
    assert!(push.stderr.starts_with("ledger-owed: 2 check pass(es)"));
    assert_eq!(push.stdout, "ledger-owed: some of these passes are of 1 open task(s), whose own hand-ins write their rows (WRITE= leaves them): 449-x T2 - push after those, or LEDGER_ROWS_OK=\"<reason>\"\n");
    // the session's own filing leaves them unsaid
    let filing = cli(&args(&[&L[..], &["--refuse", "--filing"]].concat()), &env);
    assert_eq!((filing.code, filing.stdout.as_str()), (0, ""));
    // the same pass the landing of T2 itself lands refuses
    let own = cli(
        &args(
            &[
                &L[..],
                &["--refuse", "--landing", "449-x", "--tasks", "T5 T2"],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(own.code, 1);
}

// A world of record checks: feature 449-x with T1-T4 started (T3 ticked) and T5 never started, a page session `ps` whose brief is
// T2's, and a builder `b1` of the bundle T2, T4. Each pass's transcript stands under `<session>/subagents/`, its meta file beside
// it where `metas` gives one.
fn record_world(
    tag: &str,
    log: &[String],
    metas: &[(&str, &str, serde_json::Value)],
) -> (l7r_os::tempdir::Held<std::path::PathBuf>, super::super::Env) {
    let (d, env) = world(tag, log);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [ ] T1 one\n- [ ] T2 two\n- [x] T3 three\n- [ ] T4 four\n- [ ] T5 five\n",
    );
    put(
        &env.cwd,
        "specs/open/features/449-x/briefs/t2-checks.md",
        "# Brief - feature 449 bundle T2 (0229), session 2: check and apply\n",
    );
    let starts = ["T1", "T2", "T3", "T4"]
        .map(|t| {
            json!({"feature": "449-x", "task": t, "utc": "2026-11-22T16:16:21Z"}).to_string() + "\n"
        })
        .concat();
    put(&env.cwd, ".git/task-starts.jsonl", &starts);
    let brief = env
        .cwd
        .join("specs/open/features/449-x/briefs/t2-checks.md");
    // a brief whose first line names no task is read by its file name
    put(
        &env.cwd,
        "specs/open/features/449-x/briefs/t4-write.md",
        "# Brief - the shrine pages\n",
    );
    put(
        &env.cwd,
        ".git/page-sessions/index.txt",
        &format!(
            "old /nowhere/specs/open/features/1-y/briefs/t9-checks.md\nps {}\nps2 {}\n",
            brief.display(),
            env.cwd
                .join("specs/open/features/449-x/briefs/t4-write.md")
                .display()
        ),
    );
    let projects = d.join("home/.claude/projects/p");
    for (session, agent, meta) in metas {
        let sub = projects.join(session).join("subagents");
        put(
            &sub,
            &format!("agent-{agent}.jsonl"),
            &transcript(&json!("Run the check"), "CLEAR"),
        );
        if !meta.is_null() {
            put(&sub, &format!("agent-{agent}.meta.json"), &meta.to_string());
        }
    }
    (d, env)
}

#[test]
fn another_started_task_s_record_passes_are_its_own_and_the_landing_s_own_still_refuse() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let log = [
        pass("quote-check", "q1", "pass-q1 Run quote-check on the bundle /tmp/l7r-check/q-0229-quote-check-t2/MANIFEST.md (question 0229)", &json!({})),
        pass("record-format", "q2", "pass-q2 Run record-format on the bundle /tmp/l7r-check/q-0229-record-format/MANIFEST.md", &json!({})),
        pass("source-reader", "q3", "pass-q3 Run source-reader on the bundle", &json!({})),
        pass("modal-form", "q4", "pass-q4 Judge the four pop-ups", &json!({})),
        pass("impl-drift", "q5", "pass-q5 Judge the claims", &json!({})),
        pass("quote-check", "q6", "pass-q6 449 T5 quote-check", &json!({})),
        pass("record-format", "q7", "pass-q7 Run record-format", &json!({})),
        pass("impl-drift", "q8", "pass-q8 T1 claims re-check", &json!({})),
        pass("building-review", "q9", "pass-q9 449 T2 building-review", &json!({})),
        pass("source-reader", "q10", "pass-q10 Run source-reader", &json!({})),
    ];
    let metas = [
        ("main", "q1", json!(null)),
        (
            "ps",
            "q2",
            json!({"description": "record-format 0229", "spawnDepth": 1}),
        ),
        (
            "main",
            "q3",
            json!({"description": "449 T3: source-reader x", "spawnDepth": 1}),
        ),
        (
            "main",
            "b1",
            json!({"description": "449 bundle T2, T4: the record bundle", "spawnDepth": 1}),
        ),
        (
            "main",
            "q4",
            json!({"description": "Modal-form on four pop-ups", "spawnDepth": 2, "parentAgentId": "b1"}),
        ),
        (
            "main",
            "q5",
            json!({"description": "449 T1: impl-drift on the claims", "spawnDepth": 1}),
        ),
        (
            "main",
            "q7",
            json!({"description": "record-format 0217", "spawnDepth": 1}),
        ),
        ("main", "q9", json!(null)),
        (
            "ps2",
            "q10",
            json!({"description": "source-reader kuri", "spawnDepth": 1}),
        ),
    ];
    let (_d, env) = record_world("left-record", &log, &metas);
    let landing = [
        &L[..],
        &["--refuse", "--landing", "449-x", "--tasks", "T1 T9"],
    ]
    .concat();
    let got = cli(&args(&landing), &env);
    // T2's bundle-named, page-session and builder passes and its own-words one are T2's; T3 ticked, T5 never started, a pass naming
    // nothing, and the landing's own T1 (by its description, and bare) still refuse
    let owed = ["q1", "q2", "q3", "q4", "q5", "q6", "q7", "q8", "q9", "q10"]
        .map(|q| got.stderr.contains(&format!("pass-{q} ")));
    let want = [
        false, false, true, false, true, true, true, true, false, false,
    ];
    assert_eq!((got.code, owed), (1, want));
    let said = got.stdout.contains("the passes of 2 open task(s) left to their own landings and sessions (451 T147, T157), which write their rows: 449-x T2, 449-x T4");
    assert!(said, "{}", got.stdout);
    // the landing of T2 itself owes them all
    let own = cli(
        &args(&[&L[..], &["--refuse", "--landing", "449-x", "--tasks", "T2"]].concat()),
        &env,
    );
    let mine = ["q1", "q2", "q4", "q9"].map(|q| own.stderr.contains(&format!("pass-{q} ")));
    assert_eq!((own.code, mine), (1, [true; 4]));
}

// A page session's bundle carries its session's letter (`q-0123-quote-check-t2a`), read as a task never started (T2a). A source
// naming no started task gives way to the next: the page session's brief (`t2a-checks.md`, "feature 449 T2 and T4"), and the
// brief's own task where it names another than its file (`t2b-checks.md`, its first line naming T4). A pass naming T5, never
// started, with no page session, still refuses.
#[test]
fn a_page_session_pass_naming_its_session_letter_is_left_to_its_briefs_task() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let log = [
        pass("quote-check", "s1", "pass-s1 Run your check on the bundle: /tmp/l7r-check/q-0123-quote-check-t2a/MANIFEST.md", &json!({})),
        pass("quote-check", "s2", "pass-s2 Run your check on the bundle: /tmp/l7r-check/q-0116-quote-check-t2b/MANIFEST.md", &json!({})),
        pass("quote-check", "s3", "pass-s3 Run your check on the bundle: /tmp/l7r-check/q-0116-quote-check-t5/MANIFEST.md", &json!({})),
    ];
    let metas = [
        (
            "psa",
            "s1",
            json!({"description": "quote-check 0123", "spawnDepth": 1}),
        ),
        (
            "psb",
            "s2",
            json!({"description": "quote-check 0116", "spawnDepth": 1}),
        ),
        (
            "main",
            "s3",
            json!({"description": "quote-check 0116", "spawnDepth": 1}),
        ),
    ];
    let (_d, env) = record_world("left-letter", &log, &metas);
    for (name, head) in [
        (
            "t2a-checks.md",
            "# Brief - feature 449 T2 and T4.5 (0123), session 2: check and apply\n",
        ),
        (
            "t2b-checks.md",
            "# Brief - feature 449 T4 and the 0116 pointer, session 2: check and apply\n",
        ),
    ] {
        put(
            &env.cwd,
            &format!("specs/open/features/449-x/briefs/{name}"),
            head,
        );
    }
    let index = env.cwd.join(".git/page-sessions/index.txt");
    let more: String = [("psa", "t2a-checks.md"), ("psb", "t2b-checks.md")]
        .map(|(sid, name)| {
            let brief = env.cwd.join("specs/open/features/449-x/briefs").join(name);
            format!("{sid} {}\n", brief.display())
        })
        .concat();
    let text = std::fs::read_to_string(&index).unwrap() + &more;
    std::fs::write(&index, text).unwrap();
    let got = cli(
        &args(&[&L[..], &["--refuse", "--landing", "451-y", "--tasks", "T9"]].concat()),
        &env,
    );
    let owed = ["s1", "s2", "s3"].map(|q| got.stderr.contains(&format!("pass-{q} ")));
    assert_eq!((got.code, owed), (1, [false, false, true]));
    assert!(
        got.stdout
            .contains("which write their rows: 449-x T2, 449-x T4"),
        "{}",
        got.stdout
    );
}

// A brief that opens with a page-load comment and is named by its session step (`s1-write.md`, `c1-check.md`). Its heading below
// the comment names its task (`x1-write.md`, T4), else the line of tasks.md whose session tokens follow its id (`T2 S1+C1:`). A
// session no line names (`a1-write.md`), and a mention of `s1-write.md` in another line's text (T5's), still refuse.
#[test]
fn a_page_session_brief_named_by_its_step_is_left_to_the_task_naming_its_session() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let log = ["sa", "sb", "sc", "sd"].map(|q| {
        pass(
            "quote-check",
            q,
            &format!("pass-{q} Run your check on the bundle: /tmp/l7r-check/q-0359-quote-check/MANIFEST.md"),
            &json!({}),
        )
    });
    let meta = json!({"description": "quote-check 0359", "spawnDepth": 1});
    let metas = [
        ("pss", "sa", meta.clone()),
        ("psc", "sb", meta.clone()),
        ("psx", "sc", meta.clone()),
        ("psn", "sd", meta),
    ];
    let (_d, env) = record_world("left-step", &log, &metas);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [ ] T1 one\n- [ ] T2 S1+C1: teapots (D1)\n- [x] T3 three\n- [ ] T4 four\n- [ ] T5 the briefs a1-write.md, in the shape of s1-write.md: S1\n",
    );
    let briefs = [
        ("pss", "s1-write.md", "<!-- page-load: kind=assertions -->\n# Brief - feature 449, teapots. Session S1: write\n"),
        ("psc", "c1-check.md", "<!-- page-load: kind=check -->\n# Brief - feature 449, session C1: check and apply\n"),
        ("psx", "x1-write.md", "<!-- page-load: kind=assertions -->\n# Brief - feature 449 T4, session X1: write\n"),
        ("psn", "a1-write.md", "<!-- page-load: kind=assertions -->\n# Brief - feature 449, session A1: write\n"),
    ];
    let index = env.cwd.join(".git/page-sessions/index.txt");
    let mut text = std::fs::read_to_string(&index).unwrap();
    for (sid, name, body) in briefs {
        put(
            &env.cwd,
            &format!("specs/open/features/449-x/briefs/{name}"),
            body,
        );
        let brief = env.cwd.join("specs/open/features/449-x/briefs").join(name);
        let _ = writeln!(text, "{sid} {}", brief.display());
    }
    std::fs::write(&index, text).unwrap();
    let got = cli(
        &args(&[&L[..], &["--refuse", "--landing", "451-y", "--tasks", "T9"]].concat()),
        &env,
    );
    let owed = ["sa", "sb", "sc", "sd"].map(|q| got.stderr.contains(&format!("pass-{q} ")));
    assert_eq!((got.code, owed), (1, [false, false, false, true]));
    assert!(
        got.stdout
            .contains("which write their rows: 449-x T2, 449-x T4"),
        "{}",
        got.stdout
    );
}

// A recorded plan review of an open task (a `- [ ]` line) is its own landing's row: an unrelated push's `--write-plan-reviews`
// writes none of it, the listing and a commit's notice name it as left (never as one for `WRITE=`, which refuses it), and the
// landing of that task writes it. That of a task with no open line (ticked, withdrawn, absent) is the next push's.
#[test]
fn an_open_task_s_recorded_plan_review_is_its_own_landing_s_and_no_other_push_s() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let subject = "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T2 (a decision";
    let gone = "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T7 (a decision";
    let (d, env) = world("t231", &[review("r1", subject), review("r7", gone)]);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [ ] T2 two\n",
    );
    let sub = d.join("home/.claude/projects/p/s/subagents");
    put(
        &sub,
        "agent-r1.jsonl",
        &transcript(&json!(subject), "CLEAR recorded for T2"),
    );
    // a row answers its pass by its check and cost cells, so T7's run costs more than T2's
    let t7 = transcript(&json!(gone), "CLEAR recorded for T7").replace("1650", "2650");
    put(&sub, "agent-r7.jsonl", &t7);
    let left = "ledger-owed: the passes of 1 open task(s) left to their own landings and sessions (451 T147, T157), which write their rows: 449-x T2\n";
    // an unrelated push (sync-with-main's write, no landing): T7's row written, T2's left
    let push = cli(&args(&[&L[..], &["--write-plan-reviews"]].concat()), &env);
    assert_eq!(
        push.stdout,
        format!("ledger-owed: 1 plan review row(s) written\n{left}")
    );
    let rows = std::fs::read_to_string(env.cwd.join(".tooling/logs/review-ledger.md")).unwrap();
    assert!(rows.contains("CLEAR recorded for T7") && !rows.contains("CLEAR recorded for T2"));
    // the listing and the commit's notice: T2's review is left, never offered to WRITE=
    for brief in [&[][..], &["--brief"][..]] {
        let listed = cli(&args(&[&L[..], brief].concat()), &env);
        let said = format!("{}{}", listed.stdout, listed.stderr);
        assert_eq!(listed.code, 0);
        assert!(said.starts_with(left));
        assert!(!said.contains("have no row"));
    }
    // the check of another landing leaves T2's review too, and a push that names none refuses on it
    let other = ["--refuse", "--landing", "449-x", "--tasks", "T5"];
    let check = cli(&args(&[&L[..], &other].concat()), &env);
    assert_eq!((check.code, check.stdout.as_str()), (0, left));
    assert_eq!(cli(&args(&[&L[..], &["--refuse"]].concat()), &env).code, 1);
    // T2's own landing writes it, once
    let landing = [
        &L[..],
        &[
            "--write-plan-reviews",
            "--landing",
            "449-x",
            "--tasks",
            "T2",
        ],
    ]
    .concat();
    let own = cli(&args(&landing), &env);
    assert_eq!(own.stdout, "ledger-owed: 1 plan review row(s) written\n");
    let rows = std::fs::read_to_string(env.cwd.join(".tooling/logs/review-ledger.md")).unwrap();
    assert_eq!(rows.matches("CLEAR recorded for T2").count(), 1);
}

// A recorded plan review no landing is left to write (its task has no open line) is listed as the next filing's to write, never
// offered to `WRITE=`, which refuses it.
#[test]
fn a_recorded_plan_review_no_landing_writes_is_listed_as_the_next_push_s() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let gone = "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T7 (a decision";
    let (d, env) = world("t231-push", &[review("r7", gone)]);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [x] T7 seven\n",
    );
    let sub = d.join("home/.claude/projects/p/s/subagents");
    put(
        &sub,
        "agent-r7.jsonl",
        &transcript(&json!(gone), "CLEAR recorded for T7"),
    );
    let listed = cli(&args(&[&L[..], &["--brief"]].concat()), &env);
    assert_eq!(
        (listed.code, listed.stdout.as_str()),
        (0, "ledger-owed: 1 recorded plan review row(s) the next filing writes (make file-staged's --write-plan-reviews, 486 T09; 451 T231)\n")
    );
}

// A started task's pass is left to its landing only while the task has an open line (`- [ ] T<n>`) in its feature's `tasks.md`. A
// task ticked as withdrawn, one ticked as built inside another and one whose line is gone (renumbered, or never filed here) have no
// landing left to write the row, so each pass is owed here, as an untied one is.
#[test]
fn a_started_task_with_no_open_line_leaves_no_check_pass_to_a_landing() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let log = [
        pass(
            "quote-check",
            "w6",
            "pass-w6 449 T6 quote-check",
            &json!({}),
        ),
        pass(
            "quote-check",
            "w7",
            "pass-w7 449 T7 quote-check",
            &json!({}),
        ),
        pass(
            "quote-check",
            "w8",
            "pass-w8 449 T8 quote-check",
            &json!({}),
        ),
        pass(
            "quote-check",
            "w2",
            "pass-w2 449 T2 quote-check",
            &json!({}),
        ),
    ];
    let (_d, env) = world("t311", &log);
    let lines = "- [ ] T1 one\n- [ ] T2 two\n- [x] T6 six Withdrawn 2026-11-27: filed by mistake\n- [x] T7 seven built inside T1\n";
    put(&env.cwd, "specs/open/features/449-x/tasks.md", lines);
    let starts = ["T1", "T2", "T6", "T7", "T8"]
        .map(|t| {
            json!({"feature": "449-x", "task": t, "utc": "2026-11-27T09:00:00Z"}).to_string() + "\n"
        })
        .concat();
    put(&env.cwd, ".git/task-starts.jsonl", &starts);
    let landing = [&L[..], &["--refuse", "--landing", "449-x", "--tasks", "T1"]].concat();
    let got = cli(&args(&landing), &env);
    let owed = ["w6", "w7", "w8", "w2"].map(|q| got.stderr.contains(&format!("pass-{q} ")));
    assert_eq!((got.code, owed), (1, [true, true, true, false]));
    let said = got.stdout.contains("the passes of 1 open task(s) left to their own landings and sessions (451 T147, T157), which write their rows: 449-x T2\n");
    assert!(said, "{}", got.stdout);
}

// `make ledger-owed WRITE=` (`--write <place> --by-hand`, no landing) leaves another open task's plan review to that task's landing
// or hand-in, which writes it in its own tree: written here too, one pass would stand in the ledger under two `acted on` cells. It
// still writes a pass no open task holds.
#[test]
fn a_write_by_hand_leaves_another_open_task_s_plan_review() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let subject = "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T2 (a decision";
    let log = [
        review("r2", subject),
        pass("message-check", "m1", "guard-messages", &json!({})),
    ];
    let (d, env) = world("t166-by-hand", &log);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [ ] T2 two\n",
    );
    let sub = d.join("home/.claude/projects/p/s/subagents");
    put(
        &sub,
        "agent-r2.jsonl",
        &transcript(&json!(subject), "CLEAR"),
    );
    let by_hand = [
        &L[..],
        &["--write", ".tooling/logs/guard-messages.tsv", "--by-hand"],
    ]
    .concat();
    let wrote = cli(&args(&by_hand), &env);
    assert_eq!(wrote.code, 0);
    assert!(wrote
        .stdout
        .contains("1 pass(es) left to their own landings and sessions (449-x T2)"));
    let rows = std::fs::read_to_string(env.cwd.join(".tooling/logs/review-ledger.md")).unwrap();
    assert!(rows.contains("| message-check | guard-messages |") && !rows.contains("task T2"));
}

// A pass the costing served from its kept cost has its transcript named there, so a second notice lists no transcripts: with their
// directory no longer listable, the second run says what the first said.
#[test]
fn a_second_notice_finds_its_transcripts_by_the_kept_costs() {
    use std::os::unix::fs::PermissionsExt as _;
    let plan = "MODE 4: PLAN REVIEW of feature 449-x task T5";
    let log = [
        pass("spec-fidelity", "a3", plan, &json!({})),
        pass("impl-drift", "q5", "pass-q5 Judge the claims", &json!({})),
        pass(
            "record-format",
            "q7",
            "pass-q7 Run record-format",
            &json!({}),
        ),
    ];
    let metas = [
        (
            "main",
            "q5",
            json!({"description": "449 T1: impl-drift on the claims", "spawnDepth": 1}),
        ),
        ("main", "q7", json!(null)),
    ];
    let (d, env) = record_world("t322-kept", &log, &metas);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [ ] T1 one\n- [x] T5 five\n",
    );
    let brief = args(&[&L[..], &["--brief"]].concat());
    let first = cli(&brief, &env);
    assert!(
        first.stdout.contains("1 recorded plan review row(s)")
            && first.stdout.contains("449-x T1")
            && first.stdout.contains("pass-q7 "),
        "{}",
        first.stdout
    );
    let projects = d.join("home/.claude/projects");
    let mode =
        |m: u32| std::fs::set_permissions(&projects, std::fs::Permissions::from_mode(m)).unwrap();
    mode(0o100);
    let again = cli(&brief, &env);
    mode(0o755);
    assert_eq!(again.stdout, first.stdout);
}

// Whether a plan review's reply quotes its recorded verdict is read once and kept with its cost (`"quoted"` in its kept entry), so
// a later notice reads no reply while its transcript's size and mtime hold.
#[test]
fn a_plan_review_s_quoted_verdict_is_kept_with_its_cost() {
    let gone = "MODE 4: PLAN REVIEW of one task's section - feature 449-x, task T7 (a decision";
    let (d, env) = world("t336-quoted", &[review("r7", gone)]);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [x] T7 seven\n",
    );
    let sub = d.join("home/.claude/projects/p/s/subagents");
    put(
        &sub,
        "agent-r7.jsonl",
        &transcript(&json!(gone), "CLEAR recorded for T7"),
    );
    let brief = args(&[&L[..], &["--brief"]].concat());
    let first = cli(&brief, &env);
    let said = &first.stdout;
    assert!(said.contains("1 recorded plan review row(s)"), "{said}");
    let kept: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(env.cwd.join(".git/l7r-cache/ledger-settled.json")).unwrap(),
    )
    .unwrap();
    let quoted = &kept["r7#0#spec-fidelity#5 s"]["quoted"];
    assert_eq!(quoted, &json!(true), "{kept}");
    // the reply's words changed under the same size and mtime: the kept reading stands, no reply read
    let file = sub.join("agent-r7.jsonl");
    let when = std::fs::metadata(&file).unwrap().modified().unwrap();
    put(
        &sub,
        "agent-r7.jsonl",
        &transcript(&json!(gone), "CLEAR xxxxxxxx for T7"),
    );
    std::fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(when)
        .unwrap();
    assert_eq!(cli(&brief, &env).stdout, first.stdout);
}

// A pass naming a task by its old reference is that task's where it stands now, its old feature's directory gone: a plan review by
// the slug its dispatch named (`feature 300-old, task T9`, the map moving it to 449 T2) and any other pass by the number `whose.rs`
// reads (`300 T8` to 449 T3, started there by its brief's new reference), each left to its own landing. One the map moved to a
// number no directory holds (301 T1 to 777 T1) stays owed here.
#[test]
fn a_pass_naming_a_moved_task_is_left_to_the_task_where_it_stands_now() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let log = [
        review(
            "r1",
            "MODE 4: PLAN REVIEW of one task's section - feature 300-old, task T9 (a decision",
        ),
        pass(
            "quote-check",
            "q1",
            "pass-q1 300 T8 quote-check",
            &json!({}),
        ),
        review(
            "r2",
            "MODE 4: PLAN REVIEW of one task's section - feature 301-old, task T1 (a decision",
        ),
    ];
    let (_d, env) = world("left-moved", &log);
    put(
        &env.cwd,
        "specs/open/features/449-x/tasks.md",
        "- [ ] T2 two\n- [ ] T3 three\n",
    );
    let start = json!({"feature": "449-x", "task": "T3", "utc": "2026-12-17T10:00:00Z"});
    put(&env.cwd, ".git/task-starts.jsonl", &format!("{start}\n"));
    let map =
        "300 T9\t449 T2\t2026-12-17\n300 T8\t449 T3\t2026-12-17\n301 T1\t777 T1\t2026-12-17\n";
    put(&env.cwd, l7r_records::features::moved::MAP, map);
    let other = ["--refuse", "--landing", "449-x", "--tasks", "T5"];
    let got = cli(&args(&[&L[..], &other].concat()), &env);
    assert!(got.stdout.contains("left to their own landings and sessions (451 T147, T157), which write their rows: 449-x T2, 449-x T3"), "{}", got.stdout);
    assert_eq!(got.code, 1);
    assert!(
        got.stderr.contains("ledger-owed: 1 check pass(es)")
            && got.stderr.contains("feature 301-old, task T1"),
        "{}",
        got.stderr
    );
}

// Catches a plan review of a task that became a standalone one owed by every landing: its directory is on no list of the features.
#[test]
fn a_pass_naming_a_task_now_standalone_is_left_to_it() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let log = [review(
        "r1",
        "MODE 4: PLAN REVIEW of one task's section - feature 300-old, task T9 (a decision",
    )];
    let (_d, env) = world("left-standalone", &log);
    let task = "---\nid: S7\ntitle: x\n---\n\ntext\n";
    put(&env.cwd, "specs/open/standalone-tasks/S7.md", task);
    let map = "300 T9\tS7\t2026-12-25\n";
    put(&env.cwd, l7r_records::features::moved::MAP, map);
    let other = ["--refuse", "--landing", "449-x", "--tasks", "T5"];
    let got = cli(&args(&[&L[..], &other].concat()), &env);
    assert!(got.stdout.contains("standalone-tasks S7"), "{}", got.stdout);
    assert_eq!(got.code, 0, "{}", got.stderr);
}
