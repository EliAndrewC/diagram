//! A hand-in's Decisions list (461 T171): asked past the builder's review tier, never at `builder` or of a fix-up.

use std::path::Path;

use l7r_shared::tempdir::TempDir;

use super::{listed, refusal, Asked};

/// A tree its own registry names the coordinator's (476 T33: the develop branch layout, whose coordinator's tree holds the switch
/// record), the record holding `tier` if any.
fn tree(tier: Option<&str>) -> TempDir {
    let t = TempDir::new("hand-in-decisions");
    std::fs::create_dir_all(t.path().join(".git")).unwrap();
    super::super::super::tests::layout::coordinator(t.path());
    if let Some(tier) = tier {
        std::fs::create_dir_all(t.path().join("docs/settings")).unwrap();
        let record = serde_json::json!({"review-tier": {"state": tier}});
        std::fs::write(
            t.path().join(l7r_shared::switches::FILE),
            record.to_string(),
        )
        .unwrap();
    }
    t
}

fn asked<'a>(tree: &'a Path, message: &'a str, kind: &'a str) -> Asked<'a> {
    Asked {
        tree,
        base: "HEAD",
        feature: "461",
        tasks: &[],
        note: "461 T171: the knob",
        message,
        kind,
        staged: false,
    }
}

const LISTED: &str =
    "461 T171: the knob\n\nDecisions:\n- the default develop-to-main: the GM's words\n";

#[test]
fn a_list_is_a_decisions_line_and_an_item_or_words_on_its_own_line() {
    assert!(listed(LISTED));
    assert!(listed("s\n\nDecisions:\n\n* one: why\n"));
    assert!(listed(
        "s\n\nDecisions: none - the task line dictated each\n"
    ));
    assert!(!listed("s\n\nDecisions:\n"));
    assert!(!listed("s\n\nDecisions:\nprose, no item\n"));
    assert!(!listed("461 T171: the knob\n"));
}

#[test]
fn past_the_builder_s_tier_a_hand_in_with_no_list_is_refused_and_one_with_it_accepted() {
    for tier in [None, Some("develop-to-main"), Some("staged-to-develop")] {
        let t = tree(tier);
        assert_eq!(refusal(&asked(t.path(), LISTED, "fix")), None);
        let why = refusal(&asked(t.path(), "461 T171: the knob\n", "fix")).unwrap();
        let word = tier.unwrap_or("develop-to-main");
        assert!(why.starts_with(&format!("review-tier is {word} (make tiers): the commit's message carries no Decisions: list")), "{why}");
        let printf = why.contains("MSG=\"$(printf '461 T171: the knob\\n\\nDecisions:\\n- ");
        assert!(printf, "{why}");
        // a fix-up's commit is the batch's: no list asked
        assert_eq!(refusal(&asked(t.path(), "f\n", "fixup")), None);
    }
    // at the builder's tier the plan section is owed instead: no list asked
    let t = tree(Some("builder"));
    assert_eq!(
        refusal(&asked(t.path(), "461 T171: the knob\n", "fix")),
        None
    );
}
