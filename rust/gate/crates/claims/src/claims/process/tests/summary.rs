//! A citation's summary and its place on its line (feature 483 T02; spec US2, FR-007, FR-008; plan D5, D6): the words after its
//! names, a leading ` - ` dropped and trimmed, none where the line ends at the names; for HTML the words before `-->`; and the comment
//! marker, the words' and the names' spans the rewrite (`check process-idents --cite`) edits by.

use super::P;
use crate::claims::process::cite::{of, Citation};

fn one(path: &str, text: &str) -> Citation {
    let mut got = of(path, text);
    assert_eq!(got.len(), 1, "{text}");
    got.remove(0)
}

#[test]
fn the_words_after_a_dash_are_the_summary() {
    let c = one(
        "rust/gate/src/a.rs",
        &format!("//! {P} SOME_RULE - builders wait four minutes  \n"),
    );
    assert_eq!(c.names, ["SOME_RULE"]);
    assert_eq!(c.summary.as_deref(), Some("builders wait four minutes"));
    assert_eq!(c.place.marker, "//!");
}

#[test]
fn a_line_ending_at_its_names_has_no_summary() {
    let c = one(
        "rust/gate/src/a.rs",
        &format!("    // {P} `SOME_RULE`, OTHER_RULE\n"),
    );
    assert_eq!(c.names, ["SOME_RULE", "OTHER_RULE"]);
    assert_eq!(c.summary, None);
    assert_eq!(c.place.marker, "//");
}

#[test]
fn other_words_after_the_names_are_its_summary_as_found() {
    let c = one(
        "scripts/a.sh",
        &format!("## {P} SOME_RULE (see the plan)\n"),
    );
    assert_eq!(c.summary.as_deref(), Some("(see the plan)"));
    assert_eq!(c.place.marker, "##");
}

#[test]
fn an_html_summary_ends_before_its_close() {
    let c = one(
        "docs/a.md",
        &format!("Text <!-- {P} SOME_RULE - the rule -->, more\n"),
    );
    assert_eq!(c.summary.as_deref(), Some("the rule"));
    assert_eq!(c.place.marker, "<!--");
}

#[test]
fn the_spans_name_the_words_and_the_list_on_the_line() {
    let line = format!("x // {P} `SOME_RULE`, OTHER_RULE - why");
    let c = one("rust/gate/src/a.rs", &format!("{line}\n"));
    assert_eq!(
        &line[c.place.marker_at..c.place.words.start],
        format!("// {P}")
    );
    assert_eq!(
        &line[c.place.words.clone()],
        " `SOME_RULE`, OTHER_RULE - why"
    );
    assert_eq!(&line[c.place.list.clone()], "`SOME_RULE`, OTHER_RULE");
    let html = format!("<!-- {P} SOME_RULE -->");
    let h = one("docs/a.md", &html);
    assert_eq!(&html[h.place.words.end..], "-->");
}

/// A citation of one of its decision's rules, `<IDENT>.<rule>` (483 T11; spec US6 scenario 6, FR-022; plan D11): the decision is
/// cited, the rule kept as written, and the summary follows the rule, bare or backticked.
#[test]
fn a_rule_s_citation_cites_its_decision_and_keeps_the_rule() {
    for (written, rule) in [
        ("SOME_RULE.held_writes", "SOME_RULE.held_writes"),
        ("`SOME_RULE.held_writes`", "SOME_RULE.held_writes"),
    ] {
        let line = format!("// {P} {written} - the rule");
        let c = one("rust/gate/src/a.rs", &format!("{line}\n"));
        assert_eq!(c.names, ["SOME_RULE"]);
        assert_eq!(c.rules, [rule]);
        assert_eq!(c.summary.as_deref(), Some("the rule"));
        assert_eq!(&line[c.place.list.clone()], written);
    }
    let c = one(
        "rust/gate/src/a.rs",
        &format!("// {P} SOME_RULE, OTHER_RULE.a_rule\n"),
    );
    assert_eq!(c.names, ["SOME_RULE", "OTHER_RULE"]);
    assert_eq!(c.rules, ["OTHER_RULE.a_rule"]);
    assert_eq!(c.summary, None);
}
