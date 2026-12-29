// A hand fix's answers checked, kept, bundled for a reviewer and judged.

use std::path::Path;

use serde_json::json;

use super::super::rule_first::tests::{put, world};
use super::super::tests::{git, run};
use super::{answers, checked};

const NINE: &str = "Before the edit.\n1. Two seconds of work.\n2. The line that waits.\n3. No, nothing hidden.\n4. None is broken.\n5. Nowhere else:\n   searched for it.\n6. No exception stays.\n7. One small cause.\n8. No branch moves.\n9. The log at noon.\n";
const SIX: &str = "10.1 changes A.one\n10.2 A further attempt after 400 T01.\n10.3 The rule was too loose.\n10.4 Wakes a day.\n10.5 It cannot, both counted.\n10.6 A minor miss each.\n";

// Would catch an answer left out and kept all the same, a wrapped one cut, a rule on no card, and a fix that bears on no rule asked the rest.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answered_whole.
#[test]
fn every_question_is_answered_and_the_rule_stands_on_a_card() {
    let (root, _dir) = world();
    let of = |rest: &str| checked(&root, &format!("{NINE}{rest}"));
    assert_eq!(answers(NINE)[4].1, "Nowhere else: searched for it.");
    assert_eq!(of(SIX), Ok("changes A.one".to_owned()));
    assert_eq!(
        of("10.1. no rule: a typing error alone\n"),
        Ok("none: a typing error alone".to_owned())
    );
    // a rule the fix added stands on its card by now
    assert!(of(&SIX.replace("changes A.one", "adds A.one: a wake asks something")).is_ok());
    for (rest, why) in [
        ("", "10.6 is not answered; 10.1, its rule: "),
        (&*SIX.replace("A.one", "A.gone"), "is on no card"),
        (
            &*SIX.replace("changes A.one", "unsettled"),
            "a program's word",
        ),
        (&*SIX.replace("Wakes a day.", ""), "10.4 is not answered"),
    ] {
        let said = of(rest).unwrap_err();
        assert!(said.contains(why), "{said}");
    }
    assert!(checked(&root, SIX)
        .unwrap_err()
        .starts_with("1 is not answered; 2 is"));
}

// Would catch answers kept under a name no reader finds, a fix judged without them, its own history entry shown to the reviewer as an
// earlier attempt, a verdict taken without a search, and one that outlives the answers it judged.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answers_kept.
#[test]
fn the_answers_are_kept_by_the_commit_and_judged_there() {
    let (root, _dir) = world();
    put(
        &root.join("docs/process"),
        "A/history/02.md",
        "## By hand (2026-12-26)\n\n- **Taken**: `one`.\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the wake goes (changes A.one)"]);
    let file = |name: &str, text: &str| {
        std::fs::write(root.join(name), text).unwrap();
        root.join(name).display().to_string()
    };
    let (good, bad) = (file("a.md", &format!("{NINE}{SIX}")), file("b.md", NINE));
    let door = |words: &[&str]| run(&root, words);
    for (words, why) in [
        (vec!["hand-fix", "bundle", "HEAD"], "no answers of "),
        (
            vec!["hand-fix", "keep", "gone", &good],
            "`gone` names no commit",
        ),
        (
            vec!["hand-fix", "keep", "HEAD", "/nowhere/x"],
            "/nowhere/x: ",
        ),
        (
            vec!["hand-fix", "keep", "HEAD", &bad],
            "10.2 is not answered",
        ),
    ] {
        let said = door(&words);
        assert!(
            said.code == 1 && said.stderr.contains(why),
            "{}",
            said.stderr
        );
    }
    let kept = door(&["hand-fix", "keep", "HEAD", &good]);
    assert!(
        kept.stdout
            .ends_with("are kept, its rule `changes A.one`\n"),
        "{}",
        kept.stderr
    );
    // while promotion stands red it says besides that the fix is owed, not fixed
    // Asserts COORDINATOR_KEPT_AWAKE.mend_owed_till_passed.
    let lane = root.join(".git").join("karo-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let red = "{\"tier\":\"check\",\"event\":\"run\",\"id\":\"check-7\",\"code\":2}\n";
    std::fs::write(lane.join("lane.jsonl"), red).unwrap();
    let kept = door(&["hand-fix", "keep", "HEAD", &good]).stdout;
    assert!(kept.contains("promotion stands red (check-7)") && kept.contains("not fixed yet"));
    std::fs::remove_dir_all(&lane).unwrap();
    let id = karo_gate_core::plan::git_line(&root, &["rev-parse", "HEAD"]);
    let row = || {
        let text =
            std::fs::read_to_string(root.join(format!(".git/karo-hand-fixes/{id}.json"))).unwrap();
        serde_json::from_str::<serde_json::Value>(&text).unwrap()
    };
    assert_eq!(row()["rule"], "changes A.one");

    let prompt = door(&["hand-fix", "bundle", "HEAD"]).stdout;
    let manifest = prompt
        .split("read ")
        .nth(1)
        .unwrap()
        .split(" and the")
        .next()
        .unwrap();
    let beside = |f: &str| std::fs::read_to_string(Path::new(manifest).with_file_name(f)).unwrap();
    assert!(
        beside("change.md").contains("changes [a rule: open-last.md]")
            && !beside("change.md").contains("A.one")
    );
    assert!(beside("change.diff").contains("+## By hand"));
    assert!(beside("open-last.md").contains("10.2 A further attempt after 400 T01."));
    assert_eq!(beside("histories/docs/process/A/history/02.md"), "");
    assert!(beside("MANIFEST.md").contains(&format!("plan-verdict HANDFIX={id}")));

    let found = json!([{"task": &id[..12], "rule": "A.one", "searched": ["wake"], "attempts": []}]);
    let ruling = json!([{"id": "Process rule", "summary": "s", "class": "within"}]);
    let record = |v: serde_json::Value| {
        door(&[
            "hand-fix",
            "record",
            "HEAD",
            &file("v.json", &v.to_string()),
            "--as",
            "rule-check",
        ])
    };
    assert_eq!(record(json!({"decisions": ruling})).code, 1);
    assert!(beside("MANIFEST.md").contains("AS=rule-check"));
    assert!(door(&["hand-fix", "bundle-sum", "HEAD"])
        .stderr
        .contains("holds no speed-up's sum"));
    let done = record(json!({"decisions": ruling, "process_rule": found}));
    assert!(
        done.stdout.starts_with("plan-verdict: CLEAR recorded"),
        "{}",
        done.stderr
    );
    assert_eq!(row()["verdict"]["process_rule"], found);
    door(&["hand-fix", "keep", "HEAD", &good]);
    assert!(row().get("verdict").is_none());
}

// Would catch the command answering words it does not know, and a kept file that cannot be written passing for one that was.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answers_kept.
#[test]
fn an_unknown_word_or_an_unwritten_file_is_no_success() {
    let (root, _dir) = world();
    assert_eq!(run(&root, &["hand-fix", "lose", "HEAD"]).code, 2);
    std::fs::write(root.join(".git/karo-hand-fixes"), "a file").unwrap();
    std::fs::write(root.join("a.md"), format!("{NINE}{SIX}")).unwrap();
    let said = run(
        &root,
        &[
            "hand-fix",
            "keep",
            "HEAD",
            &root.join("a.md").display().to_string(),
        ],
    );
    assert!(
        said.code == 1 && said.stderr.contains("karo-hand-fixes"),
        "{}",
        said.stderr
    );
}

// Would catch every landed change judged again, none of them judged, or one passed over still waited for.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.one_in_five_judged.
#[test]
fn one_landed_change_in_five_waits_for_its_judge() {
    let root = super::super::tests::repo_at("builder");
    let over = |n: &str| {
        let set = serde_json::json!({"rule-judged-one-in": {"state": n}}).to_string();
        karo_os::testkit::knobs::write(&root, &set);
        let all = (0..200).filter(|i| super::passed_over(&root, &format!("S{i}: a fix")));
        all.count()
    };
    assert_eq!(over("1"), 0);
    assert!((140..180).contains(&over("5")));
    let waits = |v: bool| super::rule_waits(&serde_json::json!({ super::PASSED_OVER: v }));
    assert_eq!((waits(false), waits(true)), (true, false));
}
