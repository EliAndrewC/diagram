// 485 T132: `make procedure-apply`, the verdict-apply kind's opening check - the process-format verdict it applies and the
// ident's files, read before the apply step's first edit.

use std::path::Path;

use super::super::super::tests::{repo, run};

// A new-layout ident `id` under `root`: its card and why.md.
fn ident(root: &Path, id: &str) {
    let dir = root.join("docs/process").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("CLAUDE.md"), "# card\n").unwrap();
    std::fs::write(dir.join("why.md"), "# why\n").unwrap();
}

// A verdict file under `root` holding `text`, its path.
fn verdict(root: &Path, text: &str) -> String {
    let path = root.join("485-T01-format1.md");
    std::fs::write(&path, text).unwrap();
    path.display().to_string()
}

const TWO: &str = "BUNDLE: /x/run/NO_POLLING-bundle.md\nprocess-format: NO_POLLING - 2 finding(s)\nterse_card: HOLDS\n\
reasons_sourced: BROKEN\nAT: docs/process/NO_POLLING/why.md, \"- **`waiter`**\"\nWORDS: \"no source says\"\nWHY: w\nFIX: cut\n\
tested_behaviors_stated: BROKEN\nAT: rust/guard/src/x/tests.rs, `a_test`\nWHY: w\nFIX: say it in the card\n";

// RED FIRST: the gate has no procedure-apply verb, so a format fix round was briefed as a whole builder's task.
#[test]
fn procedure_apply_opens_on_a_verdict_with_broken_findings_and_names_the_ident_s_files() {
    let root = repo();
    ident(&root, "NO_POLLING");
    let v = verdict(&root, TWO);
    let said = run(&root, &["procedure-apply", "NO_POLLING", &v]);
    assert_eq!(said.code, 0, "{}", said.stdout);
    let out = &said.stdout;
    let opens = out.contains("procedure-apply: open - NO_POLLING, 2 BROKEN finding(s)");
    assert!(opens, "{out}");
    let card = "docs/process/NO_POLLING/CLAUDE.md";
    let both = out.contains(card) && out.contains("docs/process/NO_POLLING/why.md");
    assert!(both, "{out}");
    let first = out.contains("1. reasons_sourced at docs/process/NO_POLLING/why.md");
    assert!(first, "{out}");
    // a finding placed outside the directory is still applied in the directory's text, and one with no quotation is said
    assert!(out.contains("2. tested_behaviors_stated at rust/guard/src/x/tests.rs (outside the directory: its FIX lands in the directory's text; no WORDS quoted)"), "{out}");
}

// Whether `said` exited `code` and printed each of `words`.
fn says(said: &crate::Reply, code: i32, words: &[&str]) -> bool {
    said.code == code && words.iter().all(|w| said.stdout.contains(w))
}

#[test]
fn procedure_apply_refuses_a_verdict_with_nothing_to_apply_or_of_another_ident() {
    let root = repo();
    ident(&root, "NO_POLLING");
    let other = "no `process-format: NO_POLLING - <n> finding(s)` line";
    let cases = [
        (
            "BUNDLE: b\nprocess-format: NO_POLLING - 0 finding(s)\nterse_card: HOLDS\n",
            "rules no rule BROKEN",
        ),
        (
            "BUNDLE: b\nprocess-format: OTHER - 1 finding(s)\nterse_card: BROKEN\nAT: a\n",
            other,
        ),
        ("{\"ruling\": \"accept\"}", other),
    ];
    for (text, why) in cases {
        let v = verdict(&root, text);
        let said = run(&root, &["procedure-apply", "NO_POLLING", &v]);
        let ok = says(
            &said,
            1,
            &["procedure-apply: refused - ", why, "a fix-round builder"],
        );
        assert!(ok, "{}", said.stdout);
    }
    // no verdict file
    let said = run(
        &root,
        &["procedure-apply", "NO_POLLING", "/nonexistent/v.md"],
    );
    assert!(says(&said, 1, &["cannot be read"]), "{}", said.stdout);
}

#[test]
fn procedure_apply_refuses_an_ident_not_in_the_new_layout_and_a_bad_call() {
    let root = repo();
    let v = verdict(&root, TWO);
    let said = run(&root, &["procedure-apply", "NO_POLLING", &v]);
    let layout = "docs/process/NO_POLLING/ is no new-layout directory";
    assert!(says(&said, 1, &[layout]), "{}", said.stdout);
    ident(&root, "NO_POLLING");
    std::fs::write(root.join("docs/process/NO_POLLING/decision.md"), "old\n").unwrap();
    let said = run(&root, &["procedure-apply", "NO_POLLING", &v]);
    assert!(says(&said, 1, &[layout]), "{}", said.stdout);
    let said = run(&root, &["procedure-apply", "no_polling", &v]);
    assert!(says(&said, 2, &["is no ident"]), "{}", said.stdout);
    let said = run(&root, &["procedure-apply", "NO_POLLING"]);
    let usage = "usage: l7r-gate plan procedure-apply";
    assert!(says(&said, 2, &[usage]), "{}", said.stdout);
}
