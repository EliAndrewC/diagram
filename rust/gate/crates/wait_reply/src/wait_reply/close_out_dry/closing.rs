// The close-out's closing format run: the text it wrote after its last process-format run (a drift fix, the entry naming the filed
// faults) is judged once before the record.

use serde_json::{json, Value};

use super::drift::drifted;
use super::{ends, of_type, prompt_of, scene_run, set_aside, CLAIMS};

const FAULT: &str = "rust/guard/src/guards/stray.rs::(file)#X";
const BUNDLE: &str = "runner format-close bundle";
const JUDGE: &str = "process-format format-close";
const SAVED: &str = "/t/karo-close-out/485-T136-format-close.md";
const NEW: &str = "/t/karo-close-out/485-T136-format-close-new.md";

// A run passed by process-format run 1 whose drift step files and names one fault of the code, the closing run owed and finding
// `count`, `over` the scene's other lists and `steps` the runner's other steps.
fn closing(args: &Value, count: i64, over: &Value, steps: &Value) -> (String, Vec<Value>) {
    let mut runner = json!({
        "drift1 bundle": [{"line": "BUNDLE", "path": CLAIMS}],
        "drift1 code 1 file": [{"line": "T901"}],
        "format-close bundle": [{"line": "BUNDLE", "path": "/c/karo-process-format/9"}],
        "format-close sort": [{"line": "", "text": "", "count": count, "path": NEW}],
        "X-format-close ask": [{"line": "ask:X-format-close", "path": "/b/MANIFEST.md"}],
    });
    let add = |to: &mut Value, from: &Value| {
        let from = from.as_object().unwrap().clone();
        to.as_object_mut().unwrap().extend(from);
    };
    add(&mut runner, steps);
    let fault = "DRIFTED - x; fix: code; effect: a safe write is refused";
    let counts = if args["format"].is_null() {
        json!([0, count])
    } else {
        json!([count])
    };
    let mut scene = json!({
        "format": counts,
        "drift": [drifted(&[(FAULT, fault)])],
        "arbiter": [{"verdict": "accept", "count": 1, "text": "{\"ruling\": \"accept\"}"}],
        "runner": runner,
    });
    add(&mut scene, over);
    scene_run(args, "", &scene)
}

fn at(calls: &[Value], label: &str) -> usize {
    let found = calls.iter().position(|c| c["label"] == label);
    assert!(found.is_some(), "no {label}");
    found.unwrap()
}

// Text a close-out writes after its last format run would otherwise be recorded with no format check, and much of what such a check finds
// stands there.
#[test]
fn the_text_written_after_the_last_format_run_is_judged_once_before_the_record() {
    let none = json!({});
    let (result, calls) = closing(&none, 0, &none, &none);
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "process-format"), 2);
    let ran = prompt_of(&calls, BUNDLE);
    let cmd = "make process-format-bundle IDENTS=X CHANGED=1 PREVIOUS=/t/karo-close-out/485-T136-format1.md";
    assert!(ran.contains(cmd), "{ran}");
    let order = [
        "runner drift1 naming",
        "runner triage2 bundle",
        BUNDLE,
        JUDGE,
        "runner record",
    ];
    let order = order.map(|l| at(&calls, l));
    assert!(order.is_sorted(), "{order:?}");
    let judge = prompt_of(&calls, JUDGE);
    assert!(judge.contains("/c/karo-process-format/9/X.md"), "{judge}");
    let record = prompt_of(&calls, "runner record");
    assert!(record.contains(&format!("FORMAT={SAVED} ")), "{record}");
    assert_eq!(of_type(&calls, "verdict-apply"), 0);
    assert!(result.contains("closing run PASS;"), "{result}");

    // nothing written since, refs.json left out: no run, and the last run's verdict recorded
    let no = "process-format-bundle: none owed - no file of X but refs.json changed";
    for said in [json!({"line": "NONE"}), json!({"line": "", "text": no})] {
        let steps = json!({"format-close bundle": [said]});
        let (result, calls) = closing(&none, 0, &none, &steps);
        ends(&result, "; fallback none");
        assert_eq!(of_type(&calls, "process-format"), 1);
        let record = prompt_of(&calls, "runner record");
        assert!(record.contains("485-T136-format1.md"), "{record}");
        assert!(result.contains("closing run none owed;"), "{result}");
    }
}

// Its findings are applied once; what verdict-apply leaves and what stands on text an earlier run saw go to the arbiter in one ask,
// with no fix-reader, no builder and no further run
#[test]
fn the_closing_run_s_findings_are_applied_once_and_the_rest_ruled() {
    let none = json!({});
    let (result, calls) = closing(&none, 2, &none, &none);
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "process-format"), 2);
    let sent = prompt_of(&calls, "verdict-apply apply-close");
    assert!(sent.contains(&format!("VERDICT={NEW}")), "{sent}");
    assert_eq!(of_type(&calls, "round-arbiter"), 0);
    let record = prompt_of(&calls, "runner record");
    assert!(record.contains(&format!("FORMAT={SAVED} ")), "{record}");

    let aside = "reasons_sourced at docs/process/X/why.md (its source is not in the verdict)";
    let mut over = json!({"apply": [1], "applied": [set_aside(&[aside])]});
    let old = "terse_card at docs/process/X/CLAUDE.md: \"w\" (first seen in run 1)";
    let steps = json!({"format-close sort": [{"text": old, "count": 1, "path": NEW}]});
    let (result, calls) = closing(&none, 2, &over, &steps);
    ends(&result, "; fallback none");
    for no in ["fix-reader", "builder"] {
        assert_eq!(of_type(&calls, no), 0, "{no}");
    }
    let ask = prompt_of(&calls, "runner X-format-close ask");
    // a finding's own quotation ends no shell word
    let bare = old.replace('"', "");
    assert!(ask.contains(aside) && ask.contains(&bare), "{ask}");
    let record = prompt_of(&calls, "runner record");
    let ruled = "RULED=ask:X-format-close\n";
    let back = "run it again with FORMAT=/t/karo-close-out/485-T136-X-format-close-ruling.md";
    assert!(record.contains(ruled) && record.contains(back), "{record}");

    // any other ruling stops for the session's fixes, the ruling the format verdict of its resume
    over["arbiter"] =
        json!([{"verdict": "continue", "count": 0, "text": "{\"ruling\": \"continue\"}"}]);
    let (result, calls) = closing(&none, 2, &over, &steps);
    let resume = "format: '/t/karo-close-out/485-T136-X-format-close-ruling.md'";
    let ok = result.contains("STOPPED at step 4") && result.contains(resume);
    assert!(ok, "{result}");
    assert!(prompt_of(&calls, "runner record").is_empty());

    // an apply refused leaves every finding; a card's size alone leaves none
    let (_, calls) = closing(&none, 2, &json!({"apply": [-1]}), &none);
    let ask = prompt_of(&calls, "runner X-format-close ask");
    assert!(ask.contains("verdict-apply refused"), "{ask}");
    let over = json!({"apply": [1], "applied": [super::SIZE_ALONE]});
    let (result, calls) = closing(&none, 2, &over, &none);
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "round-arbiter"), 0);
}

// After a third run, the verdict it follows is that run's new ground alone, so a finding the arbiter accepted is not judged again
#[test]
fn a_closing_run_after_the_third_follows_its_new_ground() {
    let none = json!({});
    let over = json!({"format": [1, 1, 1, 0]});
    let (result, calls) = closing(&none, 0, &over, &none);
    ends(&result, "; fallback none");
    let ran = prompt_of(&calls, BUNDLE);
    let follows = "PREVIOUS=/t/karo-close-out/485-T136-format3-new.md";
    assert!(ran.contains(follows), "{ran}");
}

// A resume given its format owes the run as any close-out does, against the last run's verdict on disk, so that the session's fixes after
// a third run's ruling are read even where the drift step wrote nothing. The exception is the closing run's own ruling, which binds with
// no second run.
#[test]
fn a_resume_is_judged_but_for_the_closing_run_s_own_ruling() {
    let none = json!({});
    let quiet = json!({"drift1 bundle": [{"line": "NONE"}]});
    let given = json!({"format": "/t/485-T136-X-format-ruling.md"});
    for steps in [&none, &quiet] {
        let (result, calls) = closing(&given, 0, &none, steps);
        ends(&result, "; fallback none");
        let ran = prompt_of(&calls, BUNDLE);
        let names = "grep -sHm1 '^BUNDLE: ' /t/485-T136-X-format-ruling.md /t/karo-close-out/485-T136-format-close-new.md";
        assert!(ran.contains(names), "{ran}");
        let record = prompt_of(&calls, "runner record");
        assert!(record.contains(&format!("FORMAT={SAVED} ")), "{record}");
    }

    let own = "/t/karo-close-out/485-T136-X-format-close-ruling.md";
    let (result, calls) = closing(&json!({"format": own}), 0, &none, &none);
    ends(&result, "; fallback none");
    assert!(prompt_of(&calls, BUNDLE).is_empty());
    let record = prompt_of(&calls, "runner record");
    assert!(record.contains(&format!("FORMAT={own} ")), "{record}");
}

// The file a command's `<name>=` names, its shell run over the verdicts saved in a scratch directory: each a file name and the time
// of the run whose bundle it was given on, none for a ruling.
fn picked(command: &str, name: &str, saved: &[(&str, &str)]) -> String {
    let dir = karo_gate_core::ci::fixtures::scratch("close-out-newest");
    for (file, run) in saved {
        let bundle = format!(
            "BUNDLE: /c/karo-process-format/{run}/X.md\nprocess-format: X - 1 finding(s)\n"
        );
        let ruling = "{\"ruling\": \"continue\"}".to_owned();
        std::fs::write(dir.join(file), if run.is_empty() { ruling } else { bundle }).unwrap();
    }
    let word = command.split_once(name).unwrap().1.lines().next().unwrap();
    let here = word.replace("/t/karo-close-out", &dir.to_string_lossy());
    let mut shell = std::process::Command::new("bash");
    let out = shell.arg("-c").arg(format!("printf '%s\\n' {here}"));
    let said = String::from_utf8(out.output().unwrap().stdout).unwrap();
    let path = said.lines().next().unwrap();
    path.rsplit('/').next().unwrap().to_owned()
}

// A resume past its closing run that is given an earlier run's verdict would be judged by the diff since that run, and its record refused
// for a finding already fixed (S1365): the newest verdict on disk is the one followed and, where no further run is owed, recorded.
#[test]
fn a_resume_follows_and_records_the_newest_verdict_whichever_it_is_given() {
    let (run3, new3) = ("485-T136-format3.md", "485-T136-format3-new.md");
    let (close, new) = ("485-T136-format-close.md", "485-T136-format-close-new.md");
    let ruling = "485-T136-X-format-ruling.md";
    let (t2, t3, t4) = ("20261224T095906Z", "20261224T100114Z", "20261224T105001Z");
    let none = json!({});
    let nothing = json!({"format-close bundle": [{"line": "NONE"}]});
    let past = [(run3, t3), (new3, t3), (close, t4), (new, t4), (ruling, "")];
    let stale = [
        (run3, t4),
        (close, t3),
        (new, t3),
        ("485-T136-format2.md", t2),
    ];
    let cases = [
        // given, on disk, followed, recorded
        (run3, &past[..], new, close),
        (close, &past[..], close, close),
        (ruling, &past[..], new, ruling),
        // the time decides, not the name: a closing run's file left by an earlier close-out is passed over
        (run3, &stale[..], run3, run3),
    ];
    for (given, saved, followed, recorded) in cases {
        let args = json!({"format": format!("/t/karo-close-out/{given}")});
        let (result, calls) = closing(&args, 0, &none, &nothing);
        ends(&result, "; fallback none");
        let ran = picked(&prompt_of(&calls, BUNDLE), "PREVIOUS=", saved);
        assert_eq!(ran, followed, "given {given}");
        let record = prompt_of(&calls, "runner record");
        let kept = picked(&record, " FORMAT=", saved);
        assert_eq!(kept, recorded, "{given}");
    }
    // a ruling saved under another name is known by its text, which names no bundle
    let args = json!({"format": "/t/karo-close-out/own.md"});
    let (_, calls) = closing(&args, 0, &none, &nothing);
    let saved = [("own.md", ""), (run3, t3)];
    let record = prompt_of(&calls, "runner record");
    assert_eq!(picked(&record, " FORMAT=", &saved), "own.md");
}

#[test]
fn each_step_of_the_closing_run_stops_by_name() {
    let none = json!({});
    let no = json!([{"ok": false, "line": "disk full"}]);
    for step in [
        "format-close bundle",
        "format-close verdict",
        "format-close sort",
        "X-format-close ask",
    ] {
        let over = json!({"apply": [-1]});
        let (result, calls) = closing(&none, 1, &over, &json!({step: no}));
        let ok = result.contains("STOPPED at step 4")
            && result.contains("disk full")
            && result.contains(&format!("rerun: '{step}'"));
        assert!(ok, "{step}: {result}");
        assert!(prompt_of(&calls, "runner record").is_empty());
    }
}

const OTHERS: &str = "TOUCHES rust/a.rs::f#OTHER - its rule changed";

// The steps of a run whose claims are owed a triage again after the closing run: its bundle, and the ident's drift bundle `drift`.
fn owed_again(drift: &Value) -> Value {
    json!({
        "triage3 bundle": [{"line": "BUNDLE", "path": "/c/triage"}],
        "drift3 bundle": [drift],
    })
}

// The closing run edits the decision after its claims were triaged. Recorded on the older triage, the close-out would leave those claims
// owed, and the session would triage them by hand.
#[test]
fn a_closing_run_s_edits_send_the_claims_to_a_triage_again() {
    let none = json!({});
    let over = json!({"triage": [{"verdict": "TOUCHES", "count": 1, "text": OTHERS}]});
    let (result, calls) = closing(&none, 2, &over, &owed_again(&json!({"line": "NONE"})));
    ends(&result, "; fallback none");
    let order = [
        "verdict-apply apply-close",
        "runner triage3 bundle",
        "claims-triage triage3",
        "runner triage3 record",
        "runner drift3 bundle",
        "runner record",
    ];
    let order = order.map(|l| at(&calls, l));
    assert!(order.is_sorted(), "{order:?}");
    // the reply is saved with its bundle's triage.json, which `make procedure-close` reads beside it
    let saved = prompt_of(&calls, "runner triage3 record");
    let dir = "/t/karo-close-out/485-T136-triage3";
    let copied = format!("cp /c/triage/triage.json {dir}/triage.json && make claims-triaged KIND=process BUNDLE=/c/triage REPLY={dir}/reply.md");
    let ok = saved.contains(OTHERS) && saved.contains(&copied);
    assert!(ok, "{saved}");
    let record = prompt_of(&calls, "runner record");
    let given = format!(" TRIAGE={dir}/reply.md");
    assert!(record.contains(&given), "{record}");

    // a closing run that wrote nothing - it passed, or its apply was refused - moved no claim
    for (count, over) in [(0, none.clone()), (2, json!({"apply": [-1]}))] {
        let (result, calls) = closing(&none, count, &over, &none);
        ends(&result, "; fallback none");
        assert!(prompt_of(&calls, "runner triage3 bundle").is_empty());
    }
}

// The pass after the closing run is the last: what it finds in the text is the arbiter's, with no fix round, and a stop in it is the
// close-out's.
#[test]
fn the_claims_pass_after_the_closing_run_has_no_fix_round() {
    let none = json!({});
    let steps = owed_again(&json!({"line": "BUNDLE", "path": CLAIMS}));
    let mut steps = steps.as_object().unwrap().clone();
    let ask = json!([{"line": "ask:X-drift", "path": "/b/MANIFEST.md"}]);
    steps.insert("X-drift ask".to_owned(), ask);
    let fault = "DRIFTED - x; fix: code; effect: a safe write is refused";
    let over = json!({"drift": [
        drifted(&[(FAULT, fault)]),
        drifted(&[(FAULT, "DRIFTED - the text says more; fix: text")]),
    ]});
    let (result, calls) = closing(&none, 2, &over, &json!(steps));
    ends(&result, "; fallback none");
    // the closing run's own apply alone
    assert_eq!(of_type(&calls, "verdict-apply"), 1);
    let ask = prompt_of(&calls, "runner X-drift ask");
    assert!(ask.contains("drift run 3's claims"), "{ask}");
    let record = prompt_of(&calls, "runner record");
    assert!(record.contains("RULED=ask:X-drift\n"), "{record}");

    let no = json!([{"ok": false, "line": "disk full"}]);
    let (result, calls) = closing(&none, 2, &none, &json!({"triage3 bundle": no}));
    let ok = result.contains("STOPPED at step 3 - disk full");
    assert!(ok, "{result}");
    assert!(prompt_of(&calls, "runner record").is_empty());
}

const LEFT: &str = "rust/a.rs::changes#X";
const OTHER_TEXT: &str = "rust/b.rs::shell#X";

// The runner's steps of a run whose second drift pass and the pass after the closing run each find claims.
fn thrice() -> Value {
    json!({
        "drift2 bundle": [{"line": "BUNDLE", "path": CLAIMS}],
        "triage3 bundle": [{"line": "BUNDLE", "path": "/c/triage"}],
        "drift3 bundle": [{"line": "BUNDLE", "path": CLAIMS}],
        "X-drift ask": [{"line": "ask:X-drift", "path": "/b/MANIFEST.md"}],
        "X-drift-close ask": [{"line": "ask:X-drift-close", "path": "/b/MANIFEST.md"}],
    })
}

// A claim an arbiter left standing is found again by the pass after the closing run. Asked again it was refused as already ruled, and the
// close-out could not be recorded; a claim no ruling names is asked under a trigger of its own.
#[test]
fn a_text_claim_the_arbiter_accepted_is_not_asked_again() {
    let none = json!({});
    let left = (LEFT, "DRIFTED - the text says more; fix: text");
    let fresh = (OTHER_TEXT, "DRIFTED - the text says less; fix: text");
    let accept = json!({"verdict": "accept", "count": 1, "text": "{\"ruling\": \"accept\"}"});
    for (third, asked) in [(vec![left], false), (vec![left, fresh], true)] {
        let over = json!({
            "drift": [drifted(&[left]), drifted(&[left]), drifted(&third)],
            "arbiter": [accept, accept],
        });
        let (result, calls) = closing(&none, 2, &over, &thrice());
        ends(&result, "; fallback none");
        assert!(prompt_of(&calls, "runner X-drift ask").contains(LEFT));
        let close = prompt_of(&calls, "runner X-drift-close ask");
        let ok = close.contains(OTHER_TEXT) == asked && !close.contains(LEFT);
        assert!(ok, "{close}");
        let record = prompt_of(&calls, "runner record");
        assert!(record.contains("RULED=ask:X-drift\n"), "{record}");
    }
}

// A close-out started anew after a stop is given the ruling made before it: the claim it names owes no fix round and no ask.
#[test]
fn a_run_given_an_earlier_ruling_neither_mends_nor_asks_its_claims() {
    let args = json!({"drift_ruled": format!("ask:X-drift {LEFT}")});
    let left = (LEFT, "DRIFTED - the text says more; fix: text");
    let over = json!({"drift": [drifted(&[left])]});
    let (result, calls) = closing(&args, 0, &over, &thrice());
    ends(&result, "; fallback none");
    assert_eq!(of_type(&calls, "round-arbiter"), 0);
    assert_eq!(of_type(&calls, "verdict-apply"), 0);
    let record = prompt_of(&calls, "runner record");
    assert!(record.contains("RULED=ask:X-drift\n"), "{record}");
}

// Every arg a stop prints is one the next run takes: the stop on the drift claims named none, and its trigger given as an accept's was
// refused at the record.
#[test]
fn a_ruling_to_go_on_with_the_drift_claims_names_the_args_of_the_next_run() {
    let none = json!({});
    let left = (LEFT, "DRIFTED - the text says more; fix: text");
    let fault = (
        FAULT,
        "DRIFTED - x; fix: code; effect: a safe write is refused",
    );
    let fresh = (OTHER_TEXT, "DRIFTED - the text says less; fix: text");
    let go_on = json!({"verdict": "continue", "count": 0, "text": "{\"ruling\": \"continue\"}"});
    let accept = json!({"verdict": "accept", "count": 1, "text": "{\"ruling\": \"accept\"}"});
    let over = json!({"drift": [drifted(&[left, fault]), drifted(&[left])], "arbiter": [go_on]});
    let (result, calls) = closing(&none, 2, &over, &thrice());
    let args = format!("runs close-out again with format: '/t/karo-close-out/485-T136-format1.md', drift_continued: 'ask:X-drift', filed: ['485 T901 {FAULT}']; last reply");
    let ok = result.contains("STOPPED at step 4 - the arbiter ruled continue on the drift claims")
        && result.contains(&args);
    assert!(ok, "{result}");
    assert!(prompt_of(&calls, "runner record").is_empty());

    // a claim accepted first stays accepted: its ruling is the one RULED= takes, beside the later ruling's own arg
    let over = json!({
        "drift": [drifted(&[left]), drifted(&[left]), drifted(&[left, fresh])],
        "arbiter": [accept, go_on],
    });
    let (result, _) = closing(&none, 2, &over, &thrice());
    let args = format!("format: '/t/karo-close-out/485-T136-format-close.md', drift_ruled: 'ask:X-drift {LEFT}', drift_continued: 'ask:X-drift-close'; last reply");
    assert!(result.contains(&args), "{result}");

    // so does a stop on the closing run's findings, and a format accept's trigger goes on as `ruled`
    let given = json!({"drift_ruled": format!("ask:X-drift {LEFT}"), "drift_continued": "ask:X-drift-close", "ruled": "ask:X-format"});
    let old = json!([{"text": "terse_card at docs/process/X/CLAUDE.md: \"w\" (first seen in run 1)", "path": NEW}]);
    let over = json!({"drift": [drifted(&[left])], "arbiter": [go_on]});
    let mut steps = thrice();
    steps["format-close sort"] = old;
    let (result, _) = closing(&given, 2, &over, &steps);
    let args = format!("format: '/t/karo-close-out/485-T136-X-format-close-ruling.md', drift_ruled: 'ask:X-drift {LEFT}', drift_continued: 'ask:X-drift-close', ruled: 'ask:X-format'; last reply");
    assert!(result.contains(&args), "{result}");
}

// Given the trigger, the next run judges the claims again, records no ruling where none is left, and asks what is left under a subject
// not yet ruled.
#[test]
fn a_run_after_a_ruling_to_go_on_records_no_ruling_and_asks_a_new_subject() {
    let left = (LEFT, "DRIFTED - the text says more; fix: text");
    let clean = json!({"drift1 bundle": [{"line": "NONE"}]});
    let given = |trigger: &str| json!({"format": "/t/f.md", "drift_continued": trigger});
    let (result, calls) = closing(&given("ask:X-drift"), 0, &json!({}), &clean);
    ends(&result, "; fallback none");
    let record = prompt_of(&calls, "runner record");
    assert!(!record.is_empty() && !record.contains("RULED="), "{record}");

    for (trigger, subject) in [
        ("ask:X-drift", "X-drift-close"),
        ("ask:X-drift-close", "X-drift-close2"),
        ("ask:X-drift-close2", "X-drift-close3"),
    ] {
        let mut steps = thrice();
        let line = format!("ask:{subject}");
        steps[format!("{subject} ask")] = json!([{"line": line, "path": "/b/MANIFEST.md"}]);
        let over = json!({"drift": [drifted(&[left]), drifted(&[left])]});
        let (result, calls) = closing(&given(trigger), 0, &over, &steps);
        ends(&result, "; fallback none");
        let ask = prompt_of(&calls, &format!("runner {subject} ask"));
        assert!(ask.contains(LEFT), "{subject}: {ask}");
        let record = prompt_of(&calls, "runner record");
        assert!(record.contains(&format!("RULED={line}\n")), "{record}");
    }
}
