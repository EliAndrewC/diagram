// `make rule-history` on a scratch tree: which entries are read first, which are near, and what is said of a rule nobody has named.

use std::path::Path;

use karo_os::tempdir::TempDir;

use karo_gate_core::ci::fixtures::put;

use super::cli;

fn tried(args: &[&str]) -> Option<String> {
    cli(&args.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>())
}

fn asked(args: &[&str]) -> String {
    tried(args).unwrap()
}

pub(super) fn world(tag: &str) -> TempDir {
    let dir = TempDir::new(tag);
    let root: &Path = &dir;
    put(
        root,
        "docs/process/WOKEN/CLAUDE.md",
        "x\n\n- `only_to_act`: a.\n- `other`: b.\n",
    );
    put(root, "docs/process/WOKEN/history.md", "## Wakes that asked nothing (2026-12-25, 526 T20; the GM, RN-7)\n\n- **Weighed**: a or b.\n- **Taken**: `only_to_act`.\n- **Reopens**: a wake that\n  asks nothing.\n- **Rejected**: b,\n  for its cost.\n\n## The watchdog (2026-12-26, S9)\n\n- **Taken**: `other`.\n- **Reopens**: a watchdog down.\n");
    put(root, "docs/process/WOKEN/history/01.md", "Before any entry.\n\n## Lines that owe nothing (2026-12-03, 468 T129, 477 T486, T546)\n\n- **Taken**: `only_to_act`, as built.\n");
    put(root, "docs/process/STATUS/history.md", "## The status line (2026-12-24, 524 T13)\n\n- **Reopens**: a line said twice.\n\n## Undated, with S1000\n\n- **Weighed**: c.\n");
    put(root, "docs/process/ESCAPED/history.md", "## Filtered (2026-12-20, S153)\n\n- **Weighed**: `WOKEN.only_to_act` again.\n\n## Later (2026-12-21, S154, 477 T546)\n\n- **Weighed**: d.\n\n## Two steps off (2026-12-22, S154)\n\n- **Taken**: `WOKEN.only_to_act_now`, beside 526 T20.\n");
    put(
        root,
        "docs/process/CITED/history.md",
        "## Of the file (2026-12-19, S30)\n\n- **Taken**: `held`.\n",
    );
    put(root, "docs/process/reviewer-notes/part-1.md", "<!-- item: RN-7 -->\nToo talkative; 524 T13 was the last.\n\n<!-- item: RN-8 -->\nS1000 is another's.\n");
    put(
        root,
        "src/a.rs",
        &format!("// {}: CITED.held.\nfn a() {{}}\n", "PROCESS"),
    );
    dir
}

// Would catch an attempt at the same trouble that stands in another decision's history left out, one that only the shared note tells of,
// a second step taken, an entry that names a shared task only in passing brought in, and a `Reopens` line cut at its wrap.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn the_entries_that_name_the_rule_or_share_a_source_stand_first_and_the_decision_s_others_after() {
    let dir = world("rule-history");
    let root = dir.display().to_string();
    let said = asked(&["WOKEN.only_to_act", &root]);
    let (first, near) = said.split_once("\nNEAR").unwrap();
    assert!(first.starts_with("rule-history: WOKEN.only_to_act\n\nTO READ FIRST"),);
    let entries: Vec<&str> = first.lines().skip(3).collect();
    let five = [
        "- WOKEN: Wakes that asked nothing (2026-12-25, 526 T20; the GM, RN-7) [names the rule] docs/process/WOKEN/history.md:1",
        "  Reopens: a wake that asks nothing.",
        "- STATUS: The status line (2026-12-24, 524 T13) [shares 524 T13] docs/process/STATUS/history.md:1",
        "  Reopens: a line said twice.",
        "- ESCAPED: Later (2026-12-21, S154, 477 T546) [shares 477 T546] docs/process/ESCAPED/history.md:5",
        "- ESCAPED: Filtered (2026-12-20, S153) [names the rule] docs/process/ESCAPED/history.md:1",
        "- WOKEN: Lines that owe nothing (2026-12-03, 468 T129, 477 T486, T546) [names the rule] docs/process/WOKEN/history/01.md:3",
    ];
    assert_eq!(entries, five);
    let of_it = "- WOKEN: The watchdog (2026-12-26, S9) [the same decision] docs/process/WOKEN/history.md:10\n  Reopens: a watchdog down.\n";
    assert!(near.ends_with(&format!(": 1\n{of_it}")), "{near}");
}

// Would catch the rules that the task's own files cite left out.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn an_entry_that_names_a_rule_the_files_cite_is_near() {
    let dir = world("rule-history-files");
    let root: &Path = &dir;
    karo_gate_core::ci::fixtures::git(root, &["init", "-q"]);
    let said = asked(&["WOKEN.other", &root.display().to_string(), "src"]);
    let (_, near) = said.split_once("\nNEAR").unwrap();
    assert!(near
        .contains("- CITED: Of the file (2026-12-19, S30) [names CITED.held, cited in the files]"),);
}

// Would catch a wrong name answered as though nothing had been tried.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn a_rule_nobody_has_named_is_said_to_be_new_or_wrong() {
    let dir = world("rule-history-none");
    let root = dir.display().to_string();
    let said = asked(&["WOKEN.gone", &root]);
    assert!(said.starts_with("rule-history: WOKEN.gone\ndocs/process/WOKEN/CLAUDE.md names no such rule: a new one, or a wrong name.\nNo history entry names it.\n"), "{said}");
    let said = asked(&["GONE.rule", &root]);
    assert!(said.contains("No decision docs/process/GONE/ stands"),);
    assert!(said.contains("cite: 0\n"), "{said}");
    for odd in [&[][..], &["WOKEN", &root], &["", &root]] {
        assert_eq!(tried(odd), None);
    }
}

// Would catch a review's decisions passed over for the tree's, which hold the entry the reviewed work wrote of itself; those the review has
// not lost; one new with the work, an empty directory there, still read; and the notes looked for in the bundle, which has none.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out.
#[test]
fn the_decisions_a_review_holds_are_read_in_the_tree_s_place() {
    let dir = world("rule-history-copy");
    let copy = TempDir::new("rule-history-copied");
    let at: &Path = &copy;
    put(at, "docs/process/WOKEN/CLAUDE.md", "- `only_to_act`: a.\n");
    put(
        at,
        "docs/process/WOKEN/history.md",
        "## Kept (2026-12-25, RN-7)\n\n- **Taken**: `only_to_act`.\n",
    );
    put(
        at,
        "docs/process/STATUS/history.md",
        "## Told of (2026-12-24, 524 T13)\n\n- **Weighed**: c.\n",
    );
    std::fs::create_dir_all(at.join("docs/process/ESCAPED")).unwrap();
    put(
        &dir,
        "docs/process/CITED/history.md",
        "## Of the tree (2026-12-19, 524 T13)\n\nx\n",
    );
    let (root, from) = (dir.display().to_string(), at.display().to_string());
    let said = asked(&["--histories", &from, "WOKEN.only_to_act", &root]);
    assert!(said.contains("Kept (2026-12-25, RN-7) [names the rule]"),);
    assert!(
        said.contains("Told of (2026-12-24, 524 T13) [shares 524 T13]")
            && !said.contains("Wakes that")
    );
    assert!(said.contains("- CITED: Of the tree") && !said.contains("- ESCAPED"));
}
