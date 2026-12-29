// What is hidden from a reviewer until it has searched, and what its verdict must show of the search.

use karo_gate_core::ci::fixtures::whole_plan;
use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::record::{record, record_blocks, record_task, Stop};
use super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::tests::{git, repo, run};
use super::{findings, form, hidden, judged, marked, split, tasks};

pub(super) const LINE: &str =
    "- [ ] T01 [kind: local/tooling] [touches: src/a.rs, src/b] [rule: changes A.one] quieter (serves `A.two`)\n";
const ANSWERS: &str = "### T01 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n1. **Which rule does this serve, change or add?**\n   - **Answer**: changes A.one\n\n";

// A feature 999-x of one tooling task whose plan section and answers name its rule, in a tree that holds the rule's decision `A`.
pub(in crate::plan) fn world() -> (TempDir, PathBuf) {
    let root = repo();
    let dir = root.join("specs/open/features/999-x");
    let plan = format!("# Plan\n\n### T01 Quieter\n\n**D1 - the wake goes.** It changes A.one at last.\n\n{ANSWERS}### T01 Notes\n\nNone.\n");
    let tasks = format!("# Tasks\n\n{LINE}- [ ] T02 [kind: local/map] a roof\n");
    let history = "## First try (2026-12-01, 400 T01)\n\n- **Taken**: `one`.\n";
    let own = "## The wake goes (2026-12-26, 999 T01)\n\n- **Taken**: `one`, after 400 T01.\n";
    let criteria = "## The rule named is the rule that fits\n\nJudge it.\n";
    for (at, text) in [
        ("plan.md", plan.as_str()),
        ("spec.md", "# Spec\n"),
        ("request.md", "rule: changes A.one\n> quieter\n"),
    ] {
        put(&dir, at, text);
    }
    karo_gate_core::ci::fixtures::task_files(&dir, &tasks);
    for (at, text) in [
        (
            "A/CLAUDE.md",
            "- `one`: a wake asks something.\n- `two`: b.\n",
        ),
        ("A/history.md", history),
        ("A/history/01.md", own),
        ("PROCESS_CHANGE_NAMES_ITS_RULE/criteria.md", criteria),
    ] {
        put(&root.join("docs/process"), at, text);
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "c"]);
    (root, dir)
}

pub(in crate::plan) fn put(dir: &Path, at: &str, text: &str) {
    let to = dir.join(at);
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::write(to, text).unwrap();
}

// What a whole verdict holds of the search for T01's rule.
pub(in crate::plan) fn row() -> Value {
    json!([{"task": "T01", "rule": "A.one", "searched": ["wake"], "attempts": ["400 T01"]}])
}

fn one(line: &str) -> Vec<(String, String)> {
    vec![("T01".to_owned(), line.to_owned())]
}

// Would catch map work held to a process rule, a task of another kind that names one passed over, and a bundle's second task.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first.
#[test]
fn tooling_work_and_any_that_names_a_rule_is_judged() {
    assert!(judged(LINE) && judged("- [ ] T9 [kind: docs/map] [rule: serves A.one] x"));
    assert!(
        !judged("- [ ] T9 [kind: docs/map] x")
            && !judged("- [ ] T9 [rule: none: a file split alone] x")
    );
    let lines = format!("{LINE}- [ ] T02 [kind: local/tooling] b\n- [ ] T03 [kind: local/map] c\n");
    let of = |h: &[&str]| -> Vec<String> {
        let found = tasks(&lines, h.iter().copied());
        found.into_iter().map(|(t, _)| t).collect()
    };
    assert_eq!(
        of(&[
            "### T01, T02 (bundle)",
            "### T02 Approach",
            "### T03 x",
            "## Plan",
            "### T09 gone"
        ]),
        ["T01", "T02"]
    );
}

// Would catch the rule left to be read before the search: in the line's field, in the header of the task's own file, or in a marker.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first.
#[test]
fn the_rule_a_task_named_is_taken_out_and_the_rest_left() {
    let text =
        format!("{LINE}rule: adds B.new: a rule\nrule-confirmed: it fits B.new\nwaits: no\n");
    let bare = hidden(&text);
    assert_eq!(bare, "- [ ] T01 [kind: local/tooling] [touches: src/a.rs, src/b] quieter (serves [a rule: open-last.md])\nwaits: no\n");
    assert_eq!(
        marked("adds B.new: x; changes `A.one`, and serves tea")
            .into_iter()
            .collect::<Vec<_>>(),
        ["A.one", "B.new"]
    );
    let (kept, taken) = split(&format!("### T01 a\n\nb\n{ANSWERS}### T01 c\nd\n"));
    assert_eq!(kept, "### T01 a\n\nb\n### T01 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n(Its answers: `open-last.md`.)\n\n### T01 c\nd\n");
    assert_eq!(taken, ANSWERS);
}

// Would catch a verdict taken from a reviewer that searched for nothing, named no rule or a rule on no card, or did not say what it found;
// and one refused for finding no earlier attempt, or for finding that no rule fits.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.verdict_shows_the_search.
#[test]
fn a_verdict_without_its_own_search_is_refused() {
    let (root, _dir) = world();
    let all = one(LINE);
    let of = |rows: Value| findings(&root, "HEAD", &json!({"process_rule": rows}), &all);
    assert_eq!(of(row()), Ok(Some(row())));
    let none = json!([{"task": "T01", "rule": "none: a file split alone", "searched": ["split"], "attempts": []}]);
    assert_eq!(of(none.clone()), Ok(Some(none)));
    assert_eq!(findings(&root, "HEAD", &json!({}), &[]), Ok(None));
    for (key, value, why) in [
        ("task", json!("T02"), "no row of it"),
        ("rule", json!(""), "is not of the form"),
        ("rule", json!("none"), "wants its reason"),
        ("rule", json!("A.gone"), "is on no card"),
        ("searched", json!([]), "the words it searched"),
        ("searched", json!([" "]), "the words it searched"),
        ("attempts", Value::Null, "the earlier attempts it found"),
    ] {
        let mut rows = row();
        rows[0][key] = value;
        let Err(Stop::Refused(said)) = of(rows) else {
            panic!("{key} passed")
        };
        assert!(said.contains(why) && said.contains(&form(&all)), "{said}");
    }
}

// Would catch a reviewer refused for the rule it found on the cards as they stood, where the change itself takes that rule off its card.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.verdict_shows_the_search.
#[test]
fn a_rule_the_change_takes_out_may_be_the_one_found() {
    let (root, _dir) = world();
    put(&root.join("docs/process"), "A/CLAUDE.md", "- `new`: a.\n");
    let review = json!({"process_rule": row()});
    let of = |base: &str| findings(&root, base, &review, &one(LINE));
    assert_eq!(of("HEAD"), Ok(Some(row())));
    assert!(matches!(of("HEAD^"), Err(Stop::Refused(w)) if w.contains("A.one")));
}

// Would catch a plan review still asked for the search of a rule that has an agent of its own, on any of the three ways it is recorded; and
// one sent before that whose search is dropped, or taken with a part missing.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart.
#[test]
fn a_plan_review_owes_no_search_and_one_it_holds_is_kept() {
    let (_root, dir) = world();
    let plan = whole_plan(&dir);
    let section = task_sections(&plan)["T01"].clone();
    let key = "### T01 Quieter";
    let block = blocks(&plan)
        .into_iter()
        .find(|(k, ..)| k == key)
        .unwrap()
        .1;
    let refused = |got: Result<Value, Stop>| matches!(got, Err(Stop::Refused(w)) if w.contains("T01's process rule"));
    let with = |mut v: Value| {
        v["process_rule"] = row();
        v
    };
    let whole = json!({"plan_sha256": digest(plan.as_bytes()), "decisions": []});
    let of_blocks = json!({"blocks": {key: block_digest(&block)}, "decisions": []});
    let of_task = json!({"section_sha256": digest(section.as_bytes()), "decisions": []});
    let who = "spec-fidelity";
    let cut = |mut v: Value| {
        v["process_rule"] = json!([{"task": "T01", "rule": "A.one"}]);
        v
    };
    assert!(refused(record(&dir, &cut(whole.clone()), who, None)));
    assert!(refused(record_blocks(
        &dir,
        &cut(of_blocks.clone()),
        who,
        None
    )));
    assert!(refused(record_task(
        &dir,
        "T01",
        &cut(of_task.clone()),
        who,
        None
    )));
    let bare = [
        record(&dir, &whole, who, None),
        record_task(&dir, "T01", &of_task, who, None),
    ];
    assert!(bare
        .iter()
        .all(|r| r.as_ref().unwrap()["process_rule"].is_null()));
    let to = karo_records::features::review_record::path(&dir);
    std::fs::remove_file(to).unwrap();
    assert_eq!(
        record(&dir, &with(whole), who, None).unwrap()["process_rule"],
        row()
    );
    record_blocks(&dir, &with(of_blocks.clone()), who, None).unwrap();
    let kept = karo_records::features::review_record::value(&dir).unwrap();
    assert_eq!(kept["block_reviews"][0]["process_rule"], row());
    assert_eq!(
        record_task(&dir, "T01", &with(of_task), who, None).unwrap()["process_rule"],
        row()
    );
    // a caller that is not the reviewer is told so, and asked for nothing
    assert!(matches!(
        record_blocks(&dir, &of_blocks, "main", None),
        Err(Stop::Declined(_))
    ));
}

// The dispatch on T01's process rule, its bundle built under `out`.
fn rule_prompt(dir: &Path, out: &Path) -> String {
    let section = task_sections(&whole_plan(&dir))["T01"].clone();
    super::alone::prompt(dir, out, "T01", &section).unwrap()
}

// Would catch the answers, the rule or the work's own history entry shown among the first files; the criterion, the card or the history
// left out; and the histories not opened to the reviewer in the dispatch or the MANIFEST.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first, PROCESS_CHANGE_NAMES_ITS_RULE.histories_open_to_the_reviewer.
#[test]
fn the_bundle_shows_the_change_first_and_the_answers_last() {
    let (root, dir) = world();
    let out = crate::checks::scratch("rule-first");
    let prompt = rule_prompt(&dir, &out);
    assert!(prompt.ends_with(
        "nothing in the repository but the process rules' histories, as its MANIFEST says."
    ),);
    let bundle = std::fs::read_dir(&out)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let read = |f: &str| std::fs::read_to_string(bundle.join(f)).unwrap();
    for first in ["blocks.md", "task-lines.md", "request.md", "earlier.md"] {
        assert!(!read(first).contains("A.one"), "{first}: {}", read(first));
    }
    assert!(read("rule-check.md").contains("Judge it."));
    let last = read("open-last.md");
    for held in [
        "## T01's `rule` field\n\nchanges A.one",
        "**Answer**: changes A.one",
        "On its card: a wake asks something.",
        "- A: First try (2026-12-01, 400 T01) [names the rule]",
    ] {
        assert!(last.contains(held), "{held}: {last}");
    }
    assert!(!last.contains("when last judged") && !last.contains("The wake goes"));
    let manifest = read("MANIFEST.md");
    let copy = bundle.join("histories");
    let commit = karo_gate_core::plan::git_line(&root, &["rev-parse", "--short=12", "HEAD"]);
    for held in [
        "THE PROCESS RULE COMES FIRST, for T01.",
        "FILES=\"src/a.rs src/b\"",
        &format!("HISTORIES={}", copy.display()),
        &format!(
            "rule-history WORDS='<words>|<other words>' HISTORIES={}`",
            copy.display()
        ),
        // an entry found is read at the commit, but one of the decision it wrote in, which is read in the bundle
        &format!("show {commit}:<path> | sed -n '<from>,<to>p'`, never in the tree itself"),
        &format!(
            "from `{}/<path>` where that file stands, else by",
            copy.display()
        ),
        "\"process_rule\": [{\"task\": \"T01\"",
    ] {
        assert!(manifest.contains(held), "{held}: {manifest}");
    }
    assert!(copy.join("docs/process/A/history.md").is_file());
    let others = copy.join("docs/process/PROCESS_CHANGE_NAMES_ITS_RULE");
    assert!(!others.exists());
}

// Would catch the change's new words on a card shown where the reviewer searches (S2005's own bundle, 2026-12-26), and those words kept from
// it once its search is done.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out.
#[test]
fn a_card_s_new_words_are_met_only_in_the_file_opened_last() {
    let (root, dir) = world();
    let card = "- `one`: a wake asks nothing, by this change.\n- `two`: b.\n";
    put(&root.join("docs/process"), "A/CLAUDE.md", card);
    let out = crate::checks::scratch("rule-first-card");
    rule_prompt(&dir, &out);
    let bundle = std::fs::read_dir(&out)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let read = |f: &str| std::fs::read_to_string(bundle.join(f)).unwrap();
    let searched = read("histories/docs/process/A/CLAUDE.md");
    assert_eq!(searched, "- `one`: a wake asks something.\n- `two`: b.\n");
    assert!(read("open-last.md").contains("On its card: a wake asks nothing, by this change."));
}

// Would catch an entry or a card's words that the builder writes after the bundle is built, while the review runs, met by the reviewer's
// `make rule-history` or by the search its MANIFEST gives (S1203's review, 2026-12-26), in a decision it had not written in till then.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out.
#[test]
fn what_the_builder_writes_while_the_review_runs_is_not_met() {
    let (root, dir) = world();
    let process = root.join("docs/process");
    std::fs::remove_file(process.join("A/history/01.md")).unwrap();
    git(&root, &["commit", "-qam", "nothing of its own yet"]);
    let out = crate::checks::scratch("rule-first-meanwhile");
    rule_prompt(&dir, &out);
    let bundle = std::fs::read_dir(&out).unwrap().next().unwrap().unwrap();
    let place = bundle.path().join("histories");
    put(
        &process,
        "A/history/02.md",
        "## Mine (2026-12-27, 999 T01)\n\n- **Taken**: `one`.\n",
    );
    put(&process, "A/CLAUDE.md", "- `one`: mine.\n- `two`: b.\n");
    let said = super::super::rule_history::cli(&[
        "--histories".to_owned(),
        place.display().to_string(),
        "A.one".to_owned(),
        root.display().to_string(),
    ])
    .unwrap();
    assert!(said.contains("First try") && !said.contains("Mine"));
    let manifest = std::fs::read_to_string(bundle.path().join("MANIFEST.md")).unwrap();
    assert!(manifest.contains(&format!("HISTORIES={}`", place.display())));
    let said = super::super::rule_history::cli(&[
        "--histories".to_owned(),
        place.display().to_string(),
        "--words".to_owned(),
        "wake|mine|first try".to_owned(),
        root.display().to_string(),
    ])
    .unwrap();
    assert!(said.contains("- A.one: a wake asks something") && said.contains("First try"));
    assert!(!said.contains(": mine") && !said.contains("Mine"), "{said}");
}

// Would catch the plan's reviewer handed the rule, its answers, those of a round before, the histories or the order to search them, and one not
// told whose they are.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart, PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first.
#[test]
fn the_plan_s_reviewer_is_handed_nothing_of_the_rule() {
    let (_root, dir) = world();
    let out = crate::checks::scratch("rule-first-later");
    let was = [(
        "k".to_owned(),
        ANSWERS.replace("changes A.one", "changes A.two"),
        "BLOCKED".to_owned(),
    )];
    let body = task_sections(&whole_plan(&dir))["T01"].clone();
    let under = [("### T01 Quieter".to_owned(), body)];
    let manifest = super::super::bundle::build(&dir, &out, "n", &under, &was, "h").unwrap();
    let read = |f: &str| std::fs::read_to_string(manifest.with_file_name(f)).unwrap();
    let earlier = read("earlier.md");
    assert!(!earlier.contains("A.two") && earlier.contains("BLOCKED"));
    assert!(!read("blocks.md").contains("A.one"));
    for left_out in ["open-last.md", "rule-check.md", "histories"] {
        assert!(!manifest.with_file_name(left_out).exists(), "{left_out}");
    }
    let said = read("MANIFEST.md");
    assert!(said.contains("THE PROCESS RULE OF T01 AND ITS EARLIER ATTEMPTS ARE NOT YOURS"));
    assert!(!said.contains("rule-history") && !said.contains("histories"));
    let sent = super::super::bundle::task_prompt(&dir, &out, "T01", false).unwrap();
    assert!(!sent.contains("histories"), "{sent}");
}

// Would catch the door itself passing by the search: `make plan-verdict` as the reviewer runs it.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.verdict_shows_the_search.
#[test]
fn the_command_refuses_as_the_record_does() {
    let (root, dir) = world();
    let section = task_sections(&whole_plan(&dir))["T01"].clone();
    let sha = super::alone::answers_sha(LINE.trim_end(), &section);
    let file = root.join("v.json");
    std::fs::write(
        &file,
        json!({"answers_sha256": sha, "decisions": [{"id": "Reasons", "summary": "s", "class": "within"}]}).to_string(),
    )
    .unwrap();
    let said = run(
        &root,
        &[
            "record-second",
            "999",
            "T01",
            &file.to_string_lossy(),
            "--as",
            "rule-check",
        ],
    );
    assert_eq!(said.code, 1, "{}", said.stderr);
    assert!(said.stderr.contains("Search first"), "{}", said.stderr);
}
