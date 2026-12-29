// The decider over a fixture clone, the record tools stubbed by shell snippets; `tests/hooks/test-review-round-hooks.sh`,
// replayed through the shim, runs the real ones.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{answer, classify_mode, cli, decide, plan_rounds, verdict, verdict_of, Ctx, Outcome};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

mod rounds;

pub(super) const NO_STALE: &str = "";
const NO_ACTIVE: &str = "";

pub(super) fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-round-{tag}"));
    std::fs::create_dir_all(d.join("specs/open/features/301-x")).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/302-y")).unwrap();
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::write(
        d.join("specs/open/features/301-x/spec.md"),
        "# 301\n\nFR-001 stands.\n",
    )
    .unwrap();
    std::fs::write(d.join("specs/open/features/302-y/spec.md"), "# 302\n\n## Review history\n\n- Round 1, `spec-fidelity`: CHANGES REQUIRED, an item.\n\n## After\n\nmore\n").unwrap();
    let held = d.canonicalize().unwrap();
    d.hold(held)
}

// The gate answered in memory: `plan door active-task` prints `active`, every other call `stale`.
pub(super) fn ctx(d: &Path, stale: &str, active: &str) -> Ctx {
    ctx_ending(d, stale, (0, active))
}

// [`ctx`], `plan door active-task` ending with the exit given beside its text.
fn ctx_ending(d: &Path, stale: &str, (code, active): (i32, &str)) -> Ctx {
    let (stale, active) = (stale.to_owned(), active.to_owned());
    let gate = d.join("scripts/gates/karo-gate.sh");
    karo_os::testkit::launcher(&gate, move |words| {
        if words.starts_with(&["plan", "door", "active-task"]) {
            karo_os::testkit::says(code, &active)
        } else {
            karo_os::testkit::says(0, &stale)
        }
    });
    Ctx {
        tree: d.to_path_buf(),
    }
}

// The active feature's arbiter record: one row a `<trigger>:<ruling>`.
pub(super) fn ruled(d: &Path, rows: &[&str]) {
    std::fs::create_dir_all(d.join(".tooling")).unwrap();
    std::fs::write(
        d.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/open/features/301-x"}"#,
    )
    .unwrap();
    let lines: String = rows
        .iter()
        .map(|r| {
            let (t, v) = r.rsplit_once(':').unwrap();
            json!({"trigger": t, "ruling": v}).to_string() + "\n"
        })
        .collect();
    std::fs::write(d.join("specs/open/features/301-x/arbiter.jsonl"), lines).unwrap();
}

pub(super) fn plain(d: &Path) -> Ctx {
    ctx(d, NO_STALE, NO_ACTIVE)
}

fn dispatch(kind: &str, prompt: &str, transcript: &str, d: &Path, c: &Ctx) -> Option<Outcome> {
    let input = json!({"session_id": "t", "transcript_path": transcript, "tool_input": {"subagent_type": kind, "prompt": prompt, "description": "x"}});
    verdict(&input, "Agent", &d.to_string_lossy(), c).map(passed)
}

// `o` as a dispatch that passed every guard: its kept writes applied, as the protocol's merge applies them.
pub(super) fn passed(o: Outcome) -> Outcome {
    for a in &o.answer {
        if let Answer::OnPass(w) = a {
            (w.apply)(&w.with);
        }
    }
    o
}

pub(super) fn spec(prompt: &str, d: &Path, c: &Ctx) -> Outcome {
    dispatch("spec-fidelity", prompt, "", d, c).unwrap()
}

pub(super) fn round_file(d: &Path, feature: &str) -> PathBuf {
    d.join(".git/review-round").join(feature).join("round")
}

fn rewrite_of(o: &Outcome) -> Option<Value> {
    o.answer.iter().find_map(|a| {
        if let Answer::Rewrite(v) = a {
            Some(v.clone())
        } else {
            None
        }
    })
}

pub(super) fn rewritten(o: &Outcome) -> Value {
    rewrite_of(o).unwrap()
}

pub(super) fn refused(o: &Outcome, words: &str) -> bool {
    matches!(&o.answer[..], [Answer::Refuse(t)] if t.contains(words))
}

// A subagent transcript of `prompt` ending in `last`, the session transcript's path.
pub(super) fn subagent(d: &Path, name: &str, prompt: &str, last: &str, when: u64) -> String {
    let sub = d.join("sess/subagents");
    std::fs::create_dir_all(&sub).unwrap();
    let lines = [
        json!({"message": {"role": "user", "content": prompt}}).to_string(),
        "not json".to_owned(),
        json!({"message": {"role": "assistant", "content": [{"type": "tool_use"}]}}).to_string(),
        json!({"message": {"role": "assistant", "content": [{"type": "text", "text": last}]}})
            .to_string(),
    ];
    let path = sub.join(name);
    std::fs::write(&path, lines.join("\n")).unwrap();
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(when);
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(time)
        .unwrap();
    d.join("sess.jsonl").to_string_lossy().into_owned()
}

#[test]
fn the_mode_is_read_with_precedence() {
    // Asserts LATER_ROUND_READS_DIFF.mode_told_apart.
    assert_eq!(
        classify_mode("MODE 3 about a plan review and an exception"),
        "spec"
    );
    assert_eq!(
        classify_mode("MODE: a proposed EXCEPTION in specs/x"),
        "exception"
    );
    assert_eq!(classify_mode("MODE - plan decisions for x"), "plan");
    assert_eq!(classify_mode("MODE: other words\nPLAN REVIEW"), "plan");
    assert_eq!(classify_mode("MODE 4: PLAN REVIEW"), "plan");
    assert_eq!(classify_mode("MODE 1: EXCEPTION CHECK"), "exception");
    assert_eq!(classify_mode("review it"), "spec");
}

#[test]
fn the_last_word_or_a_stated_line_is_the_verdict() {
    assert_eq!(
        verdict_of("**Verdict: CHANGES REQUIRED.** later FAITHFUL"),
        "CHANGES REQUIRED"
    );
    assert_eq!(
        verdict_of("CHANGES REQUIRED nowhere.\n\n## FAITHFUL"),
        "FAITHFUL"
    );
    assert_eq!(verdict_of("nothing"), "");
    assert_eq!(
        verdict_of("CHANGES REQUIRED\n\nD1 is **NOT** FAITHFUL."),
        "CHANGES REQUIRED"
    );
    assert_eq!(verdict_of("- round 2: NOT FAITHFUL"), "");
}

// The twin answers a plan review or an exception check that it gives no verdict, so each is sent on to the reader, its prompt and
// the rest of its input as they were; one sent to the reader is not rewritten.
#[test]
fn a_plan_review_or_exception_check_sent_to_the_twin_goes_to_the_reader() {
    // Asserts LATER_ROUND_READS_DIFF.mode_told_apart.
    let d = world("wrong-agent");
    let c = plain(&d);
    for (prompt, kind) in [
        (
            "MODE 4: PLAN REVIEW of specs/open/features/301-x",
            "a plan review",
        ),
        (
            "MODE 1: EXCEPTION CHECK specs/open/features/301-x",
            "an exception check",
        ),
    ] {
        let o = dispatch("spec-fidelity-verify", prompt, "", &d, &c).unwrap();
        assert_eq!((o.event, o.rule.as_str()), ("rewrote", "wrong-agent"));
        assert_eq!(
            rewritten(&o),
            json!({"subagent_type": "spec-fidelity", "prompt": prompt, "description": "x"})
        );
        let told = |a: &Answer| matches!(a, Answer::Notice(t) if t.contains(kind));
        assert!(o.answer.iter().any(told));
        assert!(!round_file(&d, "301-x").exists());
        assert!(rewrite_of(&spec(prompt, &d, &c)).is_none());
    }
}

#[test]
fn what_passes_untouched() {
    // Asserts LATER_ROUND_READS_DIFF.mode_told_apart.
    let d = world("pass");
    let c = plain(&d);
    assert!(dispatch("settlement-review", "x", "", &d, &c).is_none());
    assert_eq!(
        spec("MODE 4: PLAN REVIEW of specs/open/features/301-x", &d, &c).rule,
        "other-mode"
    );
    assert_eq!(
        spec("MODE 1: EXCEPTION CHECK specs/open/features/301-x", &d, &c).rule,
        "other-mode"
    );
    assert_eq!(
        spec("MODE 2 of specs/open/features/999-none", &d, &c).rule,
        "no-feature"
    );
    assert_eq!(
        spec("MODE 2 of nothing", &d, &c).detail,
        "no feature named by its number in the prompt"
    );
    let outside = json!({"tool_input": {"subagent_type": "spec-fidelity", "prompt": "MODE 2 of specs/open/features/301-x"}});
    assert_eq!(
        verdict(&outside, "Agent", "", &c).unwrap().rule,
        "no-feature"
    );
    assert!(verdict(&outside, "Bash", "", &c).is_none());
}

#[test]
fn the_first_dispatch_snapshots_and_a_history_says_so() {
    // Asserts LATER_ROUND_READS_DIFF.snapshot_base.
    let d = world("first");
    let c = plain(&d);
    assert_eq!(
        spec("MODE 2 of specs/open/features/301-x", &d, &c).rule,
        "first-round"
    );
    assert!(d.join(".git/review-round/301-x/snapshot/spec.md").is_file());
    let o = spec("MODE 2 of specs/open/features/302-y", &d, &c);
    assert_eq!(o.rule, "history-without-snapshot");
    assert!(rewrite_of(&o).is_none());
    assert!(
        matches!(&o.answer[..], [Answer::Notice(t), Answer::OnPass(_)] if t.contains("review-round: feature 302-y already records a review round") && t.contains("no earlier snapshot"))
    );
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "302-y")).unwrap(),
        "1\n"
    );
}

#[test]
fn a_later_round_is_rewritten_with_the_diff_and_the_verdict() {
    // Asserts LATER_ROUND_READS_DIFF.later_round_rewritten.
    // Asserts LATER_ROUND_READS_DIFF.routed_to_verify.
    let d = world("later");
    let c = plain(&d);
    spec("MODE 2 of specs/open/features/301-x", &d, &c);
    std::fs::write(
        d.join("specs/open/features/301-x/spec.md"),
        "# 301\n\nFR-001 stands.\nFR-002 added.\n",
    )
    .unwrap();
    std::fs::write(d.join("specs/open/features/301-x/new.md"), "brand new\n").unwrap();
    let tr = subagent(
        &d,
        "agent-1.jsonl",
        "MODE 2 of specs/open/features/301-x",
        "1. vague.\n\n**CHANGES REQUIRED**",
        1000,
    );
    subagent(
        &d,
        "agent-2.jsonl",
        "MODE 2 of specs/open/features/303-z; sibling specs/open/features/301-x",
        "SIBLING\n**FAITHFUL**",
        2000,
    );
    let o = dispatch(
        "spec-fidelity",
        "MODE 3 round 2 of specs/open/features/301-x",
        &tr,
        &d,
        &c,
    )
    .unwrap();
    assert_eq!((o.event, o.rule.as_str()), ("rewrote", "mode-3-preamble"));
    let v = rewritten(&o);
    let sent = v["prompt"].as_str().unwrap();
    assert!(sent.starts_with("MODE 3 (VERIFY) - round 2 of feature 301-x"));
    assert!(sent.contains("=== What changed in feature 301-x since that round"));
    let told = |a: &Answer| matches!(a, Answer::Notice(t) if t.contains("MODE 3 round 2 of feature 301-x and ROUTED"));
    assert!(o.answer.iter().any(told), "{:?}", o.answer);
    assert!(
        sent.contains("+FR-002 added.")
            && sent.contains("--- a/spec.md")
            && sent.contains("+brand new")
    );
    assert!(sent.contains("1. vague.") && sent.contains("VERBATIM") && !sent.contains("SIBLING"));
    assert!(sent.ends_with(
        "=== The session's prompt follows ===\nMODE 3 round 2 of specs/open/features/301-x"
    ));
    assert_eq!(
        (v["subagent_type"].as_str(), v["description"].as_str()),
        (Some("spec-fidelity-verify"), Some("x"))
    );
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "2\n"
    );
    let next = dispatch(
        "spec-fidelity-verify",
        "by hand specs/open/features/301-x",
        &tr,
        &d,
        &c,
    )
    .unwrap();
    assert!(rewritten(&next)["prompt"]
        .as_str()
        .unwrap()
        .contains("Nothing in the feature directory changed"));
}

#[test]
fn the_verdict_decides_the_round() {
    // Asserts LATER_ROUND_READS_DIFF.pass_restarted.
    let d = world("verdicts");
    let c = plain(&d);
    spec("MODE 2 of specs/open/features/301-x", &d, &c);
    let tr = subagent(
        &d,
        "agent-1.jsonl",
        "MODE 2 of specs/open/features/301-x",
        "no substance\n**Verdict: NOT-REVIEWABLE.**",
        1000,
    );
    let o = dispatch(
        "spec-fidelity",
        "MODE 2 of specs/open/features/301-x",
        &tr,
        &d,
        &c,
    )
    .unwrap();
    assert_eq!(o.rule, "first-reading-after-not-reviewable");
    std::fs::write(round_file(&d, "301-x"), "3\n").unwrap();
    let same = dispatch(
        "spec-fidelity",
        "MODE 2 of specs/open/features/301-x",
        &tr,
        &d,
        &c,
    )
    .unwrap();
    assert!(rewritten(&same)["prompt"]
        .as_str()
        .unwrap()
        .starts_with("MODE 3 (VERIFY) - round 3 "));
    let tr2 = subagent(
        &d,
        "agent-3.jsonl",
        "MODE 3 (VERIFY) - round 3 of feature 301-x",
        "ok\n\n## FAITHFUL",
        3000,
    );
    let o = dispatch(
        "spec-fidelity",
        "MODE 3 of specs/open/features/301-x",
        &tr2,
        &d,
        &c,
    )
    .unwrap();
    assert!(rewritten(&o)["prompt"]
        .as_str()
        .unwrap()
        .contains("NEW PASS"));
    assert_eq!(
        std::fs::read_to_string(d.join(".git/review-round/301-x/pass")).unwrap(),
        "2\n"
    );
    let silent = subagent(
        &d,
        "agent-4.jsonl",
        "MODE 3 of specs/open/features/301-x",
        "no word here",
        4000,
    );
    std::fs::write(
        d.join("specs/open/features/301-x/spec.md"),
        "# 301\n\n## Review history\n\n- spec-fidelity FAITHFUL\n",
    )
    .unwrap();
    assert!(dispatch(
        "spec-fidelity",
        "MODE 3 of specs/open/features/301-x",
        &silent,
        &d,
        &c
    )
    .is_some());
}

#[test]
fn the_history_is_the_fallback_and_nothing_is_said_as_much() {
    // Asserts LATER_ROUND_READS_DIFF.verdict_recovered.
    let d = world("history");
    let c = plain(&d);
    spec("MODE 2 of specs/open/features/302-y", &d, &c);
    let o = spec("MODE 3 of specs/open/features/302-y", &d, &c);
    assert!(rewritten(&o)["prompt"]
        .as_str()
        .unwrap()
        .contains("as the SESSION recorded it"));
    spec("MODE 2 of specs/open/features/301-x", &d, &c);
    let bare = spec("MODE 3 of specs/open/features/301-x", &d, &c);
    assert!(rewritten(&bare)["prompt"]
        .as_str()
        .unwrap()
        .contains("No previous verdict could be recovered"));
    assert!(dispatch(
        "spec-fidelity",
        "MODE 3 of specs/open/features/301-x",
        "/no.txt",
        &d,
        &c
    )
    .is_some());
}

#[test]
fn an_old_value_refuses_the_round_before_it_is_spent() {
    // Asserts LATER_ROUND_READS_DIFF.spent_when_sent.
    // Asserts STALE_TERMS_SEARCHED.searched_before_sent.
    // Asserts STALE_TERMS_SEARCHED.reason_passes.
    let d = world("stale");
    let c = ctx(&d, "2 1\nthe rendered lines", NO_ACTIVE);
    spec("MODE 2 of specs/open/features/301-x", &d, &c);
    let o = spec("MODE 3 of specs/open/features/301-x", &d, &c);
    assert_eq!(o.rule, "stale-terms");
    assert!(refused(&o, "the rendered lines") && refused(&o, "then dispatch again"));
    assert!(refused(
        &o,
        "BLOCKED: feature 301-x still carries the OLD value"
    ));
    // a raw color code means nothing to a model
    assert!(!refused(&o, "\u{1b}"));
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "1\n"
    );
    assert!(refused(
        &spec("MODE 3 of specs/open/features/301-x STALE_TERMS_OK", &d, &c),
        "with no reason"
    ));
    let o = spec(
        "MODE 3 of specs/open/features/301-x STALE_TERMS_OK=\"it describes the proposal\"",
        &d,
        &c,
    );
    assert_eq!(o.rule, "mode-3-preamble-stale-ok");
    assert!(o.detail.contains("describes the proposal"));
}

#[test]
fn the_escape_refreshes_the_snapshot_and_needs_a_reason() {
    // Asserts LATER_ROUND_READS_DIFF.full_read_escapes.
    let d = world("escape");
    let c = plain(&d);
    assert!(refused(
        &spec(
            "MODE 3 of specs/open/features/301-x REVIEW_ROUND_OK",
            &d,
            &c
        ),
        "with no reason"
    ));
    let esc = "MODE 3 of specs/open/features/301-x REVIEW_ROUND_OK=\"restructured, read it whole\"";
    assert_eq!(spec(esc, &d, &c).rule, "review-round-ok");
    assert!(d.join(".git/review-round/301-x/snapshot/spec.md").is_file());
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "1\n"
    );
    let tr = subagent(
        &d,
        "agent-1.jsonl",
        "MODE 2 of specs/open/features/301-x",
        "**FAITHFUL**",
        1000,
    );
    std::fs::write(round_file(&d, "301-x"), "3\n").unwrap();
    assert_eq!(
        dispatch("spec-fidelity", esc, &tr, &d, &c).unwrap().rule,
        "review-round-ok"
    );
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "1\n"
    );
    assert_eq!(
        std::fs::read_to_string(d.join(".git/review-round/301-x/pass")).unwrap(),
        "2\n"
    );
    assert_eq!(
        spec(
            "MODE 3 of specs/open/features/999-none REVIEW_ROUND_OK=\"a whole read of it\"",
            &d,
            &c
        )
        .event,
        "escaped"
    );
    let none = json!({"tool_input": {"subagent_type": "spec-fidelity", "prompt": esc}});
    assert_eq!(verdict(&none, "Agent", "", &c).unwrap().event, "escaped");
}

#[test]
fn the_answers_and_the_command_line() {
    let d = world("answers");
    let c = plain(&d);
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Agent", "tool_input": {"subagent_type": "spec-fidelity", "prompt": "MODE 2 of specs/open/features/301-x"}}),
    };
    let first = answer(&e, &Session::from_input(&e.input), &d.to_string_lossy(), &c);
    assert!(matches!(&first[..], [Answer::OnPass(_)]), "{first:?}");
    if let [Answer::OnPass(w)] = &first[..] {
        (w.apply)(&w.with);
    }
    let other = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Agent", "tool_input": {"subagent_type": "quote-check"}}),
    };
    assert!(answer(&other, &Session::from_input(&other.input), "", &c).is_empty());
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        cli(&args(&["state", &d.to_string_lossy(), "301-x"])).stdout,
        "round=1 snapshot=yes"
    );
    assert_eq!(
        cli(&args(&["state", "/no", "x"])).stdout,
        "round=0 snapshot=no"
    );
    assert_eq!(
        cli(&args(&["verdict-of", "**FAITHFUL**"])).stdout,
        "FAITHFUL"
    );
    assert_eq!(cli(&args(&["nope"])).code, 1);
    let bash = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash"}),
    };
    assert!(decide(&bash, &Session::from_input(&bash.input)).is_empty());
    let outside = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Agent", "cwd": "/no/such/place", "tool_input": {"subagent_type": "spec-fidelity", "prompt": "MODE 1"}}),
    };
    assert!(decide(&outside, &Session::from_input(&outside.input)).is_empty());
    let map = d.join(".tooling/session-claims");
    std::fs::create_dir_all(&map).unwrap();
    std::fs::write(map.join("s-rr"), d.to_string_lossy().as_bytes()).unwrap();
    let main = d.to_string_lossy().into_owned();
    let named = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Agent", "session_id": "s-rr", "tool_input": {"subagent_type": "spec-fidelity", "prompt": "MODE 1"}}),
    };
    let session = Session::with_env(&named.input, |k| (k == "CLONE_MAIN").then(|| main.clone()));
    assert!(decide(&named, &session).is_empty());
}

#[test]
fn the_transcripts_odd_shapes_are_read_past() {
    let d = world("odd");
    let c = plain(&d);
    spec("MODE 2 of specs/open/features/301-x", &d, &c);
    let tr = subagent(
        &d,
        "agent-1.jsonl",
        "MODE 2 of specs/open/features/301-x",
        "**CHANGES REQUIRED** really",
        1000,
    );
    let sub = d.join("sess/subagents");
    let good = std::fs::read_to_string(sub.join("agent-1.jsonl")).unwrap();
    let blank = json!({"message": {"role": "assistant", "content": [{"type": "tool_use"}]}});
    std::fs::write(
        sub.join("agent-1.jsonl"),
        format!("{good}\n{blank}\nnot json"),
    )
    .unwrap();
    std::fs::write(sub.join("agent-8.jsonl"), "not json first\n").unwrap();
    std::fs::write(sub.join("agent-9.jsonl"), "{}\n").unwrap();
    std::fs::write(sub.join("other.txt"), "x").unwrap();
    let o = dispatch(
        "spec-fidelity",
        "MODE 3 of specs/open/features/301-x",
        &tr,
        &d,
        &c,
    )
    .unwrap();
    assert!(rewritten(&o)["prompt"].as_str().unwrap().contains("really"));
}

#[test]
fn the_snapshot_walks_directories_and_a_missing_spec_is_no_history() {
    let d = world("walk");
    let c = plain(&d);
    std::fs::remove_file(d.join("specs/open/features/301-x/spec.md")).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/301-x/deep")).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/301-x/__pycache__")).unwrap();
    std::fs::write(d.join("specs/open/features/301-x/deep/a.md"), "x").unwrap();
    std::fs::write(d.join("specs/open/features/301-x/__pycache__/b.py"), "x").unwrap();
    std::fs::write(d.join("specs/open/features/301-x/skipped.bin"), "x").unwrap();
    assert_eq!(
        spec("MODE 2 of specs/open/features/301-x", &d, &c).rule,
        "first-round"
    );
    let snap = d.join(".git/review-round/301-x/snapshot");
    assert!(
        snap.join("deep/a.md").is_file()
            && !snap.join("__pycache__").exists()
            && !snap.join("skipped.bin").exists()
    );
}

#[test]
fn an_escape_after_a_faithful_history_starts_a_new_pass() {
    let d = world("hist-esc");
    let c = plain(&d);
    std::fs::write(
        d.join("specs/open/features/302-y/spec.md"),
        "## Review history\n\n- round 2, FAITHFUL\n",
    )
    .unwrap();
    assert_eq!(
        spec(
            "MODE 3 of specs/open/features/302-y REVIEW_ROUND_OK=\"a whole read of it\"",
            &d,
            &c
        )
        .event,
        "escaped"
    );
    assert_eq!(
        std::fs::read_to_string(d.join(".git/review-round/302-y/pass")).unwrap(),
        "2\n"
    );
}

#[test]
fn inside_a_repository_the_clone_is_its_top_level() {
    let d = world("repo");
    let at = d.to_string_lossy().into_owned();
    std::fs::remove_dir_all(d.join(".git")).unwrap();
    assert!(karo_os::tool::ask(Path::new("/"), "git", &["init", "-q", &at], "").ok());
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Agent", "cwd": at, "tool_input": {"subagent_type": "spec-fidelity", "prompt": "MODE 1"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// A review's rounds are the feature's, so a first dispatch from a linked worktree of the clone keeps its snapshot and round in
// the clone's common git directory, and `state` reads them from either tree. The clone that `git rev-parse --show-toplevel` names
// there is the tree, whose `.git` is a file that nothing can be written under.
#[test]
fn a_round_taken_in_a_linked_worktree_is_the_clones() {
    let d = world("linked");
    let (clone, tree) = karo_os::testkit::held_linked_worktree(&d);
    std::fs::create_dir_all(tree.join("specs/open/features/301-x")).unwrap();
    std::fs::write(tree.join("specs/open/features/301-x/spec.md"), "# 301\n").unwrap();
    let c = plain(&tree);
    assert_eq!(
        spec("MODE 2 of specs/open/features/301-x", &tree, &c).rule,
        "first-round"
    );
    assert!(clone
        .join(".git/review-round/301-x/snapshot/spec.md")
        .is_file());
    let args = |a: &Path| {
        vec![
            "state".to_owned(),
            a.to_string_lossy().into_owned(),
            "301-x".to_owned(),
        ]
    };
    assert_eq!(cli(&args(&tree)).stdout, "round=1 snapshot=yes");
    assert_eq!(cli(&args(&clone)).stdout, "round=1 snapshot=yes");
}

// In the develop branch layout a review's rounds are those of the main checkout's common directory, whichever `.worktrees/<role>`
// tree the dispatch comes from - the coordinator's or a builder's, each `.git` a FILE (a gitdir pointer, relative as
// `git worktree add --relative-paths` writes it) - and `state` reads them from either tree or the checkout.
#[test]
fn in_the_develop_branch_layout_a_round_is_the_main_checkouts() {
    let d = world("layout");
    let common = d.join(".git");
    let tree = |role: &str| {
        let t = d.join(karo_text::layout::WORKTREES).join(role);
        let gd = common.join("worktrees").join(role);
        std::fs::create_dir_all(&gd).unwrap();
        std::fs::create_dir_all(t.join("specs/open/features/301-x")).unwrap();
        std::fs::write(t.join("specs/open/features/301-x/spec.md"), "# 301\n").unwrap();
        std::fs::write(gd.join("commondir"), "../..\n").unwrap();
        std::fs::write(
            t.join(".git"),
            format!("gitdir: ../../.git/worktrees/{role}\n"),
        )
        .unwrap();
        t
    };
    let (coord, b1) = (tree("coordinator"), tree("b1"));
    let entry = karo_text::builder_pool::Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&common, &[entry]).unwrap();
    assert_eq!(
        spec(
            "MODE 2 of specs/open/features/301-x",
            &coord,
            &plain(&coord)
        )
        .rule,
        "first-round"
    );
    assert!(common.join("review-round/301-x/snapshot/spec.md").is_file());
    // nothing written beside the tree's pointer
    assert!(coord.join(".git").is_file());
    let args = |a: &Path| {
        vec![
            "state".to_owned(),
            a.to_string_lossy().into_owned(),
            "301-x".to_owned(),
        ]
    };
    for at in [&coord, &b1, &*d] {
        let (got, shown) = (cli(&args(at)).stdout, at.display().to_string());
        assert_eq!(got, "round=1 snapshot=yes", "{shown}");
    }
    // A root with no `.git` of its own is not walked up from: its rounds are its own.
    let bare = d.join("specs");
    assert_eq!(cli(&args(&bare)).stdout, "round=0 snapshot=no");
}
