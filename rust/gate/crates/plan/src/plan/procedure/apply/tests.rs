// 485 T132: `make procedure-apply`, the verdict-apply kind's opening check - the process-format verdict it applies and the
// ident's files, read before the apply step's first edit.

use std::path::Path;

use super::super::super::tests::{git, repo, run};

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

// RED FIRST (495 T34): trial 6's format run 1 asked a rule's citation in `review-gate.sh`, outside the directory, so the apply step
// set it aside and one comment line took a builder's round of 13.64 min and 1,142,036 tokens. The opening check names the file a
// finding's FIX cites a rule in, the one line the step may add there.
#[test]
fn procedure_apply_names_the_code_file_a_finding_s_citation_goes_in() {
    let root = repo();
    ident(&root, "NO_POLLING");
    let files = [
        "scripts/gates/review-gate.sh",
        "scripts/git-hooks/pre-commit",
        "scripts/gates/last-run/make",
        "docs/LICENSE",
        "rust/a/src/one.rs",
        "rust/a/src/one/tests.rs",
        "rust/a/src/two/twin.rs",
        "rust/b/src/two/twin.rs",
        "docs/settings/knobs.json",
        "docs/process/OTHER/CLAUDE.md",
        "specs/1-x/spec.md",
    ];
    for f in files {
        let path = root.join(f);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            path,
            if f.ends_with("pre-commit") || f.ends_with("/make") {
                "#!/usr/bin/env bash\n"
            } else {
                "x\n"
            },
        )
        .unwrap();
    }
    git(&root, &["add", "-A"]);
    let said_of = |fix: &str| {
        let head = "process-format: NO_POLLING - 1 finding(s)\nbehavior_named: BROKEN\n";
        let at = "AT: docs/process/NO_POLLING/why.md, the paragraph\nWORDS: \"w\"\nWHY: w\n";
        let v = verdict(&root, &format!("{head}{at}FIX: {fix}\n"));
        let said = run(&root, &["procedure-apply", "NO_POLLING", &v]);
        assert_eq!(said.code, 0, "{}", said.stdout);
        said.stdout
    };
    let may = "may add one `PROCESS: NO_POLLING.<rule>` comment line in ";
    // trial 6's own words: the file by its name alone
    let out =
        said_of("Name it on the card, cite it where review-gate.sh handles `REVIEW_GATE_OK`.");
    let one = format!("{may}scripts/gates/review-gate.sh)");
    assert!(out.contains(&one), "{out}");
    // by its path, as the fix-reader completes one, each file once, the READ: line read with the FIX
    let out = said_of("cite it at `rust/a/src/one.rs`.\nREAD: rust/a/src/one.rs:12, scripts/gates/review-gate.sh:40");
    let both = format!("{may}rust/a/src/one.rs, scripts/gates/review-gate.sh)");
    assert!(out.contains(&both), "{out}");
    // 495 T66: a script with no extension, known by its `#!` line, is named by its path: its bare name is a plain word (`make`)
    let out =
        said_of("cite it in git-hooks/pre-commit by make procedure-apply, not in docs/LICENSE.");
    let hook = format!("{may}scripts/git-hooks/pre-commit)");
    assert!(out.contains(&hook), "{out}");
    // none: no citation asked; a name two files share; a test, a spec, another ident's text, a file with no comment form
    for fix in [
        "say in why.md what review-gate.sh skips",
        "cite it in twin.rs",
        "cite it in rust/a/src/one/tests.rs, spec.md, docs/process/OTHER/CLAUDE.md and knobs.json",
    ] {
        let out = said_of(fix);
        assert!(!out.contains("may add"), "{out}");
    }
}
