// THE LANDING: the lane's landing moves main to `develop`'s snapshot, main's tree is the snapshot's, and the landing and its push write no
// tick and no ledger row onto main. T01's plan review owes its ledger row, which the hand-in carries in its commit (`hand_in/rows.rs` of
// the hand-in crate).
//
// THE LANDING'S OTHER RECORDS: a hand-in that moves the Makefile and touches an ident carries the make-targets page and the ident's
// `refs.json` in its own commit, and the landing regenerates neither.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{handed, World, DEVELOP, STAGING};

// The make-targets page the push's `make-docs` check compares with the Makefile.
const PAGE: &str = "docs/generated/make-targets.html";
// The ident the hand-in adds, and the `refs.json` `check process-idents` compares.
const REFS: &str = "docs/process/FLOW_RULE/refs.json";
const IDENT: &str = r#"{"label": "CONVENTION", "summary": "the summary", "triggers": [{"kind": "event", "case": "the first case that arises"}], "enforcement": [{"kind": "tool", "what": "make quick"}], "self_assessment": [{"kind": "tool", "what": "make quick"}]}"#;

#[test]
fn the_landing_moves_main_to_the_snapshot_and_writes_nothing_of_its_own() {
    let w = World::new("flow-landing");
    w.review_t01();
    // T01's work moves the Makefile and adds an ident a note of its work names
    put(
        &w.tree,
        "Makefile",
        "flow:   ## [tests] the flow's target\n\techo flow\n",
    );
    // the ident whole, as the hand-in asks of one the work adds
    for (file, text) in [
        ("CLAUDE.md", "the summary\n\nThe rule.\n"),
        ("why.md", "Why.\n"),
        ("ident.json", IDENT),
        (
            "history.md",
            "## A choice (2026-12-08, 900 T01)\n\n- **Taken**: the choice.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - its counts.\n",
        ),
        (
            "measurements/results/2026-12-09T08-13-54Z/counts.tsv",
            "blocked\t3\n",
        ),
    ] {
        put(&w.tree, &format!("docs/process/FLOW_RULE/{file}"), text);
    }
    put(&w.tree, "notes/rule.md", "the work under FLOW_RULE\n");
    handed(&w.hand_in_guarded("the flow's target added to the Makefile"));
    // the hand-in's one commit carries both records
    let hand_in = w.tip(STAGING);
    let carried = w.changed(&hand_in);
    for record in [PAGE, REFS] {
        assert!(
            carried.contains(&record.to_owned()),
            "{record}: {carried:?}"
        );
    }
    let refs = git(&w.root, &["show", &format!("{hand_in}:{REFS}")]);
    assert!(refs.contains("\"notes/rule.md\""), "{refs}");
    assert!(w.promote());
    let snapshot = w.tip(DEVELOP);
    let said = w.land();
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let main = w.tip("origin/main");
    // main moved to the snapshot: it holds it
    git(&w.root, &["merge-base", "--is-ancestor", &snapshot, &main]);
    // and no commit of the landing's own changes a tracked file: no tick, no ledger row, no make-targets page, no refs.json
    let own = git(&w.root, &["diff", "--name-only", &snapshot, &main]);
    assert_eq!(own, "", "the landing's own change on main");
    let commits = git(
        &w.root,
        &["log", "--format=%s", &format!("{snapshot}..{main}")],
    );
    assert!(!commits.contains("regenerated"), "{commits}");
}
