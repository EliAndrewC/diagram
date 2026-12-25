// How often a run asks git of the whole tree: `check process-idents` runs in `make quick` and in `make task-add`, and a grep of the
// tree for each new-layout ident, or a `git log origin/main` for each landings trigger, would make its time grow with their number.
// One grep a run reads every new-layout ident's references and finds what a grep for each would; one log serves every landings
// trigger.

use serde_json::json;

use super::super::{judge, ASKED, DIR};
use super::layouts::new_ident;
use super::{ident, run, with};
use crate::checks::tests::{held as repo, put};

// The tree-wide calls asked since the last take, `what`'s counted, and the count cleared.
fn taken(what: &str) -> usize {
    ASKED.with(|a| {
        let n = a.borrow().iter().filter(|w| **w == what).count();
        a.borrow_mut().clear();
        n
    })
}

#[test]
fn a_run_greps_the_tree_once_for_every_new_layout_ident() {
    let root = repo("pi-speed-grep");
    put(
        &root,
        "docs/a.md",
        "ONE_RULE beside TWO_RULE and THREE_RULE\n",
    );
    for name in ["ONE_RULE", "TWO_RULE", "THREE_RULE"] {
        new_ident(&root, name);
    }
    taken("grep");
    let verdict = judge(&root, "2026-12-10", None);
    assert!(verdict.problems.is_empty(), "{:?}", verdict.problems);
    assert_eq!(taken("grep"), 1);
    // and `make process-refs` greps once for its one ident
    assert_eq!(run(&root, &["--refs", "TWO_RULE"]).code, 0);
    assert_eq!(taken("grep"), 1);
}

#[test]
fn a_run_reads_main_s_log_once_for_every_landings_trigger() {
    let root = repo("pi-speed-log");
    let trigger = with(
        "triggers",
        "[{\"kind\": \"landings\", \"count\": 3, \"since\": \"2000-01-01\"}]",
    );
    for name in ["ONE_RULE", "TWO_RULE", "THREE_RULE"] {
        ident(&root, name, &trigger);
    }
    taken("log");
    let _ = judge(&root, "2026-12-10", None);
    assert_eq!(taken("log"), 1);
}

// Catches a log kept from a later day answering an earlier trigger: the log runs from the day first asked, and a trigger
// whose day is earlier reads it again; one whose day is later reads the kept log.
#[test]
fn main_s_log_is_read_again_for_an_earlier_day_alone() {
    let root = repo("pi-speed-days");
    for (name, since) in [
        ("A_RULE", "2026-01-01"),
        ("B_RULE", "2000-01-01"),
        ("C_RULE", "2026-06-01"),
    ] {
        let trigger = format!("[{{\"kind\": \"landings\", \"count\": 3, \"since\": \"{since}\"}}]");
        ident(&root, name, &with("triggers", &trigger));
    }
    taken("log");
    let _ = judge(&root, "2026-12-10", None);
    assert_eq!(taken("log"), 2);
}

// The one grep finds what a grep for each list would: a file naming an ident as a whole word (a binary one too) and each `<IDENT>.<rule>`
// bounded as a whole word, outside a binary file, a file's name aside, for two idents in the same files.
#[test]
fn one_grep_finds_what_each_ident_s_own_greps_found() {
    let root = repo("pi-speed-same");
    new_ident(&root, "ONE_RULE");
    new_ident(&root, "TWO_RULE");
    put(
        &root,
        &format!("{DIR}/ONE_RULE/CLAUDE.md"),
        "the rule's summary\n\n- `carries`: a carry.\n",
    );
    put(
        &root,
        "docs/a.md",
        "ONE_RULE.carries and TWO_RULE here\nXONE_RULE.carries ONE_RULE.Carries ONE_RULE.carriesX\nONE_RULE.json twice ONE_RULE.carries, ONE_RULE.carries\n",
    );
    std::fs::write(root.join("docs/b.bin"), b"ONE_RULE.carries\0TWO_RULEX\n").unwrap();
    // a link's text is the file's it leads to, which is read under its own name
    std::os::unix::fs::symlink("a.md", root.join("docs/link.md")).unwrap();
    put(&root, "docs/c.md", "ONE_RULE_TWO and XTWO_RULE alone\n");
    put(&root, "docs/d.md", "x\nTWO_RULE.nothing\n");
    for name in ["ONE_RULE", "TWO_RULE"] {
        assert_eq!(run(&root, &["--refs", name]).code, 0);
    }
    let read = |name: &str| -> serde_json::Value {
        serde_json::from_str(
            &std::fs::read_to_string(root.join(format!("{DIR}/{name}/refs.json"))).unwrap(),
        )
        .unwrap()
    };
    let one = read("ONE_RULE");
    assert_eq!(one["named_by"], json!(["docs/a.md", "docs/b.bin"]));
    assert_eq!(
        one["rules"],
        json!([{"file": "docs/a.md", "rule": "ONE_RULE.carries"}])
    );
    let two = read("TWO_RULE");
    assert_eq!(two["named_by"], json!(["docs/a.md", "docs/d.md"]));
    assert_eq!(
        two["rules"],
        json!([{"file": "docs/d.md", "rule": "TWO_RULE.nothing"}])
    );
    let verdict = judge(&root, "2026-12-10", None);
    assert_eq!(
        verdict.problems,
        vec![format!("docs/d.md:2 names TWO_RULE.nothing, no rule of TWO_RULE - it names none ({DIR}/TWO_RULE/CLAUDE.md); name one of them, or add the rule to its card (483 plan D11)")]
    );
}
