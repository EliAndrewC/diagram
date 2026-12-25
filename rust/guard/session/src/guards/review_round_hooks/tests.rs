// The decider over a fixture clone, the record tools stubbed by shell snippets; `tests/hooks/test-review-round-hooks.sh`,
// replayed through the shim, runs the real ones.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{answer, classify_mode, cli, decide, plan_rounds, verdict, verdict_of, Ctx, Outcome};
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event};

pub(super) const NO_STALE: &str = "";
const NO_ACTIVE: &str = "";

pub(super) fn world(tag: &str) -> l7r_base::tempdir::Held<PathBuf> {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-round-{tag}"));
    std::fs::create_dir_all(d.join("specs/301-x")).unwrap();
    std::fs::create_dir_all(d.join("specs/302-y")).unwrap();
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::write(d.join("specs/301-x/spec.md"), "# 301\n\nFR-001 stands.\n").unwrap();
    std::fs::write(d.join("specs/302-y/spec.md"), "# 302\n\n## Review history\n\n- Round 1, `spec-fidelity`: CHANGES REQUIRED, an item.\n\n## After\n\nmore\n").unwrap();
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
    let gate = d.join("scripts/gates/l7r-gate.sh");
    l7r_base::testkit::launcher(&gate, move |words| {
        if words.starts_with(&["plan", "door", "active-task"]) {
            l7r_base::testkit::says(code, &active)
        } else {
            l7r_base::testkit::says(0, &stale)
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
        r#"{"feature_directory": "specs/301-x"}"#,
    )
    .unwrap();
    let lines: String = rows
        .iter()
        .map(|r| {
            let (t, v) = r.rsplit_once(':').unwrap();
            json!({"trigger": t, "ruling": v}).to_string() + "\n"
        })
        .collect();
    std::fs::write(d.join("specs/301-x/arbiter.jsonl"), lines).unwrap();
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

#[test]
fn what_passes_untouched() {
    let d = world("pass");
    let c = plain(&d);
    assert!(dispatch("settlement-review", "x", "", &d, &c).is_none());
    assert_eq!(
        spec("MODE 4: PLAN REVIEW of specs/301-x", &d, &c).rule,
        "other-mode"
    );
    assert_eq!(
        spec("MODE 1: EXCEPTION CHECK specs/301-x", &d, &c).rule,
        "other-mode"
    );
    assert_eq!(spec("MODE 2 of specs/999-none", &d, &c).rule, "no-feature");
    assert_eq!(
        spec("MODE 2 of nothing", &d, &c).detail,
        "no feature named by its number in the prompt"
    );
    let outside = json!({"tool_input": {"subagent_type": "spec-fidelity", "prompt": "MODE 2 of specs/301-x"}});
    assert_eq!(
        verdict(&outside, "Agent", "", &c).unwrap().rule,
        "no-feature"
    );
    assert!(verdict(&outside, "Bash", "", &c).is_none());
}

#[test]
fn the_first_dispatch_snapshots_and_a_history_says_so() {
    let d = world("first");
    let c = plain(&d);
    assert_eq!(spec("MODE 2 of specs/301-x", &d, &c).rule, "first-round");
    assert!(d.join(".git/review-round/301-x/snapshot/spec.md").is_file());
    let o = spec("MODE 2 of specs/302-y", &d, &c);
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
    spec("MODE 2 of specs/301-x", &d, &c);
    std::fs::write(
        d.join("specs/301-x/spec.md"),
        "# 301\n\nFR-001 stands.\nFR-002 added.\n",
    )
    .unwrap();
    std::fs::write(d.join("specs/301-x/new.md"), "brand new\n").unwrap();
    let tr = subagent(
        &d,
        "agent-1.jsonl",
        "MODE 2 of specs/301-x",
        "1. vague.\n\n**CHANGES REQUIRED**",
        1000,
    );
    subagent(
        &d,
        "agent-2.jsonl",
        "MODE 2 of specs/303-z; sibling specs/301-x",
        "SIBLING\n**FAITHFUL**",
        2000,
    );
    let o = dispatch(
        "spec-fidelity",
        "MODE 3 round 2 of specs/301-x",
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
    assert!(sent.ends_with("=== The session's prompt follows ===\nMODE 3 round 2 of specs/301-x"));
    assert_eq!(
        (v["subagent_type"].as_str(), v["description"].as_str()),
        (Some("spec-fidelity-verify"), Some("x"))
    );
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "2\n"
    );
    let next = dispatch("spec-fidelity-verify", "by hand specs/301-x", &tr, &d, &c).unwrap();
    assert!(rewritten(&next)["prompt"]
        .as_str()
        .unwrap()
        .contains("Nothing in the feature directory changed"));
}

#[test]
fn the_verdict_decides_the_round() {
    let d = world("verdicts");
    let c = plain(&d);
    spec("MODE 2 of specs/301-x", &d, &c);
    let tr = subagent(
        &d,
        "agent-1.jsonl",
        "MODE 2 of specs/301-x",
        "no substance\n**Verdict: NOT-REVIEWABLE.**",
        1000,
    );
    let o = dispatch("spec-fidelity", "MODE 2 of specs/301-x", &tr, &d, &c).unwrap();
    assert_eq!(o.rule, "first-reading-after-not-reviewable");
    std::fs::write(round_file(&d, "301-x"), "3\n").unwrap();
    let same = dispatch("spec-fidelity", "MODE 2 of specs/301-x", &tr, &d, &c).unwrap();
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
    let o = dispatch("spec-fidelity", "MODE 3 of specs/301-x", &tr2, &d, &c).unwrap();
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
        "MODE 3 of specs/301-x",
        "no word here",
        4000,
    );
    std::fs::write(
        d.join("specs/301-x/spec.md"),
        "# 301\n\n## Review history\n\n- spec-fidelity FAITHFUL\n",
    )
    .unwrap();
    assert!(dispatch("spec-fidelity", "MODE 3 of specs/301-x", &silent, &d, &c).is_some());
}

#[test]
fn the_history_is_the_fallback_and_nothing_is_said_as_much() {
    let d = world("history");
    let c = plain(&d);
    spec("MODE 2 of specs/302-y", &d, &c);
    let o = spec("MODE 3 of specs/302-y", &d, &c);
    assert!(rewritten(&o)["prompt"]
        .as_str()
        .unwrap()
        .contains("as the SESSION recorded it"));
    spec("MODE 2 of specs/301-x", &d, &c);
    let bare = spec("MODE 3 of specs/301-x", &d, &c);
    assert!(rewritten(&bare)["prompt"]
        .as_str()
        .unwrap()
        .contains("No previous verdict could be recovered"));
    assert!(dispatch("spec-fidelity", "MODE 3 of specs/301-x", "/no.txt", &d, &c).is_some());
}

#[test]
fn an_old_value_refuses_the_round_before_it_is_spent() {
    let d = world("stale");
    let c = ctx(&d, "2\nthe rendered lines", NO_ACTIVE);
    spec("MODE 2 of specs/301-x", &d, &c);
    let o = spec("MODE 3 of specs/301-x", &d, &c);
    assert_eq!(o.rule, "stale-terms");
    assert!(refused(&o, "the rendered lines") && refused(&o, "then dispatch again"));
    assert!(refused(
        &o,
        "BLOCKED: feature 301-x still carries the OLD value"
    ));
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "1\n"
    );
    assert!(refused(
        &spec("MODE 3 of specs/301-x STALE_TERMS_OK", &d, &c),
        "with no reason"
    ));
    let o = spec(
        "MODE 3 of specs/301-x STALE_TERMS_OK=\"it describes the proposal\"",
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
        &spec("MODE 3 of specs/301-x REVIEW_ROUND_OK", &d, &c),
        "with no reason"
    ));
    let esc = "MODE 3 of specs/301-x REVIEW_ROUND_OK=\"restructured, read it whole\"";
    assert_eq!(spec(esc, &d, &c).rule, "review-round-ok");
    assert!(d.join(".git/review-round/301-x/snapshot/spec.md").is_file());
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "1\n"
    );
    let tr = subagent(
        &d,
        "agent-1.jsonl",
        "MODE 2 of specs/301-x",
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
            "MODE 3 of specs/999-none REVIEW_ROUND_OK=\"a whole read of it\"",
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
fn past_the_spec_cap_the_arbiter_rules() {
    let d = world("cap");
    let c = plain(&d);
    spec("MODE 2 of specs/301-x", &d, &c);
    std::fs::write(round_file(&d, "301-x"), "5\n").unwrap();
    let o = spec("MODE 2 of specs/301-x", &d, &c);
    assert_eq!(o.rule, "spec-round-cap");
    assert!(
        refused(&o, "BLOCKED: round 6 of feature 301-x's spec review")
            && refused(
                &o,
                "make arbiter-bundle TRIGGER=\"round:spec-fidelity|301-x#1@6"
            )
    );
    assert_eq!(
        std::fs::read_to_string(round_file(&d, "301-x")).unwrap(),
        "5\n"
    );
    let o = spec(
        "MODE 2 of specs/301-x ARBITER_OK=\"the fixture cannot build it\"",
        &d,
        &c,
    );
    assert_eq!(o.rule, "mode-3-preamble-stale-ok");
    ruled(
        &d,
        &[
            "round:spec-fidelity|301-x#1@7:continue",
            "round:spec-fidelity|301-x#1@8:continue",
        ],
    );
    std::fs::write(round_file(&d, "301-x"), "6\n").unwrap();
    assert_eq!(spec("MODE 2 of specs/301-x", &d, &c).event, "rewrote");
    ruled(
        &d,
        &[
            "round:spec-fidelity|301-x#1@7:continue",
            "round:spec-fidelity|301-x#1@8:accept",
        ],
    );
    assert!(rewritten(&spec("MODE 2 of specs/301-x", &d, &c))["prompt"]
        .as_str()
        .unwrap()
        .contains("round 1 of feature"));
}

// A task's own section rounds count through its CLEAR; a CLEAR of a review that names another task's section too ends the count
// of the reviews that name both, and the task's own rounds before it still count.
#[test]
fn a_tasks_plan_rounds_count_through_its_own_clear() {
    let d = world("plan");
    let dir = d.join("specs/301-x");
    let r = |v: &str, b: &[&str]| json!({"verdict": v, "blocks": b});
    let rows = |clear: &[&str]| json!({"block_reviews": [r("BLOCKED", &["### T14 D"]), r("CLEAR", clear), r("BLOCKED", &["### T14 A"]), r("BLOCKED", &["### T03 D"]), r("BLOCKED", &["## T14 D"]), r("CLEAR", &["### T140 D"])]});
    std::fs::write(
        dir.join("plan-review.json"),
        rows(&["### T14 D"]).to_string(),
    )
    .unwrap();
    assert_eq!(plan_rounds(&dir, "T14"), 4);
    std::fs::write(
        dir.join("plan-review.json"),
        rows(&["### T14 D", "### T03 D"]).to_string(),
    )
    .unwrap();
    assert_eq!(plan_rounds(&dir, "T14"), 3);
    assert_eq!(plan_rounds(&d.join("none"), "T14"), 0);
}

// A stub rides in other tasks' bundles and is BLOCKED there on their points. Those are no rounds of its section, written or not,
// and its first round once written counts from one. A real section's BLOCKED rounds beside it still count.
#[test]
fn a_blank_stub_s_rounds_count_nothing_and_its_written_section_counts_from_zero() {
    let d = world("plan-stub");
    let dir = d.join("specs/301-x");
    let stub = format!("### T48 {}", l7r_base::plan_text::STUB_TITLE);
    let both = |v: &str| json!({"verdict": v, "blocks": ["### T05 D", stub, "### T48 Approach (checklist part A)"]});
    let stub_era = [both("BLOCKED"), both("BLOCKED"), both("BLOCKED")];
    let reviews = json!({"block_reviews": stub_era});
    std::fs::write(dir.join("plan-review.json"), reviews.to_string()).unwrap();
    assert_eq!((plan_rounds(&dir, "T48"), plan_rounds(&dir, "T05")), (0, 3));
    // the section written (its heading no longer the template's) and reviewed once since
    let written = json!({"verdict": "BLOCKED", "blocks": ["### T48 (the handout)", "### T48 Approach (checklist part A)"]});
    let reviews =
        json!({"block_reviews": [both("BLOCKED"), both("BLOCKED"), both("BLOCKED"), written]});
    std::fs::write(dir.join("plan-review.json"), reviews.to_string()).unwrap();
    assert_eq!(plan_rounds(&dir, "T48"), 1);
}

// The count reads only the block reviews' `blocks`, `verdict` and `declared`, since the file is megabytes long. What it skips is
// never made a value: a number past f64 there, which a whole parse refuses, counting 0, leaves the count as it is.
#[test]
fn a_plan_round_count_reads_the_block_reviews_alone() {
    let d = world("plan-slim");
    let dir = d.join("specs/301-x");
    let text = r####"{"feature": "301-x", "block_reviews": [{"verdict": "BLOCKED", "blocks": ["### T14 D"], "decisions": [{"n": 1e400}]}, {"reviewed": 1e400, "verdict": "BLOCKED", "blocks": ["### T14 A"]}], "tasks": {"T14": 1e400}}"####;
    std::fs::write(dir.join("plan-review.json"), text).unwrap();
    assert_eq!(plan_rounds(&dir, "T14"), 2);
}

// The count over the whole file parsed: the reference that every shape below is held to.
fn plan_rounds_whole(feature_dir: &std::path::Path, task: &str) -> u64 {
    let doc = std::fs::read_to_string(feature_dir.join("plan-review.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    super::rounds_in(doc.as_ref(), task, None)
}

// Every shape the file can take - a wrong type at each level, duplicate keys, a truncated or trailing file - counts as the whole
// parse counts it.
#[test]
fn a_plan_round_count_is_the_whole_parse_s_on_every_shape() {
    let d = world("plan-shapes");
    let dir = d.join("specs/301-x");
    let stub = format!("### T48 {}", l7r_base::plan_text::STUB_TITLE);
    let good = json!({"feature": "301-x", "blocks": {"### T14 D": "x"}, "block_reviews": [
        {"verdict": "CLEAR", "blocks": ["### T14 D"], "decisions": [{"id": "a"}]},
        {"verdict": "BLOCKED", "blocks": ["### T14 D", "### T48 D"], "tasks": ["T14"], "declared": {"a": [1, 2.5, null, true]}},
        {"verdict": "BLOCKED", "blocks": ["### T05, T14 (bundle)", stub]},
        {"verdict": "BLOCKED", "blocks": ["### T48 D"]}], "tasks": {"T14": {"rounds": 3}}})
    .to_string();
    let shapes = [
        good.clone(),
        good[..good.len() / 2].to_owned(),
        format!("{good} x"),
        String::new(),
        "not json".to_owned(),
        "[1, 2]".to_owned(),
        r#"{"block_reviews": 5}"#.to_owned(),
        r#"{"block_reviews": null}"#.to_owned(),
        r####"{"block_reviews": [5, {"verdict": "BLOCKED", "blocks": ["### T14 D"]}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": "BLOCKED", "blocks": "### T14 D"}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": "BLOCKED", "blocks": [3, "### T14 D", null]}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": ["CLEAR"], "blocks": ["### T14 D"]}, {"blocks": ["### T14 D"]}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": "CLEAR", "blocks": ["### T14 D"]}], "block_reviews": [{"verdict": "BLOCKED", "blocks": ["### T14 D"]}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": "CLEAR", "verdict": "BLOCKED", "blocks": ["### T14 D"]}]}"####.to_owned(),
        r####"{"block_reviews": [{"verdict": "BLOCKED", "blocks": ["### T14 D"]}], "tasks": "####.to_owned(),
    ];
    for text in &shapes {
        std::fs::write(dir.join("plan-review.json"), text).unwrap();
        for task in ["T14", "T140", "T48", "T05"] {
            let (slim, whole) = (plan_rounds(&dir, task), plan_rounds_whole(&dir, task));
            assert_eq!(slim, whole, "{task} on {text}");
        }
    }
}

// A bundle's rounds: the reviews of its one heading, counted once, whichever member is named.
#[test]
fn a_bundle_s_plan_rounds_are_counted_once_under_any_member() {
    let d = world("plan-bundle");
    let dir = d.join("specs/301-x");
    let r = |v: &str, b: &str| json!({"verdict": v, "blocks": [b]});
    let reviews = json!({"block_reviews": [r("BLOCKED", "### T05, T06, T07 (bundle)"), r("BLOCKED", "### T05, T06, T07 Approach (checklist part A)"), r("BLOCKED", "### T06 D")]});
    std::fs::write(dir.join("plan-review.json"), reviews.to_string()).unwrap();
    let lead = plan_rounds(&dir, "T05");
    assert_eq!(lead, 2);
    let member = plan_rounds(&dir, "T07");
    assert_eq!(member, 2);
    let own = plan_rounds(&dir, "T06");
    assert_eq!(own, 3);
}

#[test]
fn the_third_plan_round_goes_to_the_arbiter() {
    let d = world("plancap");
    let dir = d.join("specs/301-x");
    let active = format!("[\"{}\", \"T14\"]", dir.display());
    let c = ctx(&d, NO_STALE, &active);
    let r = json!({"verdict": "BLOCKED", "blocks": ["### T14 D"]});
    std::fs::write(
        dir.join("plan-review.json"),
        json!({"block_reviews": [r]}).to_string(),
    )
    .unwrap();
    let plan = "MODE 4: PLAN REVIEW of 2 block(s)";
    assert_eq!(spec(plan, &d, &c).rule, "other-mode");
    std::fs::write(
        dir.join("plan-review.json"),
        json!({"block_reviews": [r, r]}).to_string(),
    )
    .unwrap();
    let o = spec(plan, &d, &c);
    assert_eq!(o.rule, "plan-round-cap");
    assert!(
        refused(&o, "BLOCKED: round 3 of T14's plan review")
            && refused(&o, "round:spec-fidelity|plan:301-x#T14@3")
    );
    let esc = spec(
        "MODE 4: PLAN REVIEW ARBITER_OK=\"the arbiter ruled it\"",
        &d,
        &c,
    );
    assert_eq!(
        (esc.event, esc.rule.as_str()),
        ("escaped", "plan-round-cap")
    );
    ruled(&d, &["round:spec-fidelity|plan:301-x#T14@4:continue"]);
    assert_eq!(spec(plan, &d, &c).rule, "other-mode");
    // A gate that fails, a null directory, an empty task or output that is not JSON holds nothing.
    let dir_s = dir.display().to_string();
    for (code, active) in [
        (1, format!("[\"{dir_s}\", \"T14\"]")),
        (0, "[null, \"T14\"]".to_owned()),
        (0, format!("[\"{dir_s}\", \"\"]")),
        (0, "not json".to_owned()),
    ] {
        ruled(&d, &[]);
        assert_eq!(
            spec(plan, &d, &ctx_ending(&d, NO_STALE, (code, &active))).rule,
            "other-mode"
        );
    }
}

// A section dispatch's round is that of the section it names, whatever the active task is; a named feature that is not in the
// clone falls back to the active task.
#[test]
fn a_section_dispatch_counts_the_section_it_names() {
    let d = world("plansection");
    let dir = d.join("specs/301-x");
    let other = format!("[\"{}\", \"T01\"]", dir.display());
    let c = ctx(&d, NO_STALE, &other);
    let r = json!({"verdict": "BLOCKED", "blocks": ["## T14 the toe"], "tasks": ["T14"]});
    std::fs::write(
        dir.join("plan-review.json"),
        json!({"block_reviews": [r, r]}).to_string(),
    )
    .unwrap();
    let named = "MODE 4: PLAN REVIEW of one task's section - feature 301-x, task T14 (a decision preflight), on its bundle";
    let o = spec(named, &d, &c);
    assert_eq!(o.rule, "plan-round-cap");
    assert!(refused(
        &o,
        "make arbiter-bundle TRIGGER=\"round:spec-fidelity|plan:301-x#T14@3"
    ));
    let elsewhere = named.replace("301-x", "999-gone");
    assert_eq!(spec(&elsewhere, &d, &c).rule, "other-mode");
    // A block review names its feature and, in its bundle's directory, the tasks whose blocks it holds.
    let delta = |tasks: &str| {
        format!("MODE 4: PLAN REVIEW of 2 changed block(s) of feature 301-x's plan (feature 375 FR-043), on their bundle: read /tmp/l7r-check/plan-301-x-blocks-{tasks}-0123abcd/MANIFEST.md and the files beside it")
    };
    let o = spec(&delta("T03-T14"), &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, "plan:301-x#T14@3"));
    assert_eq!(spec(&delta("T03"), &d, &c).rule, "other-mode");
}

// A repair of a ticked task, its section `### T295 repair r437` in the open plan, counts its rounds from its own start. Counted
// with T295's two settled rounds, its first would be held as the third.
#[test]
fn a_repair_section_counts_its_rounds_from_its_own_start() {
    let d = world("planrepair");
    let dir = d.join("specs/301-x");
    let r = |v: &str, b: &[&str]| json!({"verdict": v, "blocks": b});
    let own = [
        "### T295 (the guard)",
        "### T295 Approach (checklist part A)",
    ];
    let rep = "### T295 repair r437 (batch lane-372: the audit register)";
    let write = |rows: &[Value]| {
        let doc = json!({ "block_reviews": rows });
        std::fs::write(dir.join("plan-review.json"), doc.to_string()).unwrap();
    };
    let settled = [r("BLOCKED", &own), r("CLEAR", &own)];
    write(&settled);
    let delta = "MODE 4: PLAN REVIEW of 2 changed block(s) of feature 301-x's plan, on their bundle: read /tmp/l7r-check/plan-301-x-blocks-T295-0123abcd/MANIFEST.md";
    let c = plain(&d);
    // The task's own section, no repair open: its two rounds hold the third.
    let o = spec(delta, &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, "plan:301-x#T295@3"));
    std::fs::write(dir.join("plan.md"), format!("# Plan\n\n{rep}\n\nWhat the repair did.\n\n### T295 Approach (checklist part A)\n\n- a\n")).unwrap();
    assert_eq!(spec(delta, &d, &c).rule, "other-mode");
    assert_eq!(plan_rounds(&dir, "T295"), 0);
    // its own rounds count from its first, an Approach block alone in a later one too
    let mut rows = settled.to_vec();
    rows.extend([r("BLOCKED", &[rep, own[1]]), r("BLOCKED", &[own[1]])]);
    write(&rows);
    assert_eq!(plan_rounds(&dir, "T295"), 2);
    let o = spec(delta, &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, "plan:301-x#T295@3"));
    // a later repair of the same task, its section after r437's: r450's own start, r437's rounds behind it
    let later = "### T295 repair r450 (batch lane-380)";
    std::fs::write(
        dir.join("plan.md"),
        format!("# Plan\n\n{rep}\n\nx\n\n{later}\n\ny\n"),
    )
    .unwrap();
    assert_eq!(plan_rounds(&dir, "T295"), 0);
    rows.push(r("CLEAR", &[later]));
    write(&rows);
    assert_eq!(plan_rounds(&dir, "T295"), 1);
    // r4370 is no round of r437
    std::fs::write(dir.join("plan.md"), format!("{rep}\n")).unwrap();
    write(&[r("BLOCKED", &["### T295 repair r4370 (other)"])]);
    assert_eq!(plan_rounds(&dir, "T295"), 0);
}

// A block review that names several tasks reads `plan-review.json` once, not once a task. Every task is still counted (the last
// is held), a missing file is read once and holds nothing, and a dispatch that names no task reads none.
#[test]
fn a_block_review_reads_the_review_file_once_for_all_its_tasks() {
    let d = world("planonce");
    let dir = d.join("specs/301-x");
    let reads = || super::READS.with(std::cell::Cell::get);
    let r = |b: &str| json!({"verdict": "BLOCKED", "blocks": [b]});
    let reviews = json!({"block_reviews": [r("### T03 D"), r("### T14 D"), r("### T14 A")]});
    std::fs::write(dir.join("plan-review.json"), reviews.to_string()).unwrap();
    let delta = |tasks: &str| {
        format!("MODE 4: PLAN REVIEW of 4 changed block(s) of feature 301-x's plan, on their bundle: read /tmp/l7r-check/plan-301-x-blocks-{tasks}-0123abcd/MANIFEST.md")
    };
    let c = plain(&d);
    let before = reads();
    let o = spec(&delta("T01-T02-T03-T14"), &d, &c);
    assert!(o.rule == "plan-round-cap" && refused(&o, "plan:301-x#T14@3"));
    assert_eq!(reads() - before, 1);
    std::fs::remove_file(dir.join("plan-review.json")).unwrap();
    let before = reads();
    assert_eq!(spec(&delta("T01-T02-T03-T14"), &d, &c).rule, "other-mode");
    assert_eq!(reads() - before, 1);
    let before = reads();
    let none = format!("[\"{}\", \"\"]", dir.display());
    assert_eq!(
        spec("MODE 4: PLAN REVIEW", &d, &ctx(&d, NO_STALE, &none)).rule,
        "other-mode"
    );
    assert_eq!(reads(), before);
}

#[test]
fn the_answers_and_the_command_line() {
    let d = world("answers");
    let c = plain(&d);
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Agent", "tool_input": {"subagent_type": "spec-fidelity", "prompt": "MODE 2 of specs/301-x"}}),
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
    let map = d.join(".clones/.session-clones");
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
    spec("MODE 2 of specs/301-x", &d, &c);
    let tr = subagent(
        &d,
        "agent-1.jsonl",
        "MODE 2 of specs/301-x",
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
    let o = dispatch("spec-fidelity", "MODE 3 of specs/301-x", &tr, &d, &c).unwrap();
    assert!(rewritten(&o)["prompt"].as_str().unwrap().contains("really"));
}

#[test]
fn the_snapshot_walks_directories_and_a_missing_spec_is_no_history() {
    let d = world("walk");
    let c = plain(&d);
    std::fs::remove_file(d.join("specs/301-x/spec.md")).unwrap();
    std::fs::create_dir_all(d.join("specs/301-x/deep")).unwrap();
    std::fs::create_dir_all(d.join("specs/301-x/__pycache__")).unwrap();
    std::fs::write(d.join("specs/301-x/deep/a.md"), "x").unwrap();
    std::fs::write(d.join("specs/301-x/__pycache__/b.py"), "x").unwrap();
    std::fs::write(d.join("specs/301-x/skipped.bin"), "x").unwrap();
    assert_eq!(spec("MODE 2 of specs/301-x", &d, &c).rule, "first-round");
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
        d.join("specs/302-y/spec.md"),
        "## Review history\n\n- round 2, FAITHFUL\n",
    )
    .unwrap();
    assert_eq!(
        spec(
            "MODE 3 of specs/302-y REVIEW_ROUND_OK=\"a whole read of it\"",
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
    assert!(l7r_base::tool::ask(Path::new("/"), "git", &["init", "-q", &at], "").ok());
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
    let (clone, tree) = l7r_base::testkit::held_linked_worktree(&d);
    std::fs::create_dir_all(tree.join("specs/301-x")).unwrap();
    std::fs::write(tree.join("specs/301-x/spec.md"), "# 301\n").unwrap();
    let c = plain(&tree);
    assert_eq!(spec("MODE 2 of specs/301-x", &tree, &c).rule, "first-round");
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
        let t = d.join(l7r_base::layout::WORKTREES).join(role);
        let gd = common.join("worktrees").join(role);
        std::fs::create_dir_all(&gd).unwrap();
        std::fs::create_dir_all(t.join("specs/301-x")).unwrap();
        std::fs::write(t.join("specs/301-x/spec.md"), "# 301\n").unwrap();
        std::fs::write(gd.join("commondir"), "../..\n").unwrap();
        std::fs::write(
            t.join(".git"),
            format!("gitdir: ../../.git/worktrees/{role}\n"),
        )
        .unwrap();
        t
    };
    let (coord, b1) = (tree("coordinator"), tree("b1"));
    let entry = l7r_base::builder_pool::Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&common, &[entry]).unwrap();
    assert_eq!(
        spec("MODE 2 of specs/301-x", &coord, &plain(&coord)).rule,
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

// A section reviewed CLEAR, BLOCKED, CLEAR, CLEAR after the arbiter's accept of its stub has its third round held, and its fifth;
// were each CLEAR to restart the count, neither would be. A task section's own rounds count through a CLEAR, back to its stub or
// the arbiter's accept; a block review that names other tasks' sections still counts back to the CLEAR alone.
#[test]
fn t87_s_five_rounds_count_through_their_clears() {
    let d = world("plan-t87");
    let dir = d.join("specs/301-x");
    let other = format!("[\"{}\", \"T01\"]", dir.display());
    let c = ctx(&d, NO_STALE, &other);
    let stub = format!("### T87 {}", l7r_base::plan_text::STUB_TITLE);
    let accept = json!({"verdict": "CLEAR", "declared": "round-arbiter", "tasks": ["T79"], "blocks": ["### T79 D", stub, "### T87 Approach (checklist part A)"]});
    let own = |v: &str| json!({"verdict": v, "blocks": ["## Decisions", "### T87 (make-only refused a guard file's name)", "### T87 Approach (checklist part A)"]});
    let rounds = [own("CLEAR"), own("BLOCKED"), own("CLEAR"), own("CLEAR")];
    let named = "MODE 4: PLAN REVIEW of one task's section - feature 301-x, task T87 (a decision preflight), on its bundle";
    for (n, want) in [
        (1, "other-mode"),
        (2, "plan-round-cap"),
        (4, "plan-round-cap"),
    ] {
        let mut rows = vec![accept.clone()];
        rows.extend(rounds[..n].iter().cloned());
        std::fs::write(
            dir.join("plan-review.json"),
            json!({"block_reviews": rows}).to_string(),
        )
        .unwrap();
        let o = spec(named, &d, &c);
        assert_eq!(o.rule, want, "round {}", n + 1);
        assert!(n < 2 || refused(&o, &format!("round:spec-fidelity|plan:301-x#T87@{}", n + 1)));
    }
    assert_eq!(plan_rounds(&dir, "T87"), 4);
    // the arbiter's accept ends the count as the stub does; a plan-wide review's CLEAR still ends it for the tasks it names together
    let after = json!({"verdict": "CLEAR", "declared": "round-arbiter", "tasks": ["T87"], "blocks": ["### T87 (make-only refused a guard file's name)"]});
    let wide = |v: &str| json!({"verdict": v, "blocks": ["### T14 D", "### T87 (make-only refused a guard file's name)"]});
    let rows = json!({"block_reviews": [accept, own("CLEAR"), own("BLOCKED"), after, own("CLEAR"), wide("BLOCKED"), wide("CLEAR"), wide("BLOCKED")]});
    std::fs::write(dir.join("plan-review.json"), rows.to_string()).unwrap();
    assert_eq!((plan_rounds(&dir, "T87"), plan_rounds(&dir, "T14")), (1, 1));
}
