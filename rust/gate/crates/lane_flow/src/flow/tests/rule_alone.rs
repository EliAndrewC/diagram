// A PROCESS CHANGE THROUGH THE HAND-IN WITH NO PLAN REVIEW, at review-tier `builder`: a standalone task of wording alone that names a
// process rule, held for the verdict on it, and a small change or one of documents alone, which waits for its answers alone.

use l7r_gate_core::ci::fixtures::put;

use super::standalone::{filed, filed_beside, hand_in_as, CLOSED, OPEN, OWN};
use super::{handed, World, STAGING};

// What a small change says of its three aims, no reviewer ruling on them.
const AIMS: &str = "**Aims.** (1) the word was wrong in docs/process/A/CLAUDE.md (2) one word, counted there (3) mended where it stands";

// Would catch: such work landed with its rule judged by nobody, and held on after a CLEAR verdict stands for it, or after the one attempt
// it was blocked for, which asks nothing more of the work, is named.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_process_change_of_words_is_handed_in_once_its_rule_is_judged() {
    let fits = serde_json::json!([{"id": "Process rule", "summary": "it fits", "class": "within"}]);
    handed_in_after("flow-standalone-rule", &fits, false);
    let left = serde_json::json!([{"attempt": "S1", "asks_more": false}]);
    let left = serde_json::json!([{"id": "Attempts", "summary": "S1 left out", "class": "narrowing", "ruling": "NOT LEGITIMATE", "why": "the same trouble", "left_out": left}]);
    handed_in_after("flow-standalone-named", &left, true);
}

// The work of such a change through the hand-in, its rule ruled on by `ruling`; `named`, the attempt left out named after it.
fn handed_in_after(world: &str, ruling: &serde_json::Value, named_after: bool) {
    let w = World::new(world);
    let was = filed_beside(&w, &[("docs/process/A/CLAUDE.md", "- `one`: a.\n")]);
    w.review_by_builder();
    let named = OWN.replace("kind:", "rule: changes A.one\nkind:");
    let one = |n: usize| format!("{n}. **q**\n   - **Answer**: `make rule-history` shows it\n");
    // PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted
    // The line under the six, which `make process-changes` counts and `make decide` refuses a section without.
    let changed = "**Changed what was done**: none";
    let six: String = (1..7).map(one).collect();
    let answers = format!("{six}7. **q**\n   - **Answer**: none on record: `make rule-history`\n");
    let own = format!(
        "{named}\n### S2 (the flow's own task)\n\n#### S2 Decisions\n\n**Wording only.** a word is mended.\n\n### S2 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n{answers}\n{changed}\n"
    );
    put(&w.tree, OPEN, &own);
    let done = || hand_in_as(&w, "S2: a word mended\n\nCompletes: S2");
    let said = done();
    assert_ne!(said.code, 0, "{}", said.stdout);
    let why = "S2 changes our process, so its process rule is judged by `rule-check`";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);

    let run = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(|x| (*x).to_owned()).collect();
        l7r_gate_plan::plan::cli(&words, &w.tree)
    };
    let asked = run(&["decide", "standalone", "S2"]);
    assert_eq!(asked.code, 0, "{}{}", asked.stdout, asked.stderr);
    let manifest = asked.stdout.split("read ").nth(1).unwrap();
    let manifest = manifest.split(" and the").next().unwrap();
    let text = std::fs::read_to_string(manifest).unwrap();
    let sha = text.split("\"answers_sha256\": \"").nth(1).unwrap();
    let found =
        serde_json::json!([{"task": "S2", "rule": "A.one", "searched": ["word"], "attempts": []}]);
    let verdict = serde_json::json!({"answers_sha256": &sha[..64], "process_rule": found, "decisions": ruling});
    let file = w.common.join("verdict.json");
    std::fs::write(&file, verdict.to_string()).unwrap();
    let file = file.display().to_string();
    let kept = run(&[
        "record-rule",
        "standalone",
        "S2",
        &file,
        "--as",
        "rule-check",
    ]);
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    if named_after {
        assert_ne!(done().code, 0);
        assert_eq!(run(&["decide", "standalone", "S2"]).code, 2);
        let two = "2. **q**\n   - **Answer**: ";
        put(
            &w.tree,
            OPEN,
            &own.replace(two, &format!("{two}after S1, ")),
        );
        let settled = run(&["decide", "standalone", "S2"]);
        assert_eq!(settled.code, 0, "{}", settled.stderr);
    }
    handed(&done());
    assert!(w.changed(&w.tip(STAGING)).iter().any(|p| p == CLOSED));
}

// Would catch: a small change, or one of documents alone with its filing checklist, held for a reviewer again, or let through with its six questions unanswered.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn a_small_process_change_is_handed_in_with_its_rule_unjudged() {
    let small = format!("### S2 (it)\n\n**Small change.** a word is mended.\n\n{AIMS}\n");
    handed_in_unjudged("flow-standalone-small", &small, "scripts/x.mk");
    let list = "### S2 (it)\n\n### S2 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** None is named, a word is mended.\n2. **The population and the share sampled.** No figures: the page was read.\n3. **What it must run before.** Nothing waits on it.\n4. **What is left and where filed.** Nothing left.\n";
    handed_in_unjudged("flow-standalone-list", list, "docs/process/B.md");
}

// The work `file` through the hand-in, its section `form`: refused until its six are answered, then taken with no verdict.
fn handed_in_unjudged(world: &str, form: &str, file: &str) {
    let w = World::new(world);
    let was = filed(&w);
    w.review_by_builder();
    let named = OWN.replace("kind:", "rule: changes A.one\nkind:");
    let own = format!("{named}\n{form}");
    put(&w.tree, OPEN, &own);
    put(&w.tree, file, "# the word\n");
    let done = || hand_in_as(&w, "S2: a word mended\n\nCompletes: S2");
    let said = done();
    assert_ne!(said.code, 0, "{}", said.stdout);
    assert!(said.stderr.contains("are not answered: make decide"));
    assert_eq!(w.tip(STAGING), was);
    let six = "### S2 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n1. **q**\n   - **Answer**: changes A.one\n7. **q**\n   - **Answer**: none on record: `make rule-history`\n";
    put(&w.tree, OPEN, &format!("{own}\n{six}"));
    handed(&done());
    assert!(w.changed(&w.tip(STAGING)).iter().any(|p| p == CLOSED));
}
