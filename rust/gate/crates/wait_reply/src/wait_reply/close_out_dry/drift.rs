// The close-out workflow's process-drift step on a dry run: what it files, applies, names and lists.

use serde_json::{json, Value};

use super::{ends, of_type, prompt_of, scene_run, set_aside, BRIEF, CLAIMS};

// A drift claim whose fix is code is filed as an ordinary task, never built inside the close-out, where two guard faults have cost more
// than all the rest of it; the fix round is the ident's text alone.
const UNSURE: &str = "rust/guard/shared/tree_walk/src/tree/unsure.rs::(file)#X";
const STRAY: &str = "rust/guard/src/guards/stray.rs::(file)#X";
pub(super) const CARD: &str = "rust/guard/src/guards/confine.rs::(file)#X";
const NAMING: &str = "runner drift2 naming";
pub(super) const NAMED: &str = "runner drift1 naming";
const APPLY: &str = "verdict-apply applydrift1";
const FIX_ROUND: &str = "builder process-drift fix round";

// A process-drift reply of `lines`, each a key, its verdict and its note. A conversion's `fix: code` note must say what decided it
// (`decided: `), so a note without one is given one here, but for a fault filed already (`known (`).
pub(super) fn drifted(lines: &[(&str, &str)]) -> Value {
    let grounded = |ruled: &str| match ruled.split_once("; fix: code") {
        Some((what, then)) if !what.contains("decided: ") && !what.contains("- known (") => {
            format!("{what}; decided: \"so ruled\"; fix: code{then}")
        }
        _ => ruled.to_owned(),
    };
    let lines: Vec<(&str, String)> = lines.iter().map(|(k, r)| (*k, grounded(r))).collect();
    let lines: Vec<(&str, &str)> = lines.iter().map(|(k, r)| (*k, r.as_str())).collect();
    replied(&lines)
}

// The process-drift reply of `lines` as they stand.
fn replied(lines: &[(&str, &str)]) -> Value {
    let said: Vec<String> = lines
        .iter()
        .map(|(key, ruled)| format!("VERDICT {key} {ruled}"))
        .collect();
    json!({"verdict": "process-drift: DRIFTED", "count": lines.len(), "text": said.join("\n")})
}

// A run whose drift passes reply `drift`, its code faults filed as T901, T902 and T903, `over` the runner's other steps.
pub(super) fn drift_run(drift: &Value, over: &Value) -> (String, Vec<Value>) {
    drift_run_with(&json!({}), drift, over)
}

// [`drift_run`] given `args` beside the close-out's own.
pub(super) fn drift_run_with(args: &Value, drift: &Value, over: &Value) -> (String, Vec<Value>) {
    let bundle = json!({"line": "BUNDLE", "path": CLAIMS});
    let filed = json!([{"line": "T999", "prompt": BRIEF}]);
    let mut runner = json!({
        "drift1 bundle": [bundle], "drift2 bundle": [bundle],
        "drift1 code 1 file": [{"line": "T901"}], "drift1 code 2 file": [{"line": "T902"}],
        "drift2 code 1 file": [{"line": "T903"}],
        "process-drift fix round file": filed,
        "X-drift ask": [{"line": "ask:x", "path": "/b/MANIFEST.md"}],
    });
    runner
        .as_object_mut()
        .unwrap()
        .extend(over.as_object().unwrap().clone());
    let accept = json!([{"verdict": "accept", "count": 1, "text": "{\"ruling\": \"accept\"}"}]);
    // the fix-reader's replies, given among the steps
    let facts = &over["facts"];
    let scene =
        json!({"format": [0], "drift": drift, "runner": runner, "arbiter": accept, "facts": facts});
    scene_run(args, "", &scene)
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_drift_claim_whose_fix_is_code_is_filed_and_settled_for_the_close() {
    let code = "DRIFTED - `sep` over-reads \"$x\"; fix: code; effect: a safe write is refused";
    let wrong = "DRIFTED - a directory is dropped; fix: code; effect: a wrong write passes: rm -r";
    let text = "DRIFTED - the card omits the shell; fix: claim; effect: a reader is misled";
    let again = "DRIFTED - known (485 T901): `sep` over-reads; fix: code; effect: the same";
    let first = drifted(&[(UNSURE, code), (STRAY, wrong), (CARD, text)]);
    let second = drifted(&[(UNSURE, again), (CARD, "IN-STEP - ok")]);
    let (result, calls) = drift_run(&json!([first, second]), &json!({}));
    ends(&result, "; fallback none");
    let settled = "code faults filed, settled for the close: 485 T901 485 T902;";
    assert!(result.contains(settled), "{result}");

    // an ordinary task each, on the run list: no CLOSE_OUT= hold, no brief here, nothing a shell would run in its title
    let plain = prompt_of(&calls, "runner drift1 code 1 file");
    let filing = "make task-add F=485 KIND=local/tooling BLOCKING=0 PRIORITY=no RESEARCH=rendering LANDS_CODE=\"the code the decision's text corrects\" DOCS_MINUTES=0 TYPE=\"Rule text\" SORT=\"put right\" SPEEDUP=\"no: a close-out's own filing\" TITLE=\"X: ";
    let ok = plain.contains(filing)
        && plain.contains(&format!(
            "{UNSURE} - sep over-reads x; decided: so ruled; fix: code"
        ))
        && !plain.contains("CLOSE_OUT=")
        && !plain.contains("builder-brief");
    assert!(ok, "{plain}");
    // a fault that lets a wrong write through goes first in the queue
    let urgent = prompt_of(&calls, "runner drift1 code 2 file");
    let detection =
        "KIND=local/tooling DETECTION=1 PRIORITY=no RESEARCH=rendering LANDS_CODE=\"the code the decision's text corrects\" DOCS_MINUTES=0 TYPE=\"Rule text\" SORT=\"put right\" SPEEDUP=\"no: a close-out's own filing\" TITLE=";
    assert!(urgent.contains(detection), "{urgent}");

    // the text is verdict-apply's, the two tasks named by the runner: no builder
    assert_eq!(of_type(&calls, "builder"), 0);
    let kept = prompt_of(&calls, "runner drift1 text verdict");
    let one = kept.contains("process-format: X - 1 finding(s)") && kept.contains(CARD);
    assert!(one && !kept.contains(UNSURE), "{kept}");
    let sent = prompt_of(&calls, APPLY);
    assert!(sent.contains("485-T136-drift1-text.md"), "{sent}");
    let named = prompt_of(&calls, NAMED);
    let ok = named.contains("485 T901") && named.contains("485 T902");
    assert!(ok && named.contains("docs/process/X/history.md"), "{named}");
    // the second pass is told what was filed; the known fault goes to no arbiter
    let judge = prompt_of(&calls, "process-drift drift2");
    let told = format!("{UNSURE} (485 T901)");
    assert!(judge.contains(&told), "{judge}");
    assert_eq!(of_type(&calls, "round-arbiter"), 0);
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_code_fault_alone_owes_a_round_that_names_its_task() {
    let code = "DRIFTED - x; fix: code; effect: a safe write is refused";
    let known = "DRIFTED - known (485 T901): x; fix: code; effect: a safe write is refused";
    let first = drifted(&[(UNSURE, code)]);
    let (result, calls) = drift_run(&json!([first, drifted(&[(UNSURE, known)])]), &json!({}));
    ends(&result, "; fallback none");
    assert!(prompt_of(&calls, NAMED).contains("485 T901"));

    // a fault the second pass finds is filed and named too, with no third pass; what is left of the text is the arbiter's
    let text = "CANNOT-TELL - needs y";
    let second = drifted(&[(UNSURE, known), (STRAY, code), (CARD, text)]);
    let (result, calls) = drift_run(&json!([first, second]), &json!({}));
    ends(&result, "; fallback none");
    assert!(result.contains("close: 485 T901 485 T903;"), "{result}");
    let naming = prompt_of(&calls, NAMING);
    let ok = naming.contains("485 T903") && !naming.contains("485 T901");
    assert!(ok, "{naming}");
    let ask = prompt_of(&calls, "runner X-drift ask");
    let ok = ask.contains(CARD) && !ask.contains(STRAY) && !ask.contains(UNSURE);
    assert!(ok, "{ask}");
    assert_eq!(of_type(&calls, "process-drift"), 2);

    // a known mark naming a task this run did not file settles nothing
    let other = "DRIFTED - known (485 T5): x; fix: code; effect: a safe write is refused";
    let (_, calls) = drift_run(&json!([drifted(&[(UNSURE, other)])]), &json!({}));
    assert!(!prompt_of(&calls, "runner drift1 code 1 file").is_empty());
}

// A fault whose example quotes made-up requirement ids. Filed whole, the ids would be read by spec-lint as ones the feature's spec must
// define, task-add would refuse the line and the close-out would stop there.
const STALE: &str = r#"DRIFTED - NAMED_ELSEWHERE (`\b\d{3}(?:'s)?\s+$`) also matches the digits of a preceding FR or SC id, where why.md passes only "an id written after another feature's number"; fix: code; effect: a wrong write passes, as in `FR-001 FR-404` the undefined FR-404 is taken for another feature's and not reported"#;

#[test]
fn a_verdict_s_requirement_ids_are_filed_in_a_form_spec_lint_passes() {
    let found = json!([drifted(&[(UNSURE, STALE)])]);
    let (_, calls) = drift_run(&found, &json!({}));
    let filed = prompt_of(&calls, "runner drift1 code 1 file");
    let said = "as in FR 001 FR 404 the undefined FR 404 is taken";
    assert!(filed.contains(said) && !filed.contains("FR-"), "{filed}");

    // a fix round's title, which carries a verdict's words too
    let item = "process_drift at docs/process/X/why.md, SC-012a as in FR-404 (the card omits it)";
    let text = "DRIFTED - the card omits it; fix: claim; effect: a reader is misled";
    let scene = json!({
        "format": [0], "drift": [drifted(&[(CARD, text)])], "apply": [1], "applied": [set_aside(&[item])],
        "facts": [{"count": 0, "text": format!("process-format: X - 0 finding(s)\nLEFT: {item}")}],
        "runner": {
            "drift1 bundle": [{"line": "BUNDLE", "path": CLAIMS}],
            "process-drift fix round file": [{"line": "T999", "prompt": BRIEF}],
        },
    });
    let (_, calls) = scene_run(&json!({}), "", &scene);
    let filed = prompt_of(&calls, "runner process-drift fix round file");
    assert!(filed.contains("why.md, SC 012a as in FR 404\""), "{filed}");
}

#[test]
fn a_code_fault_s_filing_refused_stops_at_that_step() {
    let code = "DRIFTED - x; fix: code; effect: none";
    let found = json!([drifted(&[(UNSURE, code)])]);
    for no in [
        json!({"ok": false, "line": "task-add: refused"}),
        json!({"line": "filed"}),
    ] {
        let (result, calls) = drift_run(&found, &json!({"drift1 code 1 file": [no]}));
        let ok = result.contains("STOPPED at step 4")
            && result.contains("rerun: 'drift1 code 1 file'")
            && result.contains(no["line"].as_str().unwrap());
        assert!(ok, "{result}");
        assert_eq!(of_type(&calls, "builder"), 0);
    }
}

// Two drift replies of a real close-out, shortened. Neither owes a builder: the text is verdict-apply's to mend, and the filed faults are
// named by the runner, in the close-out's tree.
const ROLLBACK: &str = "Makefile::.PHONY#BUILDER_TREES_FROM_POOL@2";
const RULES: &str =
    "docs/process/worktrees/part-3.md::The tree rules in full#BUILDER_TREES_FROM_POOL@2";
const GUARD: &str =
    "rust/guard/run_state/src/guards/builder_pool_hooks.rs::(file)#BUILDER_TREES_FROM_POOL";
const T81_TEXT: &str = "DRIFTED - the rollback is deliberate and refuses a held entry, so the decision's words should name it as the exception; fix: claim; effect: a rollback removes warm pool trees by a route the decision and the drop's help say does not exist";
const HELP: &str =
    "DRIFTED - the help should name that exception; fix: code; effect: none (help text only)";

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.text_fix_applied.
#[test]
fn t81_s_two_drift_replies_owe_no_builder() {
    let message = "DRIFTED - ADD should name `.worktrees/`; fix: code; effect: a session is told the wrong directory";
    let known = "DRIFTED - known (485 T901): ADD names the old one; fix: code; effect: the same";
    let unread = "CANNOT-TELL - needed: walk's reading of a `git worktree remove` operand";
    let at_2 = format!("{GUARD}@2");
    let first = drifted(&[(ROLLBACK, T81_TEXT), (GUARD, message)]);
    let second = drifted(&[
        (ROLLBACK, HELP),
        (RULES, HELP),
        (GUARD, known),
        (&at_2, unread),
    ]);
    let two = json!({"drift2 code 2 file": [{"line": "T904"}]});
    let (result, calls) = drift_run(&json!([first, second]), &two);
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "builder"), 0);
    assert_eq!(of_type(&calls, "verdict-apply"), 1);
    assert!(result.contains("fix rounds 0 (none)"), "{result}");
    let named = prompt_of(&calls, NAMING);
    let ok = named.contains("485 T903") && named.contains("485 T904");
    assert!(ok, "{named}");
    let ask = prompt_of(&calls, "runner X-drift ask");
    assert!(ask.contains(&at_2) && !ask.contains(ROLLBACK), "{ask}");
}

#[test]
fn a_drift_finding_with_effect_none_is_listed_and_starts_no_second_round() {
    let text = "DRIFTED - the card says one; fix: claim; effect: none";
    let found = json!([drifted(&[(CARD, text), (ROLLBACK, HELP)])]);
    let (result, calls) = drift_run(&found, &json!({}));
    ends(&result, "; fallback none");
    let listed = format!("effect none, listed: {CARD}, {ROLLBACK};");
    assert!(result.contains(&listed), "{result}");
    assert_eq!(of_type(&calls, "process-drift"), 1);
    assert_eq!(of_type(&calls, "verdict-apply"), 0);
    // the code's is filed and named, as any fix that changes code
    assert!(prompt_of(&calls, NAMED).contains("485 T901"));
}

// What verdict-apply and the fix-reader leave of the text, and a MISLABELED citation, are the builder's, which changes no code.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.text_fix_applied.
#[test]
fn a_drift_text_fix_left_over_goes_to_the_builder() {
    let text = "DRIFTED - the card omits it; fix: claim; effect: a reader is misled";
    let item = "process_drift at docs/process/X/CLAUDE.md (the citation comment must change)";
    let found = drifted(&[(CARD, text), (STRAY, "MISLABELED - should be GUESS")]);
    let left = format!("process-format: X - 0 finding(s)\nLEFT: {item}");
    let run = |drift: &Value, count: i64, steps: &Value| {
        let mut runner = json!({
            "drift1 bundle": [{"line": "BUNDLE", "path": CLAIMS}],
            "process-drift fix round file": [{"line": "T999", "prompt": BRIEF}],
        });
        let over = steps.as_object().unwrap().clone();
        runner.as_object_mut().unwrap().extend(over);
        let scene = json!({
            "format": [0], "drift": [drift], "apply": [count], "applied": [set_aside(&[item])],
            "facts": [{"count": 0, "text": left}], "runner": runner,
        });
        scene_run(&json!({}), "", &scene)
    };
    let (result, calls) = run(&found, 1, &json!({}));
    ends(&result, "; fallback none");
    let sent = prompt_of(&calls, FIX_ROUND);
    let ok = [item, STRAY, "CHANGE NO CODE", "no tests"]
        .iter()
        .all(|w| sent.contains(w));
    assert!(ok, "{sent}");
    // an apply refused leaves its whole verdict
    let sent = prompt_of(&run(&found, -1, &json!({})).1, FIX_ROUND);
    assert!(sent.contains("verdict-apply refused"), "{sent}");
    // a refused step, the text verdict's or the naming's, stops the close-out by its name
    let fault = "DRIFTED - x; fix: code; effect: a safe write is refused";
    let fault = drifted(&[(UNSURE, fault)]);
    let no = json!([{"ok": false, "line": "disk full"}]);
    for (drift, step) in [(&found, "drift1 text verdict"), (&fault, "drift1 naming")] {
        let over = json!({step: no, "drift1 code 1 file": [{"line": "T901"}]});
        let (result, _) = run(drift, 1, &over);
        let ok = result.contains("STOPPED at step 4 - disk full")
            && result.contains(&format!("rerun: '{step}'"));
        assert!(ok, "{result}");
    }
}

// Five drift claims of a real close-out, whole. Pasted as they stand into the history entry's Weighed bullet they would make a line of
// over 3,000 bytes with a guard's exemption token (`CONFLICT_MARKERS_OK=`) outside backticks, which check process-idents refuses.
const MARKERS: &str = "rust/guard/shared/hooks/src/guards/conflict_marker_hooks.rs";
const T92: [(&str, &str); 5] = [
    (
        "(file)",
        r#"DRIFTED - the refusal text (lines 360-361) says a file that carries a marker on purpose, "a fixture, a doc about merges", passes with CONFLICT_MARKERS_OK="<reason>" in the command, where why.md says "A tracked file that will keep its markers, a fixture included, takes `file_declares` instead"; the text never names the in-file line, nor CLAUDE.md's "resolve the file in one command, then add it in the next"; fix: code; effect: a builder who follows the message commits the fixture, then make static and the push refuse it"#,
    ),
    (
        "each_git",
        r#"DRIFTED - pieces are split on && || ; | but not on a newline, and a piece whose first word is cd is dropped whole (`toks[0] == "cd"` ... `continue`, lines 264-267), where CLAUDE.md says the command's "`cd`, `-C` and `VAR=` words followed"; why.md's filed gap is only "a git call on a later line than another", not one on the line after a cd; fix: code; effect: a wrong write passes: `cd <tree>` then `git add -A` on the next line is never read, so a conflicted file is staged"#,
    ),
    (
        "exemption_reason",
        r#"DRIFTED - the marks stripped are whitespace and `#*:/;-` (line 60), so `<!-- CONFLICT_MARKERS_OK: <reason> -->` is no declaration, where CLAUDE.md allows the token "at the start of a line (after a comment's marks)"; fix: code; effect: refuses good work: a Markdown or HTML file that declares itself in its own comment form is still refused by every check and not listed by make audit"#,
    ),
    (
        "index_conflicted",
        r#"DRIFTED - it returns early when pathspecs(args) is not empty (line 228), and pathspecs counts any word without a leading dash: a redirection (`2>&1`, which shlex as used here appears to keep as a word; its source is not in the bundle), the value of `-C`, `--fixup` or `--trailer`, or the later words of a message cut at a `;` or `|`; CLAUDE.md says "a commit is judged by its staged copies too" unless paths are named; fix: code; effect: a wrong write passes: `git commit -C HEAD` or `git commit -m x 2>&1 | tail` commits a file staged with its markers and mended on disk alone"#,
    ),
    (
        "staged_by",
        r#"DRIFTED - git prints the paths of `add --dry-run`, `diff --name-only` and `status --porcelain` relative to the repository's root, but added and committed join them to the directory the command runs in (lines 147, 185, 191, 201), so from a subdirectory the path is wrong, the read fails and the file is skipped, where why.md says the cd and -C are followed "so that git is asked where the command would run it"; fix: code; effect: a wrong write passes: `cd rust && git add .` stages a conflicted rust/x.rs (read as rust/rust/x.rs), and `git commit -a` or `git commit <path>` from there commits one"#,
    ),
];

// The history entry the run's naming step writes for `claims`, each a symbol of [`MARKERS`] and its ruling.
fn entry_of(claims: &[(&str, &str)]) -> String {
    let keyed: Vec<(String, &str)> = claims
        .iter()
        .map(|(symbol, ruled)| (format!("{MARKERS}::{symbol}#X"), *ruled))
        .collect();
    let lines: Vec<(&str, &str)> = keyed.iter().map(|(k, r)| (k.as_str(), *r)).collect();
    let passes = json!([drifted(&lines), drifted(&[(CARD, "IN-STEP - ok")])]);
    let (result, calls) = drift_run(&passes, &json!({}));
    ends(&result, "; fallback none");
    let prompt = prompt_of(&calls, NAMED);
    let from = prompt.split_once("<<<TEXT\n").unwrap().1;
    let (entry, then) = from.split_once("\nTEXT>>>").unwrap();
    // the check reads the entry before anything is committed
    let check = then.find("check process-idents").unwrap();
    assert!(check < then.find(" commit -m ").unwrap(), "{then}");
    entry.to_owned()
}

// The bullet of `entry` labeled `label`, its label cut.
fn bullet<'a>(entry: &'a str, label: &str) -> &'a str {
    let opens = format!("- **{label}**: ");
    entry
        .lines()
        .find_map(|l| l.strip_prefix(&opens))
        .unwrap_or("")
}

#[test]
fn the_entry_of_t92_s_five_claims_holds_the_history_format() {
    let entry = entry_of(&T92);
    let labels: Vec<&str> = entry
        .lines()
        .skip(2)
        .map(|l| l.split(": ").next().unwrap())
        .collect();
    let four = ["Weighed", "Taken", "Rejected", "Reopens"].map(|l| format!("- **{l}**"));
    assert_eq!(labels, four, "{entry}");

    // a short sentence a claim, its escape and tags in backticks
    let weighed = bullet(&entry, "Weighed");
    let said = [
        "`conflict_marker_hooks.rs` (485 T901): the refusal text says a file that carries a marker on purpose, \"a fixture, a doc about merges\", passes with `CONFLICT_MARKERS_OK=\"<reason>\"` in the command. ",
        "`each_git` in `conflict_marker_hooks.rs` (485 T901): pieces are split on && || ; | but not on a newline, and a piece whose first word is cd is dropped whole. ",
        "(485 T901): the marks stripped are whitespace and `#*:/;-`, so `<!-- CONFLICT_MARKERS_OK: <reason> -->` is no declaration. ",
        "(485 T901): it returns early when pathspecs(args) is not empty, and pathspecs counts any word without a leading dash: a redirection, the value of `-C`, `--fixup` or `--trailer`, or the later words of a message cut at a `;` or `|`. ",
        "(485 T901): git prints the paths of `add --dry-run`, `diff --name-only` and `status --porcelain` relative to the repository's root, but added and committed join them to the directory the command runs in.",
    ];
    for words in said {
        assert!(weighed.contains(words), "{words}\n{weighed}");
    }
    assert!(weighed.len() < 1_400, "{weighed}");
    let bare: String = entry.split('`').step_by(2).collect();
    assert!(!bare.contains("_OK") && !bare.contains('<'), "{bare}");

    // why the text was not moved, by what the faults do; what would overturn the choice, never the fix that carries it out
    let rejected = bullet(&entry, "Rejected");
    let ok = rejected.starts_with("the text brought to the code")
        && rejected.contains("`cd <tree>` then `git add -A` on the next line is never read");
    assert!(ok && rejected.len() < 1_000, "{rejected}");
    let reopens = bullet(&entry, "Reopens");
    let ok = reopens.starts_with("a case in which the code as found is right: a builder who follows the message commits the fixture, then make static and the push refuse it (485 T901); ")
        && !reopens.contains("refusing correct work");
    assert!(ok, "{reopens}");
}

// Each entry's Reopens says what would overturn its own rule: one stock line for every decision is ruled BROKEN by the closing format run.
#[test]
fn the_entry_s_reopens_is_what_the_judge_said_would_overturn_each_rule() {
    let told = "DRIFTED - ADD names the old directory; fix: code; effect: a session is sent to the wrong path; reopens: the lane's tree moves out of the pool; decided: \"in the pool\"";
    let bare = "DRIFTED - it holds no bound; fix: code; effect: none";
    let claims = drifted(&[
        (UNSURE, told),
        (&format!("{UNSURE}@2"), told),
        (STRAY, bare),
    ]);
    let (result, calls) = drift_run(&json!([claims]), &json!({}));
    ends(&result, "; fallback none");
    // the judge is asked for it, and it goes into no task line
    let asked = prompt_of(&calls, "process-drift drift1");
    assert!(asked.contains("`; reopens: `"), "{asked}");
    let filed = prompt_of(&calls, "runner drift1 code 1 file");
    let ok = filed.contains("the wrong path; decided: in the pool") && !filed.contains("reopens");
    assert!(ok, "{filed}");
    // once for one event; a note that gives none names its own fault's place
    let named = prompt_of(&calls, NAMED);
    let line = "- **Reopens**: the lane's tree moves out of the pool (485 T901); a case in which the code as found is right, in `stray.rs` (485 T902).\n";
    assert!(named.contains(line), "{named}");
}

#[test]
fn a_drift_note_of_an_odd_shape_still_makes_a_short_entry() {
    let long = format!("DRIFTED - `{}`; fix: code; effect: none", "x".repeat(400));
    let run_on = format!("DRIFTED - {}; fix: code", "word ".repeat(100).trim());
    let odd = "DRIFTED - one `tick, then FOO_OK and <b>; fix: code; effect: none";
    let entry = entry_of(&[("a", odd), ("b", &long), ("c", &run_on)]);
    let weighed = bullet(&entry, "Weighed");
    // an unpaired backtick quotes nothing; a clause with no place to cut is left to its task; a run-on one is cut at a word
    let ok = weighed.contains(": one tick, then `FOO_OK` and `<b>`. ")
        && weighed.contains("`b` in `conflict_marker_hooks.rs` (485 T901). ")
        && weighed.ends_with(" word word ...");
    assert!(ok && weighed.len() < 700, "{weighed}");
    let rejected = "the text brought to the code: it would make the fault the rule.";
    assert_eq!(bullet(&entry, "Rejected"), rejected);
}

// Two drift claims on one file, judged with the decision as it stood before the conversion. The first is behavior the file's header states
// as chosen, so the text is mended; the second breaks what the old decision says, so it alone is filed. A judge given the conversion's text
// alone would rule both the code's.
const TMP: &str = "rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/tmp.rs";

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.old_decision_names_the_side.
#[test]
fn a_conversion_files_only_a_fault_the_old_decision_supports() {
    let landed = format!("{TMP}::landed#X");
    let outputs = format!("{TMP}::outputs#X");
    let bare = "DRIFTED - `shared` counts only starts within the day, where why.md says \"a number another feature shares is left\"; fix: code; effect: a wrong write passes: another feature's scratch goes";
    let chosen = "DRIFTED - why.md's \"a number another feature shares is left\" drops the day the header states (451 T158): say \"started within the day\"; fix: claim; effect: a reader is told more is kept";
    let held = "DRIFTED - it takes a held file; decided: \"never a directory a live process or build holds\"; fix: code; effect: a live file goes";
    let ungrounded = replied(&[(&landed, bare), (&outputs, held)]);
    let ruled = replied(&[(&landed, chosen), (&outputs, held)]);
    let known =
        "DRIFTED - known (485 T901): it takes a held file; fix: code; effect: a live file goes";
    let settled = replied(&[(&landed, "IN-STEP - ok"), (&outputs, known)]);

    // the first reply names no ground for one: asked again, that one named, and the second is what is acted on
    let (result, calls) = drift_run(&json!([ungrounded, ruled, settled]), &json!({}));
    ends(&result, "; fallback none");
    let bundle = prompt_of(&calls, "runner drift1 bundle");
    assert!(bundle.contains("IDENT=X OLD=X\n"), "{bundle}");
    let asks: Vec<&str> = calls
        .iter()
        .filter(|c| c["label"] == "process-drift drift1")
        .map(|c| c["prompt"].as_str().unwrap())
        .collect();
    assert_eq!(asks.len(), 2);
    let told = |p: &str| p.contains("X was converted: read its old decision and history first");
    assert!(asks.iter().all(|p| told(p)), "{asks:?}");
    let again = asks[1].split_once("ASKED AGAIN: ").unwrap().1;
    let ok = again.contains(&landed) && !again.contains(&outputs);
    assert!(ok && !asks[0].contains("ASKED AGAIN"), "{again}");
    let filed = prompt_of(&calls, "runner drift1 code 1 file");
    let ok = filed.contains(&outputs) && !filed.contains(&landed);
    assert!(ok, "{filed}");
    assert!(prompt_of(&calls, "runner drift1 text verdict").contains(&landed));
    // the history entry says what decided the text that stands
    let named = prompt_of(&calls, NAMED);
    let taken = "the text stands, decided before the conversion (\"never a directory a live process or build holds\"), and the code is to follow, filed as 485 T901.";
    let ok = named.contains(taken) && !named.contains("landed");
    assert!(ok, "{named}");

    // a second reply that judged nothing leaves the first to make claims-checked's refusal
    let nothing = json!({"verdict": "none", "count": 0, "text": "no"});
    let refused = json!({"drift1 record": [{"ok": false, "line": "REFUSED line"}]});
    let (result, _) = drift_run(&json!([replied(&[(&landed, bare)]), nothing]), &refused);
    let ok = result.contains("STOPPED at step 4 - REFUSED line");
    assert!(ok, "{result}");

    // another procedure's close-out has no old text to ask for
    let other = json!({"procedure": "verdict-apply"});
    let one = json!([
        replied(&[(&landed, bare)]),
        replied(&[(&landed, "IN-STEP - ok")])
    ]);
    let (_, calls) = drift_run_with(&other, &one, &json!({}));
    let bundle = prompt_of(&calls, "runner drift1 bundle");
    assert!(bundle.contains("IDENT=X\n"), "{bundle}");
    let named = prompt_of(&calls, NAMED);
    let ok = named.contains("the text stands and the code is to follow");
    assert!(ok, "{named}");
    assert!(!told(&prompt_of(&calls, "process-drift drift1")));
}

// The naming step's own command run on `root`, as the runner runs it: its text written, then the command up to its checks. Whether it
// answered ok, and what it printed.
fn named_in(root: &std::path::Path, prompt: &str) -> (bool, String) {
    let (_, from) = prompt.split_once("<<<TEXT\n").unwrap();
    let (entry, then) = from.split_once("\nTEXT>>>\nThen run: ").unwrap();
    std::fs::write(root.join("entry.md"), format!("{entry}\n")).unwrap();
    let (ask, _) = then.split_once(" && make process-refs").unwrap();
    let saved = ask.split_once("cat ").unwrap().1.split(';').next().unwrap();
    let ask = ask.replace(saved, "entry.md");
    let ran = std::process::Command::new("bash")
        .args(["-c", &ask])
        .current_dir(root)
        .output()
        .unwrap();
    let said = String::from_utf8(ran.stdout).unwrap();
    (ran.status.success(), said)
}

// A rerun counts its drift passes from 1 again, so its entry takes a mark an earlier run's entry holds (502 T61, 519 T49): the entry
// is skipped only where each task filed is named under that mark.
#[test]
fn a_rerun_names_its_new_faults_beside_an_entry_of_the_same_mark() {
    let d = l7r_base::tempdir::TempDir::new("close-out-naming");
    let history = d.path().join("docs/process/X/history.md");
    std::fs::create_dir_all(history.parent().unwrap()).unwrap();
    std::fs::write(&history, "# X\n").unwrap();
    let code = "DRIFTED - x; fix: code; effect: a safe write is refused";
    let naming = |ids: [&str; 2]| {
        let over = json!({"drift1 code 1 file": [{"line": ids[0]}], "drift1 code 2 file": [{"line": ids[1]}]});
        let passes = json!([
            drifted(&[(UNSURE, code), (STRAY, code)]),
            drifted(&[(CARD, "IN-STEP - ok")])
        ]);
        let args = json!({"tree": d.path().to_str().unwrap()});
        prompt_of(&drift_run_with(&args, &passes, &over).1, NAMED)
    };
    let entries = || {
        let text = std::fs::read_to_string(&history).unwrap();
        (text.matches("\n## ").count(), text)
    };

    let first = naming(["T901", "T902"]);
    assert_eq!(named_in(d.path(), &first), (true, String::new()));
    assert_eq!(entries().0, 1);
    // a rerun that files the same tasks appends none twice, also where a fix round has wrapped a task's name over two lines
    let wrapped = entries().1.replace("485 T902", "485\n  T902");
    std::fs::write(&history, wrapped).unwrap();
    assert_eq!(named_in(d.path(), &first), (true, String::new()));
    assert_eq!(entries().0, 1);

    // new tasks under the same mark are named, T90 not taken for T901, and a task named in another entry counts for nothing
    let other = format!(
        "{}\n## Another entry\n\n- **Taken**: 485 T90.\n",
        entries().1
    );
    std::fs::write(&history, other).unwrap();
    let second = naming(["T90", "T902"]);
    assert_eq!(named_in(d.path(), &second), (true, String::new()));
    let (n, text) = entries();
    let ok = n == 3 && text.ends_with('\n') && text.contains("filed as 485 T90, 485 T902.");
    assert!(ok, "{text}");
    assert_eq!(named_in(d.path(), &second), (true, String::new()));
    assert_eq!(entries().0, 3);

    // an entry saved without a task it should name stops the step, which says so
    let short = naming(["T903", "T904"]);
    let (head, then) = short.split_once("\nTEXT>>>").unwrap();
    let lost = format!("{}\nTEXT>>>{then}", head.replace("T904", "T9"));
    let (ok, said) = named_in(d.path(), &lost);
    let told = "docs/process/X/history.md does not name each of 485 T903, 485 T904 under (485 T136, drift run 1)";
    assert!(!ok && said.trim() == told, "{said}");
}
