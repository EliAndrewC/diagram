// `ledger-owed` end to end over a scratch repository, its pass log, a projects directory of transcripts and a gate tree whose usage
// log records a write; `world` is shared with the submodules' tests.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::super::tests::{dir, gits, held, put};
use super::{cli, passes_cli, resolve, Env};

mod recipe;

pub(super) const HEAD: &str = "## Review checks, measured (feature 294 on)\n\n| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n";

pub(super) fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

// A transcript of one return: `prompt`, then a reply of `reply` 12 seconds on with 1,650 output tokens over two streamed lines.
pub(super) fn transcript(prompt: &serde_json::Value, reply: &str) -> String {
    [
        json!({"type": "user", "timestamp": "2026-11-01T00:00:00Z", "message": {"role": "user", "content": prompt}}),
        json!({"requestId": "r", "timestamp": "2026-11-01T00:00:07Z", "message": {"usage": {"input_tokens": 1000, "output_tokens": 1}, "content": [{"type": "text", "text": reply}]}}),
        json!({"requestId": "r", "timestamp": "2026-11-01T00:00:12Z", "message": {"usage": {"input_tokens": 1000, "output_tokens": 1650}, "content": [{"type": "text", "text": reply}]}}),
    ]
    .iter()
    .map(ToString::to_string)
    .collect::<Vec<_>>()
    .join("\n")
}

// A log line read as the log reader reads it: every value its `str()`.
pub(super) fn as_pass(line: &str) -> super::Pass {
    serde_json::from_str::<serde_json::Value>(line)
        .unwrap()
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), json!(crate::record::bundle::py_str(v))))
        .collect()
}

// A pass's log line.
pub(super) fn pass(check: &str, agent: &str, subject: &str, extra: &serde_json::Value) -> String {
    let mut v = json!({"date": "2026-11-01", "check": check, "subject": subject, "agent": agent, "segment": 0, "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
    for (k, x) in extra.as_object().unwrap() {
        v[k] = x.clone();
    }
    v.to_string()
}

// The scratch world: `<d>/repo` (a repository with its ledger, the feature's records and the pass log), `<d>/tree` (the gate's tree,
// a repository), `<d>/home/.claude/projects` (the transcripts).
pub(super) fn world(tag: &str, log: &[String]) -> (karo_os::tempdir::Held<PathBuf>, Env) {
    let d = dir(&format!("ledger-{tag}"));
    let (repo, tree) = (d.join("repo"), d.join("tree"));
    for r in [&repo, &tree] {
        std::fs::create_dir_all(r).unwrap();
        held(r);
    }
    put(&repo, ".tooling/logs/review-ledger.md", HEAD);
    karo_records::features::testkit::review(&repo.join("specs/open/features/449-x"), &json!({"tasks": {"T6": {"reviewed": "2026-11-01"}}, "blocks": {"b": {"reviewed": "2026-11-02"}, "c": 1}}).to_string());
    put(
        &repo,
        "specs/open/features/449-x/implementation-check.md",
        "- 0094: a claim\n",
    );
    put(
        &repo,
        "specs/open/features/449-x/briefs/a.md",
        "SECTION=0077\n",
    );
    put(
        &repo,
        concat!("research/questions/", "0094-a.html"),
        "cites smith-1990",
    );
    put(
        &repo,
        ".tooling/feature.json",
        r#"{"feature_directory": "specs/open/features/449-x"}"#,
    );
    put(
        &repo,
        "sheet.md",
        "| feature | questions |\n| 449 | 0123 |\n",
    );
    put(
        &repo,
        ".git/check-passes.jsonl",
        &format!("{}\n", log.join("\n")),
    );
    let sub = d.join("home/.claude/projects/p/s/subagents");
    put(
        &sub,
        "agent-a1.jsonl",
        &transcript(&json!("Check /tmp/karo-check/q1/ please"), "PASS - fine"),
    );
    put(
        &sub,
        "agent-a3.jsonl",
        &transcript(
            &json!("MODE 4: PLAN REVIEW of feature 449-x task T5"),
            "CLEAR recorded for T5",
        ),
    );
    put(
        &sub,
        "workflows/run/agent-w1.jsonl",
        &transcript(
            &json!([{"type": "text", "text": "bundle specs/open/features/449-x/b"}]),
            "x",
        ),
    );
    let env = Env {
        cwd: repo.clone(),
        tree,
        home: d.join("home").to_string_lossy().into_owned(),
        cache_off: false,
        claims_sheet: Some("sheet.md".to_owned()),
        lane: super::Lane::default(),
    };
    (d, env)
}

fn ledger(env: &Env) -> String {
    std::fs::read_to_string(env.cwd.join(".tooling/logs/review-ledger.md")).unwrap()
}

fn usage_lines(env: &Env) -> String {
    std::fs::read_to_string(env.tree.join(".git/tool-usage.jsonl")).unwrap_or_default()
}

const L: [&str; 2] = ["--ledger", ".tooling/logs/review-ledger.md"];

#[test]
fn the_owed_passes_are_reported_refused_and_kept() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
    let log = [
        pass(
            "quote-check",
            "a1",
            "Check /tmp/karo-check/q1/ please",
            &json!({}),
        ),
        pass("glyph-check", "", "no agent", &json!({"segment": null})),
        "not json".to_owned(),
    ];
    let (_d, env) = world("report", &log);
    let got = cli(&args(&L), &env);
    assert_eq!(got.code, 0);
    assert!(got
        .stdout
        .starts_with("ledger-owed: 2 check pass(es) have no row"));
    assert!(got.stdout.contains("| 2026-11-01 | quote-check | Check /tmp/karo-check/q1/ please | ? | ? | ? | ? | ? | 12 s | 1k in (0k cached) / 1.6k out |"));
    // a commit's notice: one line, the count and the two commands, no row
    let brief = cli(&args(&[&L[..], &["--brief"]].concat()), &env);
    assert_eq!(brief.code, 0);
    let rows = got
        .stdout
        .lines()
        .filter(|l| l.starts_with("  | "))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 2);
    assert_eq!(brief.stdout, "ledger-owed: 2 check pass(es) have no row in the review ledger: `make ledger-owed` lists them, WRITE=\"<where you recorded what you did>\" writes them\n");
    // a refusal's brief: the count, the first row and the command that lists the rest; the fix and the escape in full
    let refusal = cli(&args(&[&L[..], &["--refuse", "--brief"]].concat()), &env).stderr;
    assert!(refusal.contains(rows[0]) && !refusal.contains(rows[1]));
    assert!(
        refusal.contains("`make ledger-owed` lists all 2") && refusal.contains("LEDGER_ROWS_OK")
    );
    let kept =
        std::fs::read_to_string(env.cwd.join(".git/karo-cache/ledger-settled.json")).unwrap();
    assert!(kept.contains("\"a1#0#quote-check#5 s\": {\"path\": "));
    let refused = cli(&args(&[&L[..], &["--refuse"]].concat()), &env);
    assert_eq!((refused.code, refused.stdout.as_str()), (1, ""));
    assert!(refused.stderr.contains("LEDGER_ROWS_OK"));
    put(&env.cwd, ".tooling/logs/review-ledger.md", &format!("{HEAD}| 2026-11-01 | quote-check | s | PASS | - | nothing | - | nothing | 12 s | 1k in (0k cached) / 1.6k out |\n| 2026-11-01 | glyph-check | s | PASS | - | nothing | - | nothing | 5 s | 1k in (0k cached) / 0.5k out |\n"));
    assert_eq!(cli(&args(&L), &env).stdout, "");
    let passes: serde_json::Value = serde_json::from_str(&passes_cli(&[], &env).stdout).unwrap();
    assert_eq!(passes[0]["wall"], json!("12 s"));
}

#[test]
fn a_write_traces_its_passes_to_the_feature_and_records_the_step() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let log = [
        pass(
            "quote-check",
            "a1",
            "Check /tmp/karo-check/q1/ please",
            &json!({}),
        ),
        pass(
            "quote-check",
            "w1",
            "[Workflow harness - computed task] x",
            &json!({}),
        ),
        pass(
            "quote-check",
            "zz",
            "question 0123 here",
            &json!({"wall": "6 s"}),
        ),
        pass(
            "quote-check",
            "zz",
            "about feature 500-other",
            &json!({"segment": 1, "wall": "7 s"}),
        ),
    ];
    // a1's logged wall differs from w1's, so w1's row does not answer a1 by a1's logged cells
    let mut log = log;
    log[0] = log[0].replace("\"wall\":\"5 s\"", "\"wall\":\"4 s\"");
    let (_d, env) = world("write", &log);
    let got = cli(
        &args(&[&L[..], &["--write", "specs/open/features/449-x/checks.md"]].concat()),
        &env,
    );
    assert_eq!(got.stdout, "ledger-owed: 2 row(s) written for feature 449; 2 pass(es) not traced to it stay owed for the feature that ran them\n");
    // a pass logged under the harness's frame line is written under its unit's own task
    assert!(ledger(&env).contains("| 2026-11-01 | quote-check | bundle specs/open/features/449-x/b | see reply | - | judgment | - | applied or filed as specs/open/features/449-x/checks.md records | 5 s |"));
    assert!(usage_lines(&env)
        .contains("\"tool\": \"ledger-owed-write\", \"kind\": \"step\", \"outcome\": \"changed\""));
    let all = cli(&args(&[&L[..], &["--write", "the brief"]].concat()), &env);
    assert_eq!(
        all.stdout,
        "ledger-owed: 2 row(s) written for every session\n"
    );
    assert!(ledger(&env).contains("| q1 | PASS | PASS - fine | nothing |"));
    let none = cli(
        &args(&[&L[..], &["--write", "x", "--session", "s"]].concat()),
        &env,
    );
    assert_eq!(none.stdout, "ledger-owed: 0 row(s) written for s\n");
    assert!(usage_lines(&env).contains("\"outcome\": \"unchanged\""));
}

#[test]
fn a_sessions_write_takes_only_its_own_agents() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let log = [
        pass("quote-check", "a1", "one", &json!({})),
        pass("quote-check", "gone", "two", &json!({})),
    ];
    let (_d, env) = world("session", &log);
    let got = cli(
        &args(
            &[
                &L[..],
                &["--write", "specs/open/features/449-x/b", "--session", "s"],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(got.stdout, "ledger-owed: 1 row(s) written for s; 1 pass(es) not traced to it stay owed for the feature that ran them\n");
}

// A check-wave unit is its launching session's. A Workflow agent's transcript sits under `<session>/subagents/workflows/<run>/`, and its
// reply is the result line of the run's journal (the transcript ends in a `StructuredOutput` call). So a session's write takes its own
// wave's units, each row's place (the unit's label, its bundle), verdict and first line from the journal, and leaves another session's
// wave owed. Its cost cells stay the logged ones, since the costing finds no wave transcript: with other cells, a pass would no longer
// be answered by the wave row already written for it.
#[test]
fn a_sessions_write_takes_its_own_check_wave_units_from_the_journal() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let framing = "[Workflow harness \u{2014} computed task] The task text below was computed at runtime by a workflow script.";
    let log = [
        pass("impl-drift", "w2", framing, &json!({})),
        pass("impl-drift", "w3", framing, &json!({"wall": "6 s"})),
    ];
    let (d, env) = world("wave", &log);
    let projects = d.join("home/.claude/projects/p");
    let unit = json!({"label": "claims-rust-a-rs", "verdict": "IN-STEP 9, DRIFTED 1", "text": "impl-drift: 10 claims - IN-STEP 9, DRIFTED 1; UNCLAIMED 0\n\nVERDICT a.rs::f#x DRIFTED - off"});
    let journal = [
        json!({"type": "launched"}),
        json!({"type": "started", "agentId": "w2", "label": "a-rs", "phase": "Checks"}),
        json!({"type": "result", "agentId": "w2", "result": unit}),
    ]
    .iter()
    .map(ToString::to_string)
    .collect::<Vec<_>>()
    .join("\n");
    put(
        &projects,
        "s/subagents/workflows/wf_r/journal.jsonl",
        &journal,
    );
    put(
        &projects,
        "s/subagents/workflows/wf_r/agent-w2.jsonl",
        &transcript(&json!("unit"), ""),
    );
    put(
        &projects,
        "t/subagents/workflows/wf_q/agent-w3.jsonl",
        &transcript(&json!("unit"), ""),
    );
    let got = cli(
        &args(&[&L[..], &["--write", "the claims index", "--session", "s"]].concat()),
        &env,
    );
    let said = "ledger-owed: 1 row(s) written for s; 1 pass(es) not traced to it stay owed for the feature that ran them\n";
    assert_eq!(got.stdout, said);
    let row = "| 2026-11-01 | impl-drift | claims-rust-a-rs | findings | impl-drift: 10 claims - IN-STEP 9, DRIFTED 1; UNCLAIMED 0 | judgment | - | applied or filed as the claims index records | 5 s |";
    let written = ledger(&env);
    assert!(written.contains(row), "{written}");
    let other = cli(
        &args(&[&L[..], &["--write", "x", "--session", "t"]].concat()),
        &env,
    );
    assert_eq!(other.stdout, "ledger-owed: 1 row(s) written for t\n");
}

#[test]
fn a_plan_review_that_recorded_itself_gets_its_row() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let log = [
        pass(
            "spec-fidelity",
            "a3",
            "MODE 4: PLAN REVIEW of feature 449-x task T5",
            &json!({}),
        ),
        pass(
            "spec-fidelity",
            "zz",
            "MODE 4: PLAN REVIEW of feature 449-x task T6",
            &json!({}),
        ),
        pass(
            "spec-fidelity",
            "zz",
            "MODE 4: PLAN REVIEW of feature 449-x blocks",
            &json!({"segment": 1}),
        ),
        pass("quote-check", "a1", "not a plan review", &json!({})),
    ];
    let (_d, env) = world("plan", &log);
    let got = cli(&args(&[&L[..], &["--write-plan-reviews"]].concat()), &env);
    assert_eq!(got.stdout, "ledger-owed: 2 plan review row(s) written\n");
    assert!(ledger(&env).contains("| CLEAR | CLEAR recorded for T5 | nothing | - | applied or filed as the plan-verdict record (make plan-verdict) records |"));
    let again = cli(&args(&[&L[..], &["--write-plan-reviews"]].concat()), &env);
    assert_eq!(again.stdout, "ledger-owed: 0 plan review row(s) written\n");
}

// A hand-in asks for both writes in one run: the plan reviews' rows, then what they leave owed, each pass once.
#[test]
fn one_run_writes_the_plan_reviews_and_what_they_leave_owed() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let review = "MODE 4: PLAN REVIEW of feature 449-x task T5";
    let log = [
        pass("spec-fidelity", "a3", review, &json!({})),
        pass("quote-check", "a1", "not a plan review", &json!({})),
    ];
    let both = ["--write-plan-reviews", "--write", "dev/x"];
    let (_d, env) = world("both-writes", &log);
    let got = cli(&args(&[&L[..], &both].concat()), &env);
    assert_eq!(got.stdout, "ledger-owed: 1 plan review row(s) written\nledger-owed: 1 row(s) written for every session\n");
    let text = ledger(&env);
    assert_eq!(text.matches("CLEAR recorded for T5").count(), 1, "{text}");
    assert_eq!(text.matches("| quote-check |").count(), 1, "{text}");
    // and as two runs write them
    let (_e, apart) = world("both-apart", &log);
    for one in [&both[..1], &both[1..]] {
        assert_eq!(cli(&args(&[&L[..], one].concat()), &apart).code, 0);
    }
    assert_eq!(text, ledger(&apart));
    let again = cli(&args(&[&L[..], &both].concat()), &env);
    assert!(
        again
            .stdout
            .starts_with("ledger-owed: 0 plan review row(s) written\n"),
        "{}",
        again.stdout
    );
    assert_eq!(text, ledger(&env));
}

// What an owed pass's transcript says of whose it is is kept, so the next run opens it no more: with every transcript gone, a pass whose
// prompt names the feature past its subject's cut is still traced to it.
#[test]
fn a_pass_left_owed_is_traced_again_without_its_transcript() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let cut = format!("a check {}", "of many words ".repeat(8));
    let log = [pass("quote-check", "f1", &cut, &json!({}))];
    let (d, env) = world("facts-kept", &log);
    let sub = d.join("home/.claude/projects/p/s/subagents");
    let prompt = format!("{cut} for feature 449 T5");
    put(&sub, "agent-f1.jsonl", &transcript(&json!(prompt), "done"));
    let write = |of: &str| {
        let at = format!("specs/open/features/{of}/ (x)");
        let landing = ["--write", &at, "--landing", of, "--tasks", "T9"];
        cli(&args(&[&L[..], &landing].concat()), &env)
    };
    let other = write("450-y");
    let left = "ledger-owed: 0 row(s) written for feature 450; 1 pass(es) not traced to it stay owed for the feature that ran them\n";
    assert_eq!(other.stdout, left, "{}", other.stderr);
    std::fs::remove_dir_all(&sub).unwrap();
    assert_eq!(write("450-y").stdout, left);
    let mine = write("449-x").stdout;
    let one = "1 row(s) written for feature 449";
    assert!(mine.contains(one), "{mine}");
}

// A plan review's row names every task it judged, each with its kind, read off its bundle's name in the whole prompt: the logged
// subject is cut at 100 characters and names no task of a block review. A CLEAR is no finding, a BLOCKED one.
#[test]
fn a_plan_review_s_row_names_its_tasks_and_their_kinds() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let one = "MODE 4: PLAN REVIEW of one task's section - feature 449-long-enough-to-be-cut-short-at-eighty, task T8 (a";
    let blocks = "MODE 4: PLAN REVIEW of 2 changed block(s) of feature 449-long-enough-to-be-cut-short-at-eighty's plan";
    let plan = "MODE 4: PLAN REVIEW of 1 changed block(s) of feature 449-long-enough-to-be-cut-short-at-eighty's plan";
    let log = [
        pass("spec-fidelity", "b1", blocks, &json!({})),
        pass("spec-fidelity", "b2", one, &json!({"wall": "6 s"})),
        pass("spec-fidelity", "b3", plan, &json!({"wall": "7 s"})),
    ];
    let (d, env) = world("plan-kinds", &log);
    let feature = "specs/open/features/449-long-enough-to-be-cut-short-at-eighty";
    task_files(&env.cwd.join(feature), "- [x] T5 [kind: local/tooling] a fix\n- [x] T07 no tag\n- [x] T8 [kind: docs/map] a page\n");
    let sub = d.join("home/.claude/projects/p/s/subagents");
    let said = |name: &str, subject: &str, bundle: &str, reply: &str| {
        let prompt = format!(
            "{subject}, on its bundle: read /tmp/karo-check/plan-449-long-enough-to-be-cut-short-at-eighty-{bundle}/MANIFEST.md and"
        );
        put(&sub, name, &transcript(&json!(prompt), reply));
    };
    let (clear, blocked) = ("CLEAR recorded for 2", "BLOCKED recorded for T8");
    said("agent-b1.jsonl", blocks, "blocks-T07-T5-0a1b2c3d", clear);
    said("agent-b2.jsonl", one, "T8-0a1b2c3d", blocked);
    said("agent-b3.jsonl", plan, "blocks-plan-0a1b2c3d", clear);
    let got = cli(&args(&[&L[..], &["--write-plan-reviews"]].concat()), &env);
    assert_eq!(got.stdout, "ledger-owed: 3 plan review row(s) written\n");
    let rows = ledger(&env);
    let named = "MODE 4: PLAN REVIEW - feature 449-long-enough-to-be-cut-short-at-eighty";
    for want in [
        format!("| {named}, task T07 (449 T07, untagged); feature 449-long-enough-to-be-cut-short-at-eighty, task T5 (449 T5, local/tooling) | CLEAR | CLEAR recorded for 2 | nothing |"),
        format!("| {named}, task T8 (449 T8, docs/map) | BLOCKED | BLOCKED recorded for T8 | judgment |"),
        format!("| {named}, no task's section | CLEAR | CLEAR recorded for 2 | nothing |"),
    ] {
        assert!(rows.contains(&want), "{want}\n{rows}");
    }
}

// A write by hand (`make ledger-owed WRITE=`, `--by-hand`) refuses a recorded plan review's row, since the task's hand-in or the next
// `make file-staged` writes it, and writes the rest; the same write without `--by-hand` writes both.
#[test]
fn a_hand_write_refuses_the_landing_s_plan_review_rows() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let log = [
        pass(
            "spec-fidelity",
            "a3",
            "MODE 4: PLAN REVIEW of feature 449-x task T5",
            &json!({}),
        ),
        pass("quote-check", "a1", "not a plan review", &json!({})),
    ];
    let (_d, env) = world("by-hand", &log);
    let got = cli(
        &args(&[&L[..], &["--write", "dev/x", "--by-hand"]].concat()),
        &env,
    );
    let want = "ledger-owed: 1 row(s) written for every session; 1 plan review row(s) refused as the hand-in's own - its task's make builder-done writes them, or the next make file-staged where the task has no open line (--write-plan-reviews; 451 T231, 486 T09); written here, uncommitted, a hand-in alone writes them again (451 T105)\n";
    assert_eq!(got.stdout, want);
    let text = ledger(&env);
    assert!(text.contains("| quote-check |"), "{text}");
    assert!(!text.contains("CLEAR recorded for T5"), "{text}");
    let again = cli(&args(&[&L[..], &["--write", "dev/x"]].concat()), &env);
    assert_eq!(
        again.stdout,
        "ledger-owed: 1 row(s) written for every session\n"
    );
    let text = ledger(&env);
    assert!(text.contains("CLEAR recorded for T5"), "{text}");
}

#[test]
fn what_the_python_raised_fails_the_run() {
    let (_d, env) = world(
        "raise",
        &[json!({"check": "glyph-check", "wall": "5 s"}).to_string()],
    );
    let got = cli(&args(&L), &env);
    assert_eq!(got.code, 1);
    assert!(got.stderr.starts_with(
        "Traceback (most recent call last):\n  karo-gate reviews ledger-owed\nKeyError: 'tokens'"
    ));
    let (_d, env) = world("nodir", &[pass("quote-check", "a1", "x", &json!({}))]);
    assert_eq!(
        cli(&args(&["--ledger", "no/dir/l.md", "--write", "x"]), &env).code,
        1
    );
    std::fs::write(env.cwd.join(".tooling/logs/review-ledger.md"), [0xff_u8]).unwrap();
    assert_eq!(cli(&args(&L), &env).code, 1);
    std::fs::write(env.cwd.join(".git/check-passes.jsonl"), [0xff_u8]).unwrap();
    assert_eq!(passes_cli(&[], &env).code, 1);
    assert_eq!(cli(&args(&["--bogus"]), &env).code, 2);
    assert_eq!(passes_cli(&args(&["x"]), &env).code, 2);
    let (_d, env) = world("costraise", &[pass("quote-check", "bad", "x", &json!({}))]);
    put(
        Path::new(&env.home),
        ".claude/projects/p/s/subagents/agent-bad.jsonl",
        "[1]\n",
    );
    assert!(cli(&args(&L), &env).stderr.contains("no object"));
    let full = env.cwd.join("full.md");
    std::os::unix::fs::symlink("/dev/full", &full).unwrap();
    assert!(super::write_row(&full, "x").is_err());
    assert!(super::write_row(&env.cwd.join("full.md/x"), "x").is_err());
    assert!(super::cache_off(Some("1")) && !super::cache_off(Some("0")) && !super::cache_off(None));
}

#[test]
fn the_log_and_the_kept_costs_follow_the_working_directory() {
    let (d, mut env) = world("where", &[pass("quote-check", "a1", "x", &json!({}))]);
    env.cache_off = true;
    assert!(cli(&args(&L), &env).stdout.contains("1 check pass(es)"));
    assert!(!env.cwd.join(".git/karo-cache").exists());
    let other = d.join("plain");
    std::fs::create_dir_all(&other).unwrap();
    put(
        &d,
        "log.jsonl",
        &format!("{}\n", pass("quote-check", "a1", "x", &json!({}))),
    );
    let away = Env {
        cwd: PathBuf::from("/"),
        tree: other,
        cache_off: false,
        ..world("where2", &[]).1
    };
    assert_eq!(away.kept_file(), None);
    assert_eq!(
        away.default_log(),
        PathBuf::from("/.git/check-passes.jsonl")
    );
    let log = d.join("log.jsonl").to_string_lossy().into_owned();
    let ledger = env
        .cwd
        .join(".tooling/logs/review-ledger.md")
        .to_string_lossy()
        .into_owned();
    let got = cli(
        &args(&["--ledger", &ledger, "--log", &log, "--write", "w"]),
        &away,
    );
    assert_eq!(
        got.stdout,
        "ledger-owed: 1 row(s) written for every session\n"
    );
    let process = Env::of_process();
    assert!(process.cwd.is_absolute());
    // an in-process caller's tree and home are its own, whatever the process's are
    let own = Env::in_tree(&d, "/no/home");
    assert_eq!(own.cwd, d.to_path_buf());
    assert_eq!(own.default_root(), "/no/home/.claude/projects");
}

#[test]
fn a_path_resolves_as_pathlib_resolves_it() {
    let d = dir("ledger-resolve");
    let real = std::fs::canonicalize(&*d).unwrap();
    assert_eq!(resolve(&d.join("a/b")), real.join("a/b"));
    assert_eq!(resolve(&d.join("a/..")), real);
    assert_eq!(resolve(Path::new("")), PathBuf::new());
}

// A write by hand filtered to one cycle's passes - by the prompt's head (`--subject`, `make ledger-owed SUBJECT=`) or by agent ids
// (`--agent`, `AGENT=`) - writes those under its words and leaves the session's other owed passes owed, so a spec-cycle or tier-cycle
// agent can write its own rows beside the session's.
#[test]
fn a_filtered_write_takes_only_the_passes_it_names() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let prompt_head = format!(
        "MODE review: CLONE=/c BATCH=lane-9 BUNDLE=/b.md {}",
        "x ".repeat(60)
    );
    let logged: String = prompt_head
        .chars()
        .take(100)
        .collect::<String>()
        .trim()
        .to_owned();
    let log = [
        pass("spec-fidelity", "c1", &logged, &json!({})),
        pass("spec-fidelity", "c2", &logged, &json!({"wall": "6 s"})),
        pass(
            "quote-check",
            "o1",
            "Check /tmp/karo-check/q1/ please",
            &json!({}),
        ),
        pass(
            "spec-fidelity",
            "o2",
            "MODE review: CLONE=/c BATCH=lane-8",
            // its own cost cells, so that no row written for the cycle's passes can answer it
            &json!({"wall": "7 s"}),
        ),
    ];
    let (_d, env) = world("filtered", &log);
    // the cycle's whole prompt head, longer than the logged 100 characters, with a line after it
    let head = format!("{prompt_head}\nthe rest of the prompt");
    let got = cli(
        &args(
            &[
                &L[..],
                &[
                    "--write",
                    "the tier review of lane-9",
                    "--by-hand",
                    "--subject",
                    &head,
                ],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(got.stdout, "ledger-owed: 2 row(s) written for every session; 2 pass(es) outside --subject/--agent stay owed for their own writes (464 T87)\n");
    let text = ledger(&env);
    let ours = text.matches("the tier review of lane-9").count();
    assert_eq!(ours, 2, "{text}");
    // a head shorter than the logged subject is its prefix; the other cycle's pass (lane-8) is no prefix match
    let none = cli(
        &args(
            &[
                &L[..],
                &[
                    "--write",
                    "w",
                    "--by-hand",
                    "--subject",
                    "MODE review: CLONE=/c BATCH=lane-9",
                ],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(none.stdout, "ledger-owed: 0 row(s) written for every session; 2 pass(es) outside --subject/--agent stay owed for their own writes (464 T87)\n");
    let by_id = cli(
        &args(
            &[
                &L[..],
                &["--write", "the session's", "--by-hand", "--agent", "o1 o2"],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(
        by_id.stdout,
        "ledger-owed: 2 row(s) written for every session\n"
    );
    let listed = cli(&args(&L), &env);
    assert_eq!(listed.stdout, "");
}

// A write whose place is a feature's specs directory goes by that feature's trace, but not where a filter names its passes: a pass the
// trace does not reach is written all the same (S1340).
#[test]
fn a_filtered_write_is_not_narrowed_by_the_feature_its_place_names() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let log = [pass("quote-check", "q1", "CLOSE-OUT 519 T86 X", &json!({}))];
    let (_d, env) = world("filtered-place", &log);
    let place = ["--write", "specs/open/features/449-x/", "--by-hand"];
    let head = ["--subject", "CLOSE-OUT 519 T86"];
    let got = cli(&args(&[&L[..], &place, &head].concat()), &env);
    assert_eq!(
        got.stdout,
        "ledger-owed: 1 row(s) written for every session\n"
    );
}

#[test]
fn a_filter_is_refused_without_a_write() {
    let (_d, env) = world("filter-alone", &[]);
    let got = cli(&args(&[&L[..], &["--subject", "x"]].concat()), &env);
    assert_eq!(got.code, 2);
    assert!(
        got.stderr
            .contains("--subject and --agent filter a --write"),
        "{}",
        got.stderr
    );
}

// An owed pass logged under the harness's frame line is read again from its unit's transcript, since no `SUBJECT=` would take the frame:
// the write by its close-out's head takes it, its row under the task's own line; one whose transcript is gone keeps the frame and stays
// owed.
#[test]
fn a_pass_logged_under_the_harness_frame_is_taken_by_its_task_head() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let framing = "[Workflow harness \u{2014} computed task] The task text below was computed at runtime by a workflow script.";
    let log = [
        pass("process-format", "f1", framing, &json!({})),
        pass("process-format", "gone", framing, &json!({"wall": "6 s"})),
    ];
    let (d, env) = world("framed", &log);
    let prompt = format!("{framing} The computed task text follows:\n  CLOSE-OUT 495 T46 X format1\n  Read the bundle.");
    put(
        &d.join("home/.claude/projects/p"),
        "s/subagents/workflows/wf_r/agent-f1.jsonl",
        &transcript(&json!(prompt), "PASS"),
    );
    let got = cli(
        &args(
            &[
                &L[..],
                &[
                    "--write",
                    "the close-out of 495 T46",
                    "--by-hand",
                    "--subject",
                    "CLOSE-OUT 495 T46 X",
                ],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(got.stdout, "ledger-owed: 1 row(s) written for every session; 1 pass(es) outside --subject/--agent stay owed for their own writes (464 T87)\n");
    let text = ledger(&env);
    let row = text.contains("| process-format | CLOSE-OUT 495 T46 X format1 |");
    assert!(row, "{text}");
    assert!(cli(&args(&L), &env).stdout.contains(framing));
}

// `git <args>` in `root`, its stdout.
fn git_out(root: &Path, args: &[&str]) -> String {
    let mut ask = std::process::Command::new("git");
    let o = karo_os::spawn::output(ask.args(args).current_dir(root)).unwrap();
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn a_commit_carries_only_its_own_rows() {
    // two spec cycles side by side in one clone; the other's row is written and left uncommitted first
    let log = [
        pass("spec-fidelity", "c1", "MODE 2: one cycle", &json!({})),
        pass(
            "spec-fidelity",
            "o1",
            "MODE 2: the other",
            &json!({"wall": "6 s"}),
        ),
    ];
    let (_d, env) = world("own-commit", &log);
    let repo = env.cwd.clone();
    gits(
        &repo,
        "git add .tooling/logs/review-ledger.md && git commit -qm base",
    );
    let other = cli(
        &args(
            &[
                &L[..],
                &["--write", "the other's", "--by-hand", "--agent", "o1"],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(other.stdout, "ledger-owed: 1 row(s) written for every session; 1 pass(es) outside --subject/--agent stay owed for their own writes (464 T87)\n");
    let got = cli(
        &args(
            &[
                &L[..],
                &[
                    "--write",
                    "mine",
                    "--by-hand",
                    "--agent",
                    "c1",
                    "--commit",
                    "467 T42: my rows",
                ],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(got.code, 0, "{}", got.stderr);
    let said = got.stdout.contains("1 row(s) written") && got.stdout.contains("committed as ");
    assert!(said, "{}", got.stdout);
    let committed = git_out(&repo, &["show", "HEAD:.tooling/logs/review-ledger.md"]);
    let mine = committed.contains("| applied or filed as mine");
    assert!(mine, "{committed}");
    assert!(!committed.contains("the other's"), "{committed}");
    assert!(committed.starts_with(HEAD), "{committed}");
    assert_eq!(
        git_out(&repo, &["log", "-1", "--format=%s"]),
        "467 T42: my rows\n"
    );
    // the other cycle's row stays in the tree, after the committed text, unstaged
    let tree = ledger(&env);
    let kept = tree.starts_with(&committed) && tree[committed.len()..].contains("the other's");
    assert!(kept, "{tree}");
    assert_eq!(git_out(&repo, &["diff", "--cached", "--name-only"]), "");
    assert_eq!(
        git_out(&repo, &["diff", "--name-only"]),
        ".tooling/logs/review-ledger.md\n"
    );
    // nothing owed: nothing committed
    let none = cli(
        &args(
            &[
                &L[..],
                &[
                    "--write",
                    "mine",
                    "--by-hand",
                    "--agent",
                    "c1",
                    "--commit",
                    "x: y",
                ],
            ]
            .concat(),
        ),
        &env,
    );
    // (the other's pass is answered by its row in the tree, though uncommitted)
    assert_eq!(
        none.stdout,
        "ledger-owed: 0 row(s) written for every session\n"
    );
    assert_eq!(
        git_out(&repo, &["log", "-1", "--format=%s"]),
        "467 T42: my rows\n"
    );
    // a commit with no write is refused
    let alone = cli(&args(&[&L[..], &["--commit", "x: y"]].concat()), &env);
    assert!(
        alone.code == 2 && alone.stderr.contains("--commit commits a --write's rows"),
        "{}",
        alone.stderr
    );
}

// The default ledger is the folder of month files: a row written goes to its own month's file, opened with the table's head, and the
// folder is read back whole, so the pass is owed no more.
#[test]
fn the_default_ledger_is_the_folder_of_month_files() {
    let log = [pass(
        "quote-check",
        "a1",
        "Check /tmp/karo-check/q1/ please",
        &json!({}),
    )];
    let (_d, env) = world("folder", &log);
    std::fs::remove_file(env.cwd.join(".tooling/logs/review-ledger.md")).unwrap();
    let october = karo_records::ledger::folder::head("2026-10", 1);
    put(&env.cwd, ".tooling/logs/review-ledger/2026-10.md", &october);
    let got = cli(&args(&["--write", "the folder"]), &env);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let month = env.cwd.join(".tooling/logs/review-ledger/2026-11.md");
    let text = std::fs::read_to_string(&month).unwrap();
    let opened = text.starts_with(&karo_records::ledger::folder::head("2026-11", 1));
    assert!(opened, "{text}");
    assert!(text.contains("| applied or filed as the folder"), "{text}");
    let again = cli(&args(&["--refuse"]), &env);
    assert_eq!(again.code, 0, "{}{}", again.stdout, again.stderr);
}

#[test]
fn a_day_filters_the_passes_listed_refused_and_written() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let on = |date: &str, agent: &str, wall: &str| {
        pass(
            "glyph-check",
            agent,
            &format!("of {date}"),
            &json!({"date": date, "wall": wall}),
        )
    };
    let log = [
        on("2026-11-01", "b1", "5 s"),
        on("2026-11-02", "b2", "6 s"),
        on("2026-11-03", "b3", "7 s"),
    ];
    let (_d, env) = world("before", &log);
    let asked = |more: &[&str]| {
        let ledger = ["--ledger", ".tooling/logs/review-ledger.md"];
        cli(
            &args(&[&ledger[..], &["--before", "2026-11-03"], more].concat()),
            &env,
        )
    };
    let brief = asked(&["--brief"]).stdout;
    let head = "ledger-owed: 2 check pass(es)";
    assert_eq!(&brief[..head.len()], head);
    assert!(brief.contains("`make ledger-owed BEFORE=2026-11-03` lists them"));
    assert_eq!(asked(&["--refuse", "--filing"]).code, 1);
    let wrote = asked(&["--write", "a note", "--by-hand"]);
    assert_eq!(wrote.code, 0, "{}", wrote.stderr);
    assert_eq!(asked(&["--refuse", "--filing"]).code, 0);
    let rows = std::fs::read_to_string(env.cwd.join(".tooling/logs/review-ledger.md")).unwrap();
    let has = |day: &str| rows.contains(&format!("of {day}"));
    assert_eq!(
        ["2026-11-01", "2026-11-02", "2026-11-03"].map(has),
        [true, true, false]
    );
}

#[test]
fn a_filing_is_named_beside_its_refusal_alone() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
    let (_d, env) = world("filing-usage", &[]);
    let got = cli(&args(&["--filing"]), &env);
    assert_eq!(got.code, 2);
    assert!(got.stderr.contains("--filing says whose --refuse it is"));
}

// Catches the hand-ins of 2026-12-26, whose build was older than the ledger's move: they found no ledger at the old path and wrote
// every pass since October there as their own.
// Asserts CHECK_PASS_OWES_LEDGER_ROW.no_ledger_no_write.
#[test]
fn no_ledger_where_the_run_looks_is_said_and_nothing_is_written() {
    let log = [pass("quote-check", "a1", "Check it", &json!({}))];
    let (_d, env) = world("moved", &log);
    let old = "docs/records/review-ledger";
    let runs: [&[&str]; 4] = [
        &["--write", "x"],
        &["--write-plan-reviews"],
        &["--refuse"],
        &[],
    ];
    // no folder there, then a folder that holds no month file
    for _ in 0..2 {
        for run in runs {
            let got = cli(&args(&[&["--ledger", old], run].concat()), &env);
            assert_eq!(got.code, 1, "{run:?}");
            assert!(
                got.stderr.contains("no review ledger at "),
                "{}",
                got.stderr
            );
            assert!(karo_records::ledger::folder::files(&env.cwd.join(old)).is_empty());
        }
        std::fs::create_dir_all(env.cwd.join(old)).unwrap();
    }
    // nothing owed: nothing to say
    let none = ["--ledger", old, "--write", "x", "--before", "2026-01-01"];
    assert_eq!(cli(&args(&none), &env).code, 0);
}

// Catches a standalone hand-in writing every session's owed passes as its own, since its records' directory carries no feature number.
// Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
#[test]
fn a_standalone_hand_in_writes_its_own_tasks_passes_alone() {
    let review =
        |t: &str| format!("MODE 4: PLAN REVIEW - feature standalone-tasks, task {t} (one)");
    let log = [
        pass("spec-fidelity", "o7", &review("S7"), &json!({})),
        pass(
            "message-check",
            "m7",
            "guard-messages of S7",
            &json!({"wall": "6 s"}),
        ),
        pass(
            "spec-fidelity",
            "o8",
            &review("S8"),
            &json!({"wall": "7 s"}),
        ),
        pass(
            "escalation-check",
            "a1",
            "Judge this draft",
            &json!({"wall": "8 s"}),
        ),
    ];
    let (d, env) = world("standalone", &log);
    for t in ["S7", "S8"] {
        let task = format!("---\nid: {t}\ntitle: one\n---\n");
        put(
            &env.cwd,
            &format!("specs/open/standalone-tasks/{t}.md"),
            &task,
        );
    }
    // S7's builder holds the pool tree its message-check was dispatched from
    let held = json!({"utc": "2026-11-01T10:00:00Z", "event": "take", "tree": "/pool/b1", "detail": "standalone S7"});
    put(&env.cwd, ".git/builder-pool.log", &format!("{held}\n"));
    let sub = d.join("home/.claude/projects/p/s/subagents");
    let line = |v: serde_json::Value| format!("{v}\n");
    let opens = |text: &str| {
        line(
            json!({"type": "user", "timestamp": "2026-11-01T11:00:00Z", "message": {"content": text}}),
        )
    };
    put(&sub, "agent-m7.jsonl", &opens("guard-messages"));
    put(
        &sub,
        "agent-m7.meta.json",
        &line(json!({"parentAgentId": "b7"})),
    );
    put(
        &sub,
        "agent-b7.jsonl",
        &opens("BUILDER-BRIEF TREE=/pool/b1"),
    );
    let hand_in = [
        &L[..],
        &["--write", "specs/open/standalone-tasks/ (its hand-in)"],
        &["--landing", "standalone-tasks", "--tasks", "S7"],
    ]
    .concat();
    let got = cli(&args(&hand_in), &env);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let said = "ledger-owed: 2 row(s) written for standalone-tasks S7; 2 pass(es) not traced to it";
    assert!(got.stdout.contains(said), "{}", got.stdout);
    let rows = ledger(&env);
    let named = ["task S7", "guard-messages", "task S8", "Judge this"].map(|n| rows.contains(n));
    assert_eq!(named, [true, true, false, false], "{rows}");
}
