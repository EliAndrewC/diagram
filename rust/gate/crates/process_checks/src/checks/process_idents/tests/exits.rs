// A change to what tooling refuses is written into its process decision: the exits and settings the delta changes, the bare
// citation `--delta` refuses, and the hand-in's question with its two answers.

use std::path::Path;

use l7r_os::tempdir::TempDir;

use super::super::exits::{changed, owed};
use super::super::DIR;
use super::layouts::new_ident;
use super::{cite, ident, run, GOOD};
use crate::checks::tests::{based, commit, held as repo, put};

const CODE: &str = "rust/gate/x.rs";

// A tree holding `NEW_RULE`, its card naming `bites`, the old-layout `OLD_RULE` and `files`, all at the base.
fn at_base(tag: &str, files: &[(&str, &str)]) -> TempDir {
    let root = repo(tag);
    new_ident(&root, "NEW_RULE");
    ident(&root, "OLD_RULE", GOOD);
    let card = "the rule's summary\n\n- `bites`: it bites.\n";
    put(&root, &format!("{DIR}/NEW_RULE/CLAUDE.md"), card);
    for (path, text) in files {
        put(&root, path, text);
    }
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    based(&root);
    root
}

// The places of the exits the tree changes.
fn places(root: &Path) -> Vec<String> {
    changed(root).into_iter().map(|e| e.at).collect()
}

fn rust(words: &str, body: &str) -> String {
    format!("{}fn f(n: u32) {{\n{body}}}\n", cite("//", words))
}

const REFUSED: &str = "    if n > 3 {\n        refuse(n);\n    }\n";

// Would catch a new refusal citing its decision bare passed by the builder's checks, or one naming a rule refused, or the question
// of the hand-in not said there.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_exit_cites_rule.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn a_new_refusal_citing_its_decision_bare_is_refused_until_it_names_a_rule() {
    let root = at_base("pi-exits-bare", &[(CODE, &rust("NEW_RULE", ""))]);
    assert!(places(&root).is_empty());
    put(&root, CODE, &rust("NEW_RULE", REFUSED));
    let out = run(&root, &["--delta"]);
    let says = "rust/gate/x.rs:4 (`f`) is an exit or setting this work changes, and cites NEW_RULE bare - name the rule it carries out above it, PROCESS: NEW_RULE.<rule>: bites; or a new one, added to docs/process/NEW_RULE/CLAUDE.md";
    assert!(out.code == 1 && out.stderr.contains(says), "{}", out.stderr);
    // a rule its card does not hold: `rules.rs`'s refusal
    put(&root, CODE, &rust("NEW_RULE.barks", REFUSED));
    let out = run(&root, &["--delta"]);
    let none = "names NEW_RULE.barks, no rule of NEW_RULE";
    assert!(out.code == 1 && out.stderr.contains(none), "{}", out.stderr);
    put(&root, CODE, &rust("NEW_RULE.bites", REFUSED));
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let out = run(&root, &["--delta"]);
    let will = "the hand-in will ask which rule of NEW_RULE this work adds or changes (rust/gate/x.rs:4 (`f`))";
    assert!(
        out.code == 0 && out.stdout.contains(will),
        "{}{}",
        out.stdout,
        out.stderr
    );
    // an old-layout ident names no rules
    put(&root, CODE, &rust("OLD_RULE", REFUSED));
    assert!(places(&root).is_empty());
}

// Would catch a changed condition over a standing refusal missed (on one line, over several, an `else` or a match arm), or a change
// elsewhere in the function, a comment, a moved or re-indented line read as one.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn a_refusal_is_changed_by_its_own_line_or_its_condition_alone() {
    let body = "    let a = n;\n    if a\n        > 3\n        && a < 9\n    {\n        let why = a;\n        // refused(\n        return refuse(\n            why,\n        );\n    }\n    done(a);\n";
    let was = rust("NEW_RULE.bites", body);
    let root = at_base("pi-exits-condition", &[(CODE, &was)]);
    let with = |from: &str, to: &str| {
        put(&root, CODE, &was.replace(from, to));
        places(&root)
    };
    let hit = vec!["rust/gate/x.rs:10 (`f`)".to_owned()];
    assert_eq!(with("a < 9", "a < 8"), hit);
    assert_eq!(with("return refuse(", "return refuse(1,"), hit);
    for (from, to) in [
        ("let a = n;", "let a = n + 0;"),
        ("done(a);", "done(a + 1);"),
        ("// refused(", "// refused( so"),
        ("        return refuse(", "    return refuse("),
    ] {
        assert!(with(from, to).is_empty(), "{to}");
    }
    let arms = "    match n {\n        3 => {\n            refuse(n);\n        }\n        _ => done(n),\n    }\n    refuse(0);\n";
    put(&root, CODE, &rust("NEW_RULE.bites", arms));
    commit(&root);
    based(&root);
    put(
        &root,
        CODE,
        &rust("NEW_RULE.bites", &arms.replace("3 =>", "4 =>")),
    );
    assert_eq!(places(&root), ["rust/gate/x.rs:5 (`f`)"]);
    // the whole function moved to a file of its own
    std::fs::remove_file(root.join(CODE)).unwrap();
    put(&root, "rust/gate/y.rs", &rust("NEW_RULE.bites", arms));
    commit(&root);
    assert!(places(&root).is_empty(), "{:?}", places(&root));
}

// Would catch a citation of the file's opening comments, or of another item of the file, not read for a refusal citing nothing.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn a_refusal_citing_nothing_is_governed_by_its_file() {
    let bare = "fn f() {\n    refuse(1);\n}\n";
    let opened = format!("{}\n{bare}", cite("//", "NEW_RULE"));
    let beside = format!(
        "fn a() {{}}\n\n{}fn g() {{}}\n\n{bare}",
        cite("//", "NEW_RULE")
    );
    let root = at_base("pi-exits-file", &[]);
    put(&root, CODE, &opened);
    let out = run(&root, &["--delta"]).stderr;
    assert!(out.contains("cites NEW_RULE bare"), "{out}");
    // another item's citation is not this one's to name a rule in, and the hand-in asks all the same
    put(&root, CODE, &beside);
    let out = run(&root, &["--delta"]);
    assert!(
        !out.stderr.contains("cites NEW_RULE bare"),
        "{}",
        out.stderr
    );
    assert_eq!(places(&root), ["rust/gate/x.rs:7 (`f`)"]);
    put(&root, CODE, bare);
    assert!(places(&root).is_empty());
}

// Would catch a changed setting, a make target's exit or a script's missed, one moved unchanged read as changed, or a recipe line
// with no exit read as one.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn a_setting_and_a_shell_exit_are_read_as_a_refusal_is() {
    let cited = cite("//", "NEW_RULE.bites");
    let knob = |n: u32| format!("{cited}const CAP: u32 = {n};\n");
    let hash = cite("#", "NEW_RULE.bites");
    let make = |line: &str| {
        format!("all:\n\ttrue\n\n{hash}go: export A = 1\ngo: ## goes\n\t@true\n\t{line}\n")
    };
    let script = |line: &str| format!("#!/bin/sh\n{hash}\ntrue\n{line}\n");
    let root = at_base(
        "pi-exits-shell",
        &[
            (CODE, &knob(4)),
            ("Makefile", &make("true")),
            ("scripts/a.sh", &script("true")),
        ],
    );
    put(&root, CODE, &knob(5));
    put(&root, "Makefile", &make("[ -n \"$$A\" ] || exit 2"));
    put(&root, "scripts/a.sh", &script("exit 1"));
    let all = [
        "Makefile:8 (its exit)",
        "rust/gate/x.rs:2 (the setting CAP)",
        "scripts/a.sh:5 (its exit)",
    ];
    assert_eq!(places(&root), all);
    put(&root, "Makefile", &make("false"));
    put(&root, "scripts/a.sh", &script("true"));
    std::fs::remove_file(root.join(CODE)).unwrap();
    put(&root, "rust/gate/y.rs", &knob(4));
    assert!(places(&root).is_empty(), "{:?}", places(&root));
}

// Would catch the question answered by a history.md entry naming another task or by a line with no reason or of another ident, or
// not answered by the entry naming the task or by the line with its reason.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn the_question_is_answered_by_the_history_entry_or_the_message_s_line() {
    let root = at_base("pi-exits-owed", &[]);
    put(&root, CODE, &rust("NEW_RULE.bites", REFUSED));
    let tasks = ["T19".to_owned()];
    let ask = |message: &str| owed(&root, None, "483", &tasks, message);
    let why = ask("the work");
    let says = "this work changes what NEW_RULE governs: rust/gate/x.rs:4 (`f`) - which rule of it does it add or change? Its rules: bites; or a new one, added to docs/process/NEW_RULE/CLAUDE.md. Owed in this hand-in: that rule in docs/process/NEW_RULE/CLAUDE.md, its reason in why.md where that moves, and a history.md entry naming 483 T19";
    assert!(why.len() == 1 && why[0].starts_with(says), "{why:?}");
    assert_eq!(ask("Rule unchanged: NEW_RULE - no").len(), 1);
    assert_eq!(
        ask("Rule unchanged: OLD_RULE - its words alone moved").len(),
        1
    );
    let line = "s\n\nRule unchanged: OLD_RULE, `NEW_RULE` - its words alone moved";
    assert!(ask(line).is_empty());
    let entry = |id: &str| {
        let text = format!("## A bite (2026-12-21, {id})\n\n- **Taken**: it.\n");
        put(&root, &format!("{DIR}/NEW_RULE/history.md"), &text);
        ask("the work").len()
    };
    assert_eq!(entry("483 T1"), 1);
    assert_eq!(entry("482 T19"), 1);
    assert_eq!(entry("483 T19"), 0);
    // a card naming no rule yet says so
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        "the rule's summary\n",
    );
    put(&root, &format!("{DIR}/NEW_RULE/history.md"), "## A bite\n");
    assert!(ask("the work")[0].contains("Its rules: it names none yet; or"));
}

// Would catch a merge asked for the exits its other parent brings, or not for the one its resolution wrote; and a repair, naming no
// task, not answered by the entry its work carries.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn a_merge_is_asked_of_the_exits_neither_parent_holds() {
    let root = at_base("pi-exits-merge", &[]);
    put(&root, CODE, &rust("NEW_RULE.bites", REFUSED));
    commit(&root);
    let ask = || owed(&root, Some("HEAD"), "main", &[], "the merge");
    assert!(ask().is_empty(), "{:?}", ask());
    let other = "rust/gate/z.rs";
    put(&root, other, &rust("NEW_RULE.bites", REFUSED));
    let why = ask().concat();
    assert!(why.contains(other) && !why.contains(CODE), "{why}");
    assert!(
        why.contains("entry naming the task whose rule it is"),
        "{why}"
    );
    let entry = "## A bite (482 T01)\n";
    put(&root, &format!("{DIR}/NEW_RULE/history.md"), entry);
    assert!(ask().is_empty());
}

// Would catch a change made by taking lines out asked of nobody: a line of a refusal's condition, the refusal, its whole function or
// file, a script's exit, a setting; or a line taken out that is no part of one asked for.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn a_refusal_changed_by_a_line_taken_out_is_asked_for() {
    let body =
        "    if n\n        > 3\n        && n < 9\n    {\n        refuse(n);\n    }\n    done(n);\n";
    let was = rust("NEW_RULE.bites", body);
    let knob = format!("{}const CAP: u32 = 4;\n", cite("//", "NEW_RULE.bites"));
    let script = format!("#!/bin/sh\n{}\ntrue\nexit 1\n", cite("#", "NEW_RULE.bites"));
    let files = [
        (CODE, was.as_str()),
        ("rust/gate/k.rs", &knob),
        ("scripts/a.sh", &script),
    ];
    let root = at_base("pi-exits-gone", &files);
    let gone = "at the base, a line of it taken out";
    let at = [format!("rust/gate/x.rs:7 (`f`) {gone}")];
    put(&root, CODE, &was.replace("    done(n);\n", ""));
    assert!(places(&root).is_empty());
    for cut in [
        "        && n < 9\n",
        "        refuse(n);\n",
        &was[was.find("fn f").unwrap()..],
    ] {
        put(&root, CODE, &was.replace(cut, ""));
        assert_eq!(places(&root), at, "{cut}");
    }
    std::fs::remove_file(root.join(CODE)).unwrap();
    assert_eq!(places(&root), at);
    put(&root, CODE, &was);
    put(&root, "rust/gate/k.rs", "fn k() {}\n");
    put(&root, "scripts/a.sh", &script.replace("exit 1\n", ""));
    let both = [
        format!("scripts/a.sh:5 (its exit) {gone}"),
        format!("rust/gate/k.rs:2 (the setting CAP) {gone}"),
    ];
    assert_eq!(places(&root), both);
    // a citation the taken-out exit made bare is nobody's to name a rule in
    let bare = cite("//", "NEW_RULE");
    put(&root, CODE, &rust("NEW_RULE", REFUSED));
    commit(&root);
    based(&root);
    put(&root, CODE, &format!("{bare}fn f() {{}}\n"));
    let out = run(&root, &["--delta"]);
    assert!(
        out.code == 0 && out.stdout.contains(gone),
        "{}{}",
        out.stdout,
        out.stderr
    );
}

// Would catch several exits taken out of one file said in another order than by their words, the later of two alike first.
#[test]
fn exits_taken_out_are_said_by_their_words() {
    let rule = cite("#", "NEW_RULE.bites");
    let script = format!("#!/bin/sh\n{rule}\ntrue\nz || exit 1\na || exit 1\nb\na || exit 1\nc\n");
    let root = at_base("pi-exits-order", &[("scripts/a.sh", &script)]);
    let left = script.replace("z || exit 1\n", "");
    put(&root, "scripts/a.sh", &left.replace("a || exit 1\n", ""));
    let at = |n: u32| format!("scripts/a.sh:{n} (its exit) at the base, a line of it taken out");
    assert_eq!(places(&root), [at(8), at(6), at(5)]);
}

// Would catch an added line that opens as a diff's header does taken for the next file's name, the exits after it read as that file's.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn an_exit_after_a_line_that_opens_with_plus_signs_is_its_own_file_s() {
    let root = at_base("pi-exits-plus", &[(CODE, &rust("NEW_RULE.bites", ""))]);
    let body = format!("    let s = \"\n++ b/none\n\";\n{REFUSED}");
    put(&root, CODE, &rust("NEW_RULE.bites", &body));
    assert_eq!(places(&root), ["rust/gate/x.rs:7 (`f`)"]);
}

// Would catch a changed condition over a standing shell exit missed in any form the scripts and recipes write one (S1194), or a
// change beside it - a sibling block, a comment, the line said before the exit - read as one.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn a_shell_exit_is_changed_by_its_condition() {
    let script =
        "if [ OLD ]; then\n  true\nfi\n# said\necho OLD\nif a; then\n  echo b\n  exit 1\nfi\n";
    let recipe = "go:\n\t@if a; then \\\n\t  b; \\\n\tfi; \\\n\tif c; then \\\n\t  echo d; \\\n\t  exit 2; \\\n\tfi\n";
    // each: the file, its text, the words changed, and whether its exit is asked for
    let cases = [
        ("scripts/a.sh", script, "if a;", true),
        ("scripts/a.sh", script, "echo b", false),
        ("scripts/a.sh", script, "[ OLD ]", false),
        ("scripts/a.sh", script, "# said", false),
        (
            "scripts/a.sh",
            "if a &&\n   b; then\n    exit 1\nfi\n",
            "b;",
            true,
        ),
        (
            "scripts/a.sh",
            "if a &&\n   b\nthen\n  exit 1\nfi\n",
            "b\n",
            true,
        ),
        ("scripts/a.sh", "if a\nthen\n  exit 1\nfi\n", "a\n", true),
        (
            "scripts/a.sh",
            "if a; then\n  b\nelif c; then\n  exit 1\nfi\n",
            "elif c",
            true,
        ),
        (
            "scripts/a.sh",
            "case $x in\n  a|b)\n    exit 1 ;;\nesac\n",
            "a|b",
            true,
        ),
        (
            "scripts/a.sh",
            "a &&\n  b || {\n    echo c\n    exit 1\n  }\n",
            "a &&",
            true,
        ),
        (
            "scripts/a.sh",
            "a \\\n  b $(c) \\\n  || exit 1\n",
            "a \\",
            true,
        ),
        (
            "scripts/a.sh",
            "if a; then\n  while b; do\n    c\n  done\n  exit 1\nfi\n",
            "while b",
            false,
        ),
        ("scripts/a.sh", "f() {\n  a\n  exit 1\n}\n", "f()", false),
        ("scripts/make/a.mk", recipe, "if c", true),
        ("scripts/make/a.mk", recipe, "if a", false),
        ("scripts/make/a.mk", recipe, "echo d", false),
        (
            "scripts/make/a.mk",
            "ifdef A\ngo:\n\ta\n\texit 2\nendif\n",
            "ifdef A",
            false,
        ),
    ];
    let cited = cite("#", "NEW_RULE.bites");
    let root = at_base("pi-exits-shell-condition", &[]);
    for (n, (file, text, words, asked)) in cases.into_iter().enumerate() {
        let was = format!("{cited}# case {n}\n\n{text}");
        put(&root, file, &was);
        commit(&root);
        based(&root);
        put(
            &root,
            file,
            &was.replacen(words, &format!("new {words}"), 1),
        );
        let new = places(&root);
        // the base's side reads the old line taken out, the same exit, and says it once
        assert_eq!(new.len(), usize::from(asked), "{words} of {text}: {new:?}");
        std::fs::remove_file(root.join(file)).unwrap();
    }
}

// Would catch a script's exit asked of its file's opening alone where the block around it cites its own decision, or two exits of
// one text under two decisions taken for one, the one whose condition lost a line then asked of nobody.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn a_shell_exit_is_governed_by_the_comments_above_its_condition() {
    let block = |ident: &str, a: &str| {
        let by = cite("#", ident);
        format!("{by}if out; then\n  if {a}\n    b; then\n    exit 1\n  fi\nfi\n")
    };
    let text = |a: &str, b: &str| {
        format!(
            "#!/bin/sh\n\n{}{}",
            block("NEW_RULE", a),
            block("OTHER_RULE", b)
        )
    };
    let root = at_base("pi-exits-shell-cited", &[]);
    new_ident(&root, "OTHER_RULE");
    put(&root, "scripts/a.sh", &text("a &&", "a &&\n    c &&"));
    commit(&root);
    based(&root);
    put(&root, "scripts/a.sh", &text("z &&", "a &&\n    c &&"));
    let idents = |root: &Path| -> Vec<String> {
        let all = changed(root).into_iter();
        all.flat_map(|e| e.idents.into_keys()).collect()
    };
    assert_eq!(idents(&root), ["NEW_RULE"]);
    put(&root, "scripts/a.sh", &text("z &&", "a &&"));
    assert_eq!(idents(&root), ["NEW_RULE", "OTHER_RULE"]);
}
