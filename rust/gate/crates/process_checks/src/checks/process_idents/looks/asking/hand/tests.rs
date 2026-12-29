// Each pass is driven as the watchdog would: the agent's end is written into the asking's file by the test.

use super::super::super::kept::read;
use super::super::step;
use super::super::tests::Clone;
use super::*;
use crate::checks::tests::git;

fn blocked() -> Value {
    json!({"verdict": "BLOCKED", "process_rule": [{"rule": "SOME_RULE.two"}], "decisions": [
        {"summary": "the rule", "ruling": "NOT LEGITIMATE", "why": "two\nfits"}, {"summary": "fine", "class": "within"}]})
}

// The verdicts kept in `c` filed, as a pass does it.
fn file_once(c: &Clone) {
    c.pass(0.1, &|w| file_blocked(w, &mut read(w.common, HAND)))
        .unwrap();
}

// Would catch a fix judged before it has been on develop an hour, a second agent for the same fixes, a verdict asked again, and a blocked fix
// that no task comes of.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look.
#[test]
fn a_hand_fix_is_judged_at_its_first_look_and_what_blocks_it_is_filed() {
    let c = Clone::held("asking-hand");
    let (one, two) = (
        c.head(),
        git(&c.dir, &["rev-parse", "HEAD~1"]).trim().to_owned(),
    );
    c.fix(&one, &Value::Null);
    assert_eq!(c.step(0.5).unwrap(), "");
    c.fix(&two, &Value::Null);
    c.fix(&"f".repeat(40), &Value::Null);
    assert!(c.step(3.0).unwrap().contains("2 hand fix(es) to be judged"));
    let asked = read(&c.common(), HAND);
    let prompt = asked["prompt"].as_str().unwrap();
    assert!(
        prompt.contains(&format!("MODE 4 on hand-fix COMMIT={one} DO=bundle"))
            && prompt.contains(&two),
    );
    assert_eq!(c.step(3.1).unwrap(), "");
    // one judged, one left: the one left is asked about again
    c.fix(&one, &blocked());
    c.end(HAND, 3.2, "");
    assert!(c.step(3.3).unwrap().contains("1 hand fix(es) to be judged"));
    let filed = c.filed();
    assert_eq!(
        (filed.len(), filed[0].rule.as_str(), filed[0].place()),
        (1, "changes SOME_RULE.two", "no")
    );
    assert!(filed[0].note.contains("the rule: two fits") && !filed[0].note.contains("fine"),);
    filed[0].done(&c.common());
    c.fix(&two, &json!({"verdict": "CLEAR"}));
    c.end(HAND, 3.4, "");
    assert_eq!(c.step(3.5).unwrap(), "");
    // the one that never came to develop is judged by nobody, and is listed
    assert!(!c.step(300.0).unwrap().contains("to be judged"));
    assert!(!c.filed().iter().any(|f| f.mark.starts_with("hand fix ")));
    assert_eq!(read(&c.common(), HAND)["failures"], 1);
}

// Would catch an agent asked without end for a fix it never judges, and a failure that nobody hears of.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look.
#[test]
fn a_fix_left_unjudged_three_times_in_a_day_is_filed_and_waits_for_the_next() {
    let c = Clone::held("asking-hand-fails");
    c.fix(&c.head(), &Value::Null);
    for n in 0..3 {
        assert!(c.step(3.0 + f64::from(n)).unwrap().contains("to be judged"),);
        assert!(c.filed().is_empty());
        c.end(HAND, 3.5 + f64::from(n), "");
    }
    assert_eq!(c.step(6.0).unwrap(), "");
    assert!(c.filed()[0].note.contains("it ended by itself"));
    assert_eq!(c.step(7.0).unwrap(), "");
    // with the next day it is asked again
    assert!(c.step(25.0).unwrap().contains("to be judged"));
}

// Would catch one fix whose bundle cannot be made holding up the others, or going unsaid.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look.
#[test]
fn a_fix_with_no_bundle_is_said_and_the_others_are_judged() {
    let c = Clone::held("asking-unmade");
    let old = git(&c.dir, &["rev-parse", "HEAD~1"]).trim().to_owned();
    c.fix(&c.head(), &Value::Null);
    c.fix(&old, &Value::Null);
    let run = |target: &str| (!target.contains(&old)).then(|| target.to_owned());
    let common = c.common();
    let said = c.pass(3.0, &|w| {
        step(&World {
            tree: w.tree,
            common: &common,
            now: w.now,
            before: None,
            run: &run,
            file: w.file,
        })
    });
    assert!(said.unwrap_err().contains(&format!("no bundle of {old}")));
    let asked = read(&common, HAND);
    assert_eq!(asked["state"], ASKED);
    assert_eq!(asked["about"], json!([c.head()]));
}

// Would catch a blocked fix filed twice, or lost, by a pass that ended after its filing and before its own note of it.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look.
#[test]
fn a_pass_cut_short_after_filing_a_blocked_fix_files_it_once() {
    let c = Clone::held("asking-hand-cut");
    c.fix(&c.head(), &Value::Null);
    c.step(3.0).unwrap();
    c.fix(&c.head(), &blocked());
    c.end(HAND, 3.2, "");
    let before = read(&c.common(), HAND);
    c.step(3.3).unwrap();
    let after = read(&c.common(), HAND);
    let first = c.filed();
    assert_eq!(first.len(), 1);
    // cut after the filing, before the note that it is filed
    kept::write(&c.common(), HAND, &before).unwrap();
    c.step(3.3).unwrap();
    assert_eq!((c.filed(), read(&c.common(), HAND)), (first, after.clone()));
    // cut after that note, before the end was written: its state is still the agent's end
    let mut noted = before;
    noted["filed"] = after["filed"].clone();
    kept::write(&c.common(), HAND, &noted).unwrap();
    c.filed()[0].done(&c.common());
    c.step(3.3).unwrap();
    assert!(c.filed().is_empty());
    assert_eq!(read(&c.common(), HAND), after);
}

// Would catch a builder sent for a landed change that lacks a name alone, and one for each small change where one can mend them all.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn a_late_block_is_filed_only_where_it_asks_more_of_the_work() {
    let c = Clone::plain("asking-small-blocked");
    let left = |n: &str, more: bool| {
        let ruled = json!([{"id": "Attempts", "summary": "left out", "ruling": "NOT LEGITIMATE", "why": "it fits",
            "harm": if more { "the fault goes on" } else { "" }}]);
        let verdict = json!({"verdict": "BLOCKED", "process_rule": [{"rule": "SOME_RULE.two"}], "decisions": ruled});
        c.fix(&n.repeat(40), &verdict);
        let at = c
            .common()
            .join(format!("karo-hand-fixes/{}.json", n.repeat(40)));
        let text = std::fs::read_to_string(&at).unwrap();
        std::fs::write(at, text.replacen('{', "{\"small\": true, ", 1)).unwrap();
    };
    left("a", false);
    left("b", true);
    left("c", true);
    file_once(&c);
    let marks: Vec<String> = c.filed().into_iter().map(|f| f.mark).collect();
    assert_eq!(marks.len(), 2, "{marks:?}");
    assert!(marks
        .iter()
        .all(|m| m == "small changes whose process rule did not hold"));
}

// Would catch: a landed speed-up whose sum was refused filed nowhere, filed twice, or filed as a process rule that did not hold.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn a_refused_sum_is_filed_as_the_task_that_goes_on() {
    let c = Clone::plain("asking-sum");
    let left = |n: &str, more: Option<bool>| {
        let mut ruled = vec![
            json!({"id": "Should take", "summary": "a bare time", "ruling": "NOT LEGITIMATE", "why": "no size"}),
        ];
        ruled.extend(more.map(|m| json!({"id": "Attempts", "summary": "left out", "ruling": "NOT LEGITIMATE", "why": "it fits",
            "harm": if m { "the fault goes on" } else { "" }})));
        let verdict = json!({"verdict": "BLOCKED", "process_rule": [{"rule": "SOME_RULE.two"}], "decisions": ruled});
        c.fix(&n.repeat(40), &verdict);
        let at = (c.common()).join(format!("karo-hand-fixes/{}.json", n.repeat(40)));
        let text = std::fs::read_to_string(&at).unwrap();
        let with = "{\"small\": true, \"sum\": \"S9: about 1 s\", ";
        std::fs::write(at, text.replacen('{', with, 1)).unwrap();
    };
    left("a", None);
    left("b", Some(false));
    left("c", Some(true));
    file_once(&c);
    file_once(&c);
    let filed = c.filed();
    let sums: Vec<_> = (filed.iter())
        .filter(|f| f.title.starts_with("S9's speed-up goes on"))
        .collect();
    assert_eq!((sums.len(), filed.len()), (3, 4));
    assert!(sums[0]
        .note
        .contains("a bare time: no size. Its sum: S9: about 1 s"));
}

// Would catch: a landed speed-up's sum handed to the agent that judges process rules, one part's verdict ending the other's wait, and a sum
// refused in a verdict of its own that no task comes of, or two.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look.
#[test]
fn a_sum_is_asked_of_an_agent_of_its_own() {
    let c = Clone::held("asking-sum-apart");
    let id = c.head();
    let at = c.common().join(format!("karo-hand-fixes/{id}.json"));
    let keep = |verdict: &Value, sum_verdict: &Value| {
        c.fix(&id, verdict);
        let mut row: Value = serde_json::from_str(&std::fs::read_to_string(&at).unwrap()).unwrap();
        row["sum"] = json!("S9: about 1 s");
        row["sum_verdict"] = sum_verdict.clone();
        std::fs::write(&at, row.to_string()).unwrap();
    };
    keep(&Value::Null, &Value::Null);
    let said = c.step(3.0).unwrap();
    assert!(said.contains("the process rule of") && said.contains("the sum of landed speed-ups"));
    let prompt = |name: &str| words(&read(&c.common(), name), "prompt").to_owned();
    assert!(prompt(HAND).contains(&format!("{id} DO=bundle\n")));
    assert!(prompt(SUMS).contains(&format!("{id} DO=bundle-sum\n")));
    // both at work: nothing more is asked
    assert_eq!(c.step(3.1).unwrap(), "");
    keep(&json!({"verdict": "CLEAR"}), &Value::Null);
    c.end(HAND, 3.2, "");
    c.end(SUMS, 3.2, "");
    let said = c.step(3.3).unwrap();
    assert!(said.contains("the sum of landed speed-ups") && !said.contains("the process rule of"));
    let refused = json!({"verdict": "BLOCKED", "decisions": [
        {"id": "Should take", "summary": "a bare time", "ruling": "NOT LEGITIMATE", "why": "no size"}]});
    keep(&json!({"verdict": "CLEAR"}), &refused);
    c.end(SUMS, 3.4, "");
    assert_eq!(c.step(3.5).unwrap(), "");
    assert_eq!(c.step(3.6).unwrap(), "");
    let filed = c.filed();
    assert_eq!(filed.len(), 1);
    assert!(filed[0].title.starts_with("S9's speed-up goes on"));
}
