// The question-writer asked for about half scenario questions, keyed to the rule's exits in its citing code, and for more of them
// beside a stored set short of them.

use std::path::Path;

use super::super::step;
use super::{at, ident, quiz};
use crate::checks::process_idents::DIR;
use crate::checks::tests::{held, put};

const CODE: &str = "rust/guard/src/guards/some.rs";
const RULED: &str = "rust/guard/src/guards/some/held.rs";

// `SOME_RULE` with a refs.json naming its citing file twice.
fn cited(root: &Path) {
    ident(root, "SOME_RULE");
    let one =
        format!("{{\"file\": \"{CODE}\", \"citation\": \"// PROCESS: `SOME_RULE` - the rule\"}}");
    put(
        root,
        &format!("{DIR}/SOME_RULE/refs.json"),
        &format!("{{\"citations\": [{one}, {one}], \"names\": [], \"rules\": [{{\"file\": \"{RULED}\", \"rule\": \"SOME_RULE.held\"}}, {{\"file\": \"rust/guide/x.md\", \"rule\": \"SOME_RULE.held\"}}]}}\n"),
    );
}

const HISTORY_Q: &str = "## Q1
question: Why may the session not edit a file itself?
answer: KEY-ONE the GM wanted it to orchestrate.
source: 461 T129's task line
";

fn draft(scenario_source: &str, kind: &str) -> String {
    format!(
        "sources:\n- specs/open/features/461-x/tasks.md\n\n{HISTORY_Q}\n## Q2\nkind: {kind}\nquestion: The session edits a spec; what happens?\nanswer: Refused; dispatch spec-cycle.\nsource: {scenario_source}\n"
    )
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.half_scenarios and DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources.
#[test]
fn the_writer_is_asked_for_about_half_scenarios_keyed_to_the_citing_code_not_the_decision_s_files()
{
    let root = held("dq-scenario");
    let out = root.join("bundles");
    cited(&root);
    let s = "2026-12-11T10-00-00Z";
    step(&at(&root, "SOME_RULE", &out, s, None)).unwrap();
    let bundle = std::fs::read_to_string(out.join("writer/bundle.md")).unwrap();
    assert!(
        bundle.contains(&format!("- {CODE}\n- {RULED}\n")) && !bundle.contains("rust/guide/x.md"),
        "{bundle}"
    );
    for word in [
        "about half",
        "kind: scenario",
        "which escape",
        "what to do instead",
    ] {
        assert!(bundle.contains(word), "{word}: {bundle}");
    }
    // no read inside the decision's directory, whose CLAUDE.md the harness attaches; refs.json copied beside the bundle
    assert!(
        bundle.contains(&format!("Read no file of {DIR}/SOME_RULE/,")),
        "{bundle}"
    );
    let copy = out.join("writer/refs.json");
    assert!(bundle.contains(&copy.display().to_string()), "{bundle}");
    assert!(
        !bundle.contains(&format!("{DIR}/SOME_RULE/refs.json")),
        "{bundle}"
    );
    let refs = std::fs::read_to_string(root.join(format!("{DIR}/SOME_RULE/refs.json"))).unwrap();
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), refs);

    let good = format!("{CODE}, the exit at its line 40; 461 T148's task line");
    for (text, why) in [
        (draft(&good, "history"), "scenario question(s)"),
        (draft(&good, "bogus"), "kind is \"bogus\""),
        (
            draft(&format!("{DIR}/SOME_RULE/decision.md; {CODE}"), "scenario"),
            "names a file of the decision",
        ),
        (
            draft("461 T148's task line", "scenario"),
            "names no file citing it",
        ),
    ] {
        put(&out, "writer/questions.md", &text);
        let refused = step(&at(&root, "SOME_RULE", &out, s, None)).expect_err(why);
        assert!(refused.contains(why), "{why}: {refused}");
        assert!(!quiz(&root, "SOME_RULE").join("questions.md").exists());
    }
    // refs.json itself may be named
    put(
        &out,
        "writer/questions.md",
        &draft(&format!("{good}; {DIR}/SOME_RULE/refs.json"), "scenario"),
    );
    let said = step(&at(&root, "SOME_RULE", &out, s, None)).unwrap();
    assert!(said.contains("questions.md taken in"), "{said}");
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.half_scenarios.
#[test]
fn a_stored_set_short_of_scenarios_is_given_more_beside_it() {
    let root = held("dq-more");
    let out = root.join("bundles");
    cited(&root);
    let quiz = quiz(&root, "SOME_RULE");
    let stored = format!(
        "sources:\n- specs/open/features/461-x/tasks.md\n\n{HISTORY_Q}\n## Q2\nquestion: Which git writes are judged?\nanswer: KEY-TWO.\nsource: 461 T148\n"
    );
    put(&quiz, "questions.md", &stored);
    // a run of the stored set whose record keeps no files, so another is owed
    put(
        &quiz,
        "2026-12-11T10-00-00Z/run.json",
        "{\"history_md\": \"x\"}\n",
    );
    put(&quiz, "2026-12-11T10-00-00Z/summary.md", "closed\n");
    let s = "2026-12-12T10-00-00Z";
    let said = step(&at(&root, "SOME_RULE", &out, s, None)).unwrap();
    let typed = said.contains("dispatch the question-writer, a `decision-quiz-writer` agent, on");
    assert!(
        said.contains("short of scenario questions") && typed,
        "{said}"
    );
    let bundle = std::fs::read_to_string(out.join("writer/bundle.md")).unwrap();
    assert!(
        bundle.contains("0 scenario and 2 history")
            && bundle.contains("## Q3")
            && bundle.contains("Which git writes are judged?")
            && !bundle.contains("KEY-TWO"),
        "{bundle}"
    );
    let scenario = |id: &str| {
        format!("\n## {id}\nkind: scenario\nquestion: A case of {id}?\nanswer: Refused.\nsource: {CODE}\n")
    };
    let head = format!("sources:\n- {CODE}\n");
    for (text, why) in [
        (
            head.clone() + &scenario("Q1") + &scenario("Q3"),
            "Q1 is a stored question",
        ),
        (head.clone() + &scenario("Q3"), "scenario question(s)"),
        (scenario("Q3") + &scenario("Q4"), "names no source read"),
    ] {
        put(&out, "writer/questions.md", &text);
        let refused = step(&at(&root, "SOME_RULE", &out, s, None)).unwrap_err();
        assert!(refused.contains(why), "{why}: {refused}");
    }
    put(
        &out,
        "writer/questions.md",
        &(head + &scenario("Q3") + &scenario("Q4")),
    );
    let said = step(&at(&root, "SOME_RULE", &out, s, None)).unwrap();
    assert!(
        said.contains("2 scenario question(s) taken in")
            && said.contains("4 question(s), 1 reader(s)"),
        "{said}"
    );
    let joined = super::super::parts::read(&quiz.join("questions.md")).unwrap();
    assert!(
        joined.starts_with(&format!(
            "sources:\n- specs/open/features/461-x/tasks.md\n- {CODE}\n"
        )),
        "{joined}"
    );
    assert!(
        joined.contains("KEY-TWO.\nsource: 461 T148\n\n## Q3\nkind: scenario"),
        "{joined}"
    );
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.half_scenarios.
#[test]
fn a_merge_keeps_a_set_with_no_last_newline_or_no_sources_whole_and_wanted_counts_to_the_share() {
    use super::super::form::{merge, wanted};
    assert_eq!(
        merge(
            "sources:\n- a\n\n## Q1\nquestion: x",
            "## Q2\nquestion: y\n"
        ),
        "sources:\n- a\n\n## Q1\nquestion: x\n\n## Q2\nquestion: y\n"
    );
    assert_eq!(merge("## Q1\n", "sources:\n- b\n"), "- b\n## Q1\n\n");
    assert_eq!((wanted(14, 0), wanted(2, 0), wanted(1, 1)), (10, 2, 0));
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.half_scenarios.
#[test]
fn a_set_short_of_scenarios_has_no_run_to_record() {
    let root = held("dq-more-agents");
    let out = root.join("bundles");
    cited(&root);
    put(
        &quiz(&root, "SOME_RULE"),
        "questions.md",
        &format!("sources:\n- a\n\n{HISTORY_Q}"),
    );
    let none = step(&at(
        &root,
        "SOME_RULE",
        &out,
        "2026-12-12T10-00-00Z",
        Some("reader=a"),
    ))
    .unwrap_err();
    assert!(none.contains("has no open run to record"), "{none}");
}
