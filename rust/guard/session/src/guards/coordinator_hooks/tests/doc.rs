// `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits` THE SMALL DOC EDIT (477 T273; the GM 2026-12-09: "we have a LOT of markdown files and other doc files, so being able to tweak
// wording in them without a full task seems important"): the main session's small Edit of a `.md` doc passes, its filing named; a
// Write, a shell write, a large edit, a changed quotation, a generated file and a doc the engine or a test reads stay refused, the
// refusal naming the direct route first.

use serde_json::json;

use super::{ask, bash, event, put, refused, world};
use l7r_hooks::protocol::Answer;

// The main session's Edit of `file` in `clone`, `old` replaced by `new`.
fn edit_of(clone: &std::path::Path, file: &str, old: &str, new: &str) -> Vec<Answer> {
    let input = json!({"file_path": clone.join(file), "old_string": old, "new_string": new});
    ask(&event("Edit", &input, clone), clone, 1000.0)
}

// The filing a passed doc edit is told, for `rel`.
fn filed(got: &[Answer], rel: &str) -> bool {
    matches!(got, [Answer::Notice(t)] if t.contains(&format!("make file-staged MSG=\"<subject>\" FILES=\"{rel}\"")))
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits.
#[test]
fn a_small_edit_of_a_md_doc_passes_and_is_told_its_filing() {
    let (_dir, clone) = world("doc-small");
    // the live case (477 T272): a three-line note in the root CLAUDE.md, anchored on the line it follows
    let note = "anchor\n- one\n- two\n- three";
    assert!(filed(
        &edit_of(&clone, "CLAUDE.md", "anchor", note),
        "CLAUDE.md"
    ));
    for doc in [
        "docs/guards.md",
        "research/CLAUDE.md",
        "rust/guard/CLAUDE.md",
        "scripts/container/builder/common.md",
        ".claude/agents/builder.md",
        "specs/449-rust-codebase/port-talk-handoff.md",
        "docs/process/audits/coordinator-guard.md",
    ] {
        assert!(filed(&edit_of(&clone, doc, "x", "y"), doc), "{doc}");
    }
    // a quotation the edit keeps, a value after `=` and a code span's quotes are no quotation changed
    let kept = "the GM: \"keep it\" said, and `\"a\"` with MSG=\"x\"";
    let moved = "the GM: \"keep it\" said, and `\"b\"` with MSG=\"y\"";
    assert!(filed(
        &edit_of(&clone, "docs/a.md", kept, moved),
        "docs/a.md"
    ));
    // a quote mark with no close is no quotation
    assert!(filed(
        &edit_of(&clone, "docs/a.md", "5\" of rain", "5 inches of rain"),
        "docs/a.md"
    ));
    // a file whose head names no generator, read from the disk
    put(&clone.join("docs/b.md"), "# b\n\ntext\n");
    assert!(filed(
        &edit_of(&clone, "docs/b.md", "text", "words"),
        "docs/b.md"
    ));
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits.
#[test]
fn a_doc_edit_past_small_is_refused_naming_the_direct_route_first() {
    let (_dir, clone) = world("doc-large");
    let lines = "a\n".repeat(super::super::doc::SMALL_LINES + 1);
    let bytes = "a".repeat(super::super::doc::SMALL_BYTES + 1);
    let replace = json!({"file_path": clone.join("docs/x.md"), "old_string": "x", "new_string": "y", "replace_all": true});
    let whole = json!({"file_path": clone.join("docs/x.md"), "content": "y"});
    for (got, why) in [
        (edit_of(&clone, "docs/x.md", "x", &lines), "7 lines"),
        (edit_of(&clone, "docs/x.md", &lines, "x"), "7 lines"),
        (edit_of(&clone, "docs/x.md", "x", &bytes), "1201 bytes"),
        (
            ask(&event("Edit", &replace, &clone), &clone, 1000.0),
            "replace_all",
        ),
        (
            ask(&event("Write", &whole, &clone), &clone, 1000.0),
            "a whole-file Write",
        ),
        (
            edit_of(&clone, "docs/x.md", "he said \"no\" then", "he said then"),
            "it changes a quotation",
        ),
        (
            edit_of(&clone, "docs/x.md", "> the GM's line", "> a new line"),
            "it changes a quotation",
        ),
        (
            edit_of(&clone, "docs/x.md", "\u{201c}words\u{201d}", "words"),
            "it changes a quotation",
        ),
    ] {
        assert!(
            refused(&got, &format!("BLOCKED: docs/x.md - {why}")),
            "{why}"
        );
        let Answer::Refuse(text) = &got[0] else {
            unreachable!()
        };
        let (route, brief) = (
            text.find("make file-staged MSG=\"<subject>\" FILES=\"docs/x.md\"")
                .unwrap(),
            text.find("make builder-brief").unwrap(),
        );
        assert!(route < brief, "{why}");
        assert!(text.contains("then edit within 10 minutes"), "{why}");
    }
    // a shell write of a doc: the Edit tool is the route, the escape in the command's own form
    let got = bash(&clone, "echo x >> docs/x.md");
    assert!(refused(&got, "BLOCKED: docs/x.md - a shell write"));
    assert!(refused(
        &got,
        "the Edit tool, at most 6 lines and 1200 bytes a side"
    ));
    assert!(refused(&got, "before the command"));
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits.
#[test]
fn a_generated_doc_and_one_the_engine_or_a_test_reads_stay_refused() {
    let (_dir, clone) = world("doc-held");
    put(
        &clone.join("docs/made.md"),
        "<!-- GENERATED BY `l7r-gate x` - DO NOT EDIT. -->\n# made\n",
    );
    for (doc, why) in [
        ("specs/461-lane/plan-done.md", "a generated file"),
        ("specs/461-lane/tasks-done.md", "a generated file"),
        ("specs/461-lane/archive/INDEX.md", "a generated file"),
        ("docs/generated/x.md", "a generated file"),
        ("docs/made.md", "a generated file"),
        (
            "pool/hamlets/x.notes.md",
            "a pool map's notes, read by the engine",
        ),
        ("tests/fixtures/x/y.md", "a test fixture"),
        (
            "rust/gate/crates/plan/src/plan/bundle/fixtures/a.md",
            "a test fixture",
        ),
    ] {
        let got = edit_of(&clone, doc, "x", "y");
        assert!(refused(&got, &format!("BLOCKED: {doc} - {why}")), "{doc}");
        // the file takes no small edit, so its refusal names none (message-check's FAIL), but what changes it and a builder
        assert!(!refused(&got, "make file-staged"), "{doc}");
        assert!(
            refused(&got, "Change its writer or reader instead."),
            "{doc}"
        );
        assert!(
            refused(&got, "Brief a builder:  make builder-brief"),
            "{doc}"
        );
    }
    // what is no .md doc keeps its own refusal, naming no direct route
    for (file, words) in [
        (
            "Makefile",
            "BLOCKED: Makefile - the coordinating session writes only",
        ),
        ("rust/guard/src/lib.rs", "own code changes go to a builder"),
        (
            "specs/461-lane/spec.md",
            "a spec or plan is drafted by an agent",
        ),
        (
            "specs/461-lane/plan.md",
            "a spec or plan is drafted by an agent",
        ),
    ] {
        let got = edit_of(&clone, file, "x", "y");
        assert!(refused(&got, words), "{file}");
        assert!(!refused(&got, "make file-staged"), "{file}");
    }
    // the permit passes a refused doc edit as it passes the rest
    assert!(bash(&clone, "COORDINATOR_EDIT_OK=\"a big doc rewrite\" true").is_empty());
    assert!(edit_of(&clone, "docs/generated/x.md", "x", "y").is_empty());
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits.
#[test]
fn a_part_of_a_quotation_in_the_file_is_refused_where_the_edit_names_only_the_part() {
    // 477 T306 (the tier review's f427): the usual minimal Edit names a fragment of the GM's words, not the whole quotation, so the
    // bar reads the file the edit lands in
    let (_dir, clone) = world("doc-part");
    put(
        &clone.join("docs/why.md"),
        "# why\n\n> the GM's own words here\n\nthe GM said \"keep the moat wide\" then, and \"hold the\nnorth gate\" after\n\nplain prose\n",
    );
    let slipped = [
        // a fragment of a `>` line without its `>`
        ("own words", "words", "it changes a quotation"),
        // a fragment inside a quoted span without its marks
        ("moat wide", "moat narrow", "it changes a quotation"),
        // a quoted span wrapped over two lines, its opening mark in the edit and its closing one not
        ("and \"hold the", "and \"keep the", "it changes a quotation"),
        // the wrapped span's second line alone
        ("north gate", "south gate", "it changes a quotation"),
        // a new quotation written in
        (
            "plain prose",
            "the GM: \"new words\"",
            "it adds a quotation",
        ),
    ]
    .into_iter()
    .filter(|(old, new, why)| {
        !refused(
            &edit_of(&clone, "docs/why.md", old, new),
            &format!("BLOCKED: docs/why.md - {why}"),
        )
    })
    .map(|(old, ..)| old)
    .collect::<Vec<_>>();
    assert!(slipped.is_empty(), "{slipped:?}");
    // prose outside every quotation, beside them, still passes
    assert!(filed(
        &edit_of(&clone, "docs/why.md", "plain prose", "plainer prose"),
        "docs/why.md"
    ));
    assert!(filed(
        &edit_of(&clone, "docs/why.md", "\" then, and", "\" at first, and"),
        "docs/why.md"
    ));
    // the same words quoted twice are two quotations: one copy changed is refused (the plan review's note)
    put(
        &clone.join("docs/twice.md"),
        "first \"hold\" here\n\nthen \"hold\" there\n",
    );
    assert!(refused(
        &edit_of(&clone, "docs/twice.md", "then \"hold\"", "then \"keep\""),
        "BLOCKED: docs/twice.md - it changes a quotation"
    ));
    // a stray mark pairs within its paragraph alone, so the prose past a blank line stays editable
    put(
        &clone.join("docs/rain.md"),
        "5\" of rain\n\nthe next \"line\n\nplain\n",
    );
    assert!(filed(
        &edit_of(&clone, "docs/rain.md", "plain", "plainer"),
        "docs/rain.md"
    ));
}

// 483 T44: the pilot's quiz asked of a rewrap (2026-12-12T14-37-41Z, Q19) and no test asserted it - a quotation is compared with
// each whitespace run made one space (`doc.rs`'s `one_spaced`), so a paragraph rewrapped keeps every quotation it holds.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits.
#[test]
fn a_rewrap_of_a_quotation_over_new_lines_passes() {
    // a quoted span's line breaks moved and its paragraph rewrapped: each whitespace run is one space, no quotation changed
    let (_dir, clone) = world("doc-rewrap");
    put(
        &clone.join("docs/why.md"),
        "# why\n\nthe GM said \"keep the moat wide and the\nnorth gate shut\" then\n",
    );
    assert!(filed(
        &edit_of(
            &clone,
            "docs/why.md",
            "said \"keep the moat wide and the\nnorth gate shut\" then",
            "said \"keep the\nmoat wide and the north gate shut\"\nthen"
        ),
        "docs/why.md"
    ));
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits.
#[test]
fn a_quotation_added_by_the_edit_alone_is_refused() {
    // 477 T306: the decision "Adding a quotation passes" let a new, unchecked quotation of the GM be written as a small edit
    let (_dir, clone) = world("doc-add");
    let slipped: Vec<_> = [
        "x \"the GM's new words\"",
        "> the GM's new line",
        "x \u{300c}words\u{300d}",
    ]
    .into_iter()
    .filter(|new| {
        !refused(
            &edit_of(&clone, "docs/x.md", "x", new),
            "BLOCKED: docs/x.md - it adds a quotation",
        )
    })
    .collect();
    assert!(slipped.is_empty(), "{slipped:?}");
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits.
#[test]
fn a_quote_in_code_is_no_quotation_and_a_blockquote_still_is() {
    // 477 T334: a quoted shell command or JSON string in a fenced block - one holding a blank line, or a line opening `>` - or in
    // inline code is code, not the GM's or a source's words, so a wording edit of it, or beside it, is the session's own
    let (_dir, clone) = world("doc-code");
    put(
        &clone.join("docs/how.md"),
        "# how\n\nRun:\n\n```bash\nmake owe NOTE=\"the gap\" WHEN=\"later\"\n\necho \"done\"\n> out.txt\n```\n\n~~~json\n{\"name\": \"x\"}\n~~~\n\nthen `grep \"a\" b` and\n`\"wrapped\"` here\n\n> the GM's own words\n\nthe GM said \"keep it\" then\n",
    );
    let slipped: Vec<_> = [
        ("echo \"done\"", "echo \"finished\""),
        ("> out.txt", "> log.txt"),
        ("{\"name\": \"x\"}", "{\"name\": \"y\"}"),
        ("WHEN=\"later\"", "WHEN=\"soon\" \"extra\""),
        ("`\"wrapped\"` here", "`\"folded\"` here"),
        ("Run:", "Run, in a fence:\n\n```\n\"a\"\n```"),
    ]
    .into_iter()
    .filter(|(old, new)| !filed(&edit_of(&clone, "docs/how.md", old, new), "docs/how.md"))
    .map(|(old, _)| old)
    .collect();
    assert!(slipped.is_empty(), "{slipped:?}");
    // a `>` line and a quoted span outside the code are still quotations
    for (old, new, why) in [
        ("own words", "words", "it changes a quotation"),
        ("keep it", "hold it", "it changes a quotation"),
        ("then `grep", "then \"new\" `grep", "it adds a quotation"),
    ] {
        let got = edit_of(&clone, "docs/how.md", old, new);
        assert!(
            refused(&got, &format!("BLOCKED: docs/how.md - {why}")),
            "{old}: {got:?}"
        );
    }
    // a fence opened around a quotation takes it out of the prose: refused, as a quotation gone
    let fenced = edit_of(&clone, "docs/how.md", "the GM said", "```\nthe GM said");
    assert!(
        refused(&fenced, "BLOCKED: docs/how.md - it changes a quotation"),
        "{fenced:?}"
    );
}
