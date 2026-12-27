// `make task-add` asks what of a task needs a compiler: a filing where nothing does is made a `docs` task, which a builder that compiles
// nothing takes, and a long part that needs none is sent off as a task of its own.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_core::ci::fixtures::task_files;

use super::env_of;
use super::{landed, quick_repo, words};

const FIX: &str = "[kind: local/map] the gate refuses";
const CODE: (&str, &str) = ("TASK_LANDS_CODE", "the gate's refusal");
const NONE: (&str, &str) = ("TASK_LANDS_CODE", "None");
const SHORT: (&str, &str) = ("TASK_DOCS_MINUTES", "9");
const DOCUMENT: (&str, &str) = (
    "TASK_FILES",
    "docs/process/X, docs/a.md, research/questions/0001-a.html",
);
const MIXED: (&str, &str) = (
    "TASK_FILES",
    "docs/a.md rust/gate/a.rs docs/settings/knobs.json",
);
// The settings alone, by the name their folder moves to.
const SETTING: (&str, &str) = ("TASK_FILES", ".settings/knobs.json");

// What filing `title` with `env` says, each other question of a filing answered, and the tasks it leaves.
fn filed(title: &str, env: &[(&str, &str)]) -> (crate::Reply, String) {
    let (_dir, root) = quick_repo("task-add-compiler");
    task_files(&root.join("specs/open/features/9001-x"), "# Tasks\n");
    let own = "---\nid: F9001.T01\ntitle: open\ntype: Lane\nresearch: rendering\n---\n";
    put(&root, "specs/open/features/9001-x/tasks/F9001.T01.md", own);
    put(&root, "specs/open/features/9001-x/plan.md", "");
    landed(&root);
    let others = [
        ("TASK_PRIORITY", "no"),
        ("TASK_RESEARCH", "rendering"),
        ("TASK_BLOCKING", "0"),
        ("TASK_FIGURES", "none asked"),
        ("TASK_POPULATION", "one page read"),
        ("TASK_BEFORE", "nothing waits"),
    ];
    let env = [&others, env].concat();
    let words = words(&["9001"]);
    let said = super::super::cli_kind_with(&words, &root, title, &env_of(&env));
    // the line without its `touches`, which is `FILES=` as given
    let tasks = super::listed(&root);
    let line = tasks.split_once("[touches: ").map(|(before, rest)| {
        let after = rest.split_once("] ").unwrap().1;
        format!("{before}{after}")
    });
    (said, line.unwrap_or(tasks))
}

// Would catch a task of documents filed for a builder that compiles.
// Asserts TASK_IS_ITS_OWN_FILE.compiler_asked.
#[test]
fn a_task_that_needs_no_compiler_is_filed_as_docs() {
    for env in [&[NONE][..], &[DOCUMENT], &[NONE, DOCUMENT]] {
        let (said, tasks) = filed(FIX, env);
        assert_eq!(said.code, 0, "{env:?}: {}", said.stderr);
        let line = "- [ ] T02 [kind: docs/map] the gate refuses";
        assert!(tasks.contains(line), "{env:?}: {tasks}");
        let note = "filed as docs/map, not local/map: nothing in it needs a compiler";
        assert!(said.stderr.contains(note), "{}", said.stderr);
    }
}

// Asserts TASK_IS_ITS_OWN_FILE.compiler_asked.
// Asserts TASK_IS_ITS_OWN_FILE.long_docs_apart.
#[test]
fn a_filing_with_an_answer_missing_is_refused_and_nothing_written() {
    for (env, words) in [
        (&[][..], "say what of it needs a compiler: LANDS_CODE="),
        (
            &[("TASK_LANDS_CODE", "yes"), SHORT],
            "LANDS_CODE needs a REASON",
        ),
        (&[CODE], "0 where no part could be one, not \"\""),
        (&[MIXED], "DOCS_MINUTES=<whole minutes>"),
        (&[CODE, ("TASK_DOCS_MINUTES", "an hour")], "not \"an hour\""),
        (
            &[CODE, ("TASK_DOCS_MINUTES", "10")],
            "10 minutes of work that needs no compiler is a task of its own (10 or more",
        ),
    ] {
        let (said, tasks) = filed(FIX, env);
        assert_eq!(said.code, 2, "{env:?}: {}", said.stdout);
        assert!(said.stderr.contains(words), "{env:?}: {}", said.stderr);
        assert!(!tasks.contains("T02"), "{tasks}");
    }
    // one a light tree takes by its line, which its hand-in there would turn back
    for title in [
        "[kind: docs/map] a page",
        "[kind: local/map] measure the wells",
    ] {
        let (said, tasks) = filed(title, &[CODE]);
        assert_eq!(said.code, 2, "{title}: {}", said.stdout);
        let words = "file it as its code change";
        assert!(said.stderr.contains(words), "{}", said.stderr);
        assert!(!tasks.contains("T02"), "{tasks}");
    }
}

// Would catch a task sent to a builder that must turn it back, or a disagreement passed over in silence.
// Asserts TASK_IS_ITS_OWN_FILE.compiler_asked.
#[test]
fn a_task_with_code_keeps_its_kind_and_a_disagreement_is_said() {
    let coded = "a change of rust/gate/a.rs, docs/settings/knobs.json in its comments alone";
    let docs = "[kind: docs/map] a page";
    for (title, env, note) in [
        (FIX, &[CODE, SHORT][..], ""),
        (FIX, &[MIXED, SHORT], ""),
        (FIX, &[SETTING, SHORT], ""),
        (FIX, &[CODE, MIXED, SHORT], ""),
        (FIX, &[NONE, MIXED], "LANDS_CODE=none and FILES= disagree"),
        (FIX, &[NONE, MIXED], coded),
        (
            FIX,
            &[CODE, DOCUMENT, SHORT],
            "LANDS_CODE= names code and FILES= only documents",
        ),
        (docs, &[MIXED], coded),
        (docs, &[NONE, DOCUMENT], ""),
        (docs, &[], ""),
        // a light tree takes a measurement already, and a note files no task
        ("[kind: local/map] measure the wells", &[], ""),
    ] {
        let (said, tasks) = filed(title, env);
        assert_eq!(said.code, 0, "{title} {env:?}: {}", said.stderr);
        assert!(tasks.contains(&format!("- [ ] T02 {title}")), "{tasks}");
        assert!(
            said.stderr.contains(note),
            "{title} {env:?}: {}",
            said.stderr
        );
        let notes = ["compiler", "light tree", "keeps its kind"];
        let silent = !notes.iter().any(|n| said.stderr.contains(n));
        assert_eq!(note.is_empty(), silent, "{title} {env:?}: {}", said.stderr);
    }
    let (said, _) = filed("a note", &[("TASK_FOLD_INTO", "T01")]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("folded into T01"), "{}", said.stdout);
}
