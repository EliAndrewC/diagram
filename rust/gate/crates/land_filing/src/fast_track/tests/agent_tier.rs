// What `make agent-model` files goes onto `develop` at once, any other word of an agent's file with the promotion.

use std::path::Path;

use karo_gate_core::ci::fixtures::git;

use super::super::agent_tier::TABLE;
use super::super::{documents_alone, promote, Track, Unmoved};
use super::{on, tiers, track, DEVELOP, STAGING};

const A: &str = ".claude/agents/a.md";

// Agent `a`'s file on `effort`, and the table's row of it, beside the rows of others.
fn file(effort: &str, words: &str) -> String {
    format!("---\nname: a\nmodel: opus\neffort: {effort}\nomitClaudeMd: true\n---\n\n{words}\n")
}

fn table(effort: &str) -> String {
    let row = |name: &str, effort: &str| {
        format!("  \"{name}\": {{\"model\":\"opus\",\"effort\":\"{effort}\",\"why\":\"on {effort}\",\"tried\":\"no\",\"when\":\"\",\"where\":\"\"}}")
    };
    format!("{{\n{}\n}}\n", row("a", effort))
}

// `staging` and `develop` with the agent on high effort: where they stand.
fn world(root: &Path) -> String {
    let start = on(
        root,
        STAGING,
        &[(A, &file("high", "Judge it.")), (TABLE, &table("high"))],
    );
    for r in [STAGING, DEVELOP] {
        git(root, &["update-ref", r, &start]);
    }
    start
}

// `staging` holds a hand-in's new words of the same file, which stay there. Would catch those words going with the tier.
// Asserts FILING_STRAIGHT_TO_DEVELOP.agent_tier_laid_at_once, FILING_STRAIGHT_TO_DEVELOP.own_change_alone.
#[test]
fn a_tier_goes_at_once_without_the_words_staging_is_ahead_by() {
    let (_d, root) = tiers("fast-track-tier");
    let start = world(&root);
    let tip = on(&root, &start, &[(A, &file("high", "Judge it well."))]);
    let set = [(A, file("low", "Judge it well.")), (TABLE, table("low"))];
    let said = track(&root, &tip, &set.each_ref().map(|(p, t)| (*p, t.as_str())));
    assert!(
        matches!(&said, Track::Moved { held, .. } if held.is_empty()),
        "{said:?}"
    );
    let there = |rev: &str, p: &str| git(&root, &["show", &format!("{rev}:{p}")]);
    assert_eq!(there(DEVELOP, A), file("low", "Judge it.").trim_end());
    assert_eq!(there(DEVELOP, TABLE), table("low").trim_end());
    assert_eq!(there(STAGING, A), file("low", "Judge it well.").trim_end());
    assert!(documents_alone(&root, &start, DEVELOP).unwrap());
}

// Each change of an agent that is more than its tier, and a tier that its row does not say: `develop` stays. Would catch an agent's
// instructions on `develop` with no check run, and a row and a file apart there, which the scan of `make static` refuses.
// Asserts FILING_STRAIGHT_TO_DEVELOP.agent_tier_laid_at_once.
#[test]
fn any_other_word_of_an_agent_or_a_tier_its_row_lacks_waits() {
    let (_d, root) = tiers("fast-track-tier-waits");
    let start = world(&root);
    let (low, words) = (file("low", "Judge it."), file("low", "Judge it well."));
    let renamed = low.replace("name: a", "name: b");
    let carries = |p: &str| format!("it carries {p}, and only files under specs/");
    for (path, text, want) in [
        (A, words.as_str(), carries(A)),
        (A, &renamed, carries(A)),
        (A, "no frontmatter\n", carries(A)),
        (".claude/agents/b.md", &low, carries(".claude/agents/b.md")),
        (
            ".claude/agents/x/b.md",
            &low,
            carries(".claude/agents/x/b.md"),
        ),
        (
            A,
            &low,
            "a: its file says (opus, low), its row in".to_owned(),
        ),
    ] {
        let said = track(&root, &start, &[(path, text)]).said();
        assert!(said.contains(&want), "{path}: {said}");
        assert_eq!(git(&root, &["rev-parse", DEVELOP]), start);
    }
}

// A tier set while a snapshot runs costs it nothing; other words of the agent on `develop` do.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_green_snapshot_is_promoted_over_a_tier_set_meanwhile() {
    let (_d, root) = tiers("fast-track-tier-green");
    let start = world(&root);
    let green = on(
        &root,
        &start,
        &[
            ("rust/x.rs", "fn x() {}\n"),
            (A, &file("high", "Judge it well.")),
        ],
    );
    let set = [(A, file("low", "Judge it well.")), (TABLE, table("low"))];
    let said = track(
        &root,
        &green,
        &set.each_ref().map(|(p, t)| (*p, t.as_str())),
    );
    assert!(matches!(said, Track::Moved { .. }), "{said:?}");
    let now = git(&root, &["rev-parse", DEVELOP]);
    let to = promote(&root, &green, &start, &now).unwrap().unwrap();
    assert_eq!(
        git(&root, &["show", &format!("{to}:{A}")]),
        set[0].1.trim_end()
    );
    let other = on(&root, &start, &[(A, &file("high", "Other words."))]);
    git(&root, &["update-ref", DEVELOP, &other]);
    let said = promote(&root, &green, &start, &other).unwrap();
    assert_eq!(said, Err(Unmoved::Moved(other)));
}
