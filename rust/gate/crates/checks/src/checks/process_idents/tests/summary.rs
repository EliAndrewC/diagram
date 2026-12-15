//! The summary (feature 483 T02; spec US2 scenarios 2 and 5, FR-006, SC-004; plan D5 as amended by 485 T54): ident.json's
//! `summary` one line, not empty, at most 120 characters and holding no `-->`; a new-layout CLAUDE.md opening with it; a citation
//! bare, `PROCESS: <IDENT>[.<rule>]`, one carrying its summary copied refused with the bare line and `make process-cite`; an ident
//! with none passing as today.

use super::super::DIR;
use super::layouts::{new_ident, new_json};
use super::{cite, ident, refused, refused_for, run, with, GOOD};
use crate::checks::tests::{put, repo};

/// The test summary.
const SAYS: &str = "builders wait four minutes";

fn summed() -> String {
    with("summary", &format!("\"{SAYS}\""))
}

#[test]
fn a_summary_is_one_short_line_of_words_without_an_html_close() {
    let wants = "one line of about 80 characters, at most 120, holding no -->";
    refused_for(
        &with("summary", "3"),
        &format!("SOME_RULE's summary is not a string - {wants}"),
    );
    refused_for(
        &with("summary", "\"  \""),
        &format!("SOME_RULE's summary is empty - {wants}"),
    );
    refused_for(
        &with("summary", "\"a\\nb\""),
        &format!("SOME_RULE's summary spans more than one line - {wants}"),
    );
    let long = "w".repeat(121);
    refused_for(
        &with("summary", &format!("\"{long}\"")),
        &format!("SOME_RULE's summary is 121 characters, over 120 - {wants}"),
    );
    refused_for(
        &with("summary", "\"a --> b\""),
        &format!("SOME_RULE's summary holds --> - {wants}"),
    );
    let root = repo("pi-sum-120");
    ident(
        &root,
        "SOME_RULE",
        &with("summary", &format!("\"{}\"", "w".repeat(120))),
    );
    assert_eq!(run(&root, &[]).code, 0);
}

/// 485 T54 (the GM 2026-12-15: "Do we really need the whole thing? As opposed to just <!-- PROCESS: NO_POLLING.busy_waits -->?"):
/// a citation is bare; one carrying its ident's summary word for word is refused with the bare line, while a bare line, a line of
/// several idents and words that are not the summary (a reason) pass.
#[test]
fn a_citation_is_bare_and_one_carrying_its_summary_is_refused() {
    let root = repo("pi-sum-cites");
    ident(&root, "SOME_RULE", &summed());
    ident(&root, "OTHER_RULE", GOOD);
    put(
        &root,
        "rust/gate/src/a.rs",
        &[
            cite("//!", &format!("`SOME_RULE` - {SAYS}")),
            cite("//", &format!("SOME_RULE -  {SAYS} ")),
            cite("//", "SOME_RULE"),
            cite("///", "SOME_RULE - builders wait five minutes"),
            cite("//", "OTHER_RULE, `SOME_RULE`"),
        ]
        .concat(),
    );
    put(
        &root,
        "scripts/a.sh",
        &cite("#", &format!("SOME_RULE - {SAYS}")),
    );
    let p = "PROCESS";
    put(
        &root,
        "docs/a.md",
        &format!("<!-- {p}: SOME_RULE --> and <!-- {p}: SOME_RULE.a_rule - {SAYS} -->\n"),
    );
    let out = run(&root, &[]);
    let tail = "- or run make process-cite, which strips every copy";
    refused(&out, &format!("rust/gate/src/a.rs:1 cites SOME_RULE with its summary copied - a citation is bare (485 T54): //! {p}: SOME_RULE {tail}"));
    refused(&out, &format!("rust/gate/src/a.rs:2 cites SOME_RULE with its summary copied - a citation is bare (485 T54): // {p}: SOME_RULE {tail}"));
    refused(&out, &format!("scripts/a.sh:1 cites SOME_RULE with its summary copied - a citation is bare (485 T54): # {p}: SOME_RULE {tail}"));
    refused(&out, &format!("docs/a.md:1 cites SOME_RULE with its summary copied - a citation is bare (485 T54): <!-- {p}: SOME_RULE.a_rule --> {tail}"));
    for line in ["a.rs:3 ", "a.rs:4 ", "a.rs:5 "] {
        assert!(!out.stderr.contains(line), "{}", out.stderr);
    }
}

#[test]
fn an_ident_with_no_summary_passes_its_citations_as_today() {
    let root = repo("pi-sum-none");
    ident(&root, "SOME_RULE", GOOD);
    ident(&root, "OTHER_RULE", GOOD);
    put(
        &root,
        "rust/gate/src/a.rs",
        &[
            cite("//", "SOME_RULE, OTHER_RULE"),
            cite("//", "SOME_RULE - any words"),
        ]
        .concat(),
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

#[test]
fn a_new_layout_card_opens_with_the_summary() {
    let root = repo("pi-sum-card");
    new_ident(&root, "NEW_RULE");
    let mut v: serde_json::Value = serde_json::from_str(&new_json()).unwrap();
    v["summary"] = serde_json::json!(SAYS);
    put(&root, &format!("{DIR}/NEW_RULE/ident.json"), &v.to_string());
    let says = format!("{DIR}/NEW_RULE/CLAUDE.md's first line is not its summary alone - open it with the summary as a plain line, no # and no ident: {SAYS}");
    refused(&run(&root, &[]), &says);
    // the 2026-12-08 form, the ident before the summary, is refused too (483 plan D5 as amended 2026-12-09)
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        &format!("# NEW_RULE - {SAYS}\n\nThe rule.\n"),
    );
    refused(&run(&root, &[]), &says);
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        &format!("{SAYS}\n\nThe rule.\n"),
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    // an old-layout ident's summary asks nothing of a card it has none of
    let old = repo("pi-sum-old");
    ident(&old, "SOME_RULE", &summed());
    assert_eq!(run(&old, &[]).code, 0);
}

/// A new-layout ident's card asked of a directory with no CLAUDE.md to read refuses nothing: its file's absence is the layout's
/// refusal, said once there.
#[test]
fn a_card_with_no_claude_md_to_read_is_not_asked() {
    let root = repo("pi-summary-no-card");
    let mut problems = Vec::new();
    super::super::summary::card("SOME_RULE", &root.join("nowhere"), SAYS, &mut problems);
    assert_eq!(problems, Vec::<String>::new());
}
