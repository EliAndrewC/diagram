// The archived section's rule on texts: which side's words go where, and the part's copy taken over.

use super::super::{merged, merged_with, Carried, Whose};
use super::into_part;

const MARK: &str = "<!-- plan-archive: archived 2026-12-13 -->\n";

fn carried(head: &str, was: Option<&str>, open: &str) -> Carried {
    Carried {
        head: head.to_owned(),
        was: was.map(str::to_owned),
        open: open.to_owned(),
    }
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.archived_section_wins.
#[test]
fn the_open_sides_words_go_into_the_part_its_tail_kept() {
    let part = format!("# part\n\n{MARK}### T2 (b)\n\nfilled\n\n{MARK}### T4 (d)\n\nfour\n");
    // the part's copy the base's: the open side's words, the marker before the next section kept
    assert_eq!(
        into_part(
            &part,
            &carried(
                "### T2 (b)",
                Some("### T2 (b)\n\nfilled\n"),
                "### T2 (b)\n\nmore\n"
            )
        ),
        Ok(Some(part.replace("filled", "more")))
    );
    // the same words, the open side's own marker aside: nothing; a heading the part lacks: nothing
    let same = format!("### T2 (b)\n\nfilled\n{MARK}");
    assert_eq!(
        into_part(&part, &carried("### T2 (b)", None, &same)),
        Ok(None)
    );
    assert_eq!(
        into_part(&part, &carried("### T9 (z)", None, "x\n")),
        Ok(None)
    );
    // both changed against the base, apart: merged by words
    let part = format!("# part\n\n{MARK}### T2 (b)\n\none two three\n");
    let open = carried(
        "### T2 (b)",
        Some("### T2 (b)\n\nzero two three\n"),
        "### T2 (b)\n\nzero two four\n",
    );
    assert_eq!(
        into_part(&part, &open),
        Ok(Some(part.replace("three", "four")))
    );
    // both changed the same words, or no base: the open side's
    let open = carried(
        "### T2 (b)",
        Some("### T2 (b)\n\nzero two three\n"),
        "### T2 (b)\n\nnine two three\n",
    );
    assert_eq!(
        into_part(&part, &open),
        Ok(Some(part.replace("one", "nine")))
    );
    let open = carried("### T2 (b)", None, "### T2 (b)\n\nnew\n");
    assert_eq!(
        into_part(&part, &open),
        Ok(Some(part.replace("one two three", "new")))
    );
    // a part holding a heading over two texts
    let twice = format!("{part}### T2 (b)\n");
    assert_eq!(
        into_part(&twice, &open),
        Err(
            "an archive part holds the heading `### T2 (b)` twice, over different texts".to_owned()
        )
    );
    // the same section repeated is one: the open words go into it, written once
    let same = format!("{part}\n### T2 (b)\n\none two three\n");
    assert_eq!(
        into_part(&same, &open),
        Ok(Some(part.replace("one two three", "new")))
    );
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.archived_section_wins.
#[test]
fn a_section_one_side_archived_leaves_the_plan_the_open_words_handed_back() {
    let base = "# Plan\n\n### T1 (a)\n\none\n\n### T2 (b)\n\ntwo\n";
    let edited = base.replace("two", "two, edited");
    let gone = "# Plan\n\n### T1 (a)\n\none\n\n";
    let mark = format!("{gone}{MARK}");
    // the clone archived T2 (its marker on T1's tail), the builder edited it
    let mut asked = Vec::new();
    let mut by_clone = |whose: Whose, head: &str| {
        asked.push((whose, head.to_owned()));
        Ok(whose == Whose::Clone)
    };
    assert_eq!(
        merged_with(base, &mark, &edited, &mut by_clone),
        Ok((
            mark.clone(),
            vec![carried(
                "### T2 (b)",
                Some("### T2 (b)\n\ntwo\n"),
                "### T2 (b)\n\ntwo, edited\n"
            )]
        ))
    );
    assert_eq!(asked, [(Whose::Clone, "### T2 (b)".to_owned())]);
    // the builder archived T2, the clone edited it and wrote a marker into it: the marker goes to the text before it
    let ours = format!("{edited}{MARK}");
    let (text, owed) = merged_with(base, &ours, gone, &mut |w, _| Ok(w == Whose::Builder)).unwrap();
    assert_eq!(text, mark);
    assert_eq!(owed[0].open, format!("### T2 (b)\n\ntwo, edited\n{MARK}"));
    // a section only one side added, the other's archive holding it: archived too
    let added = format!("{base}### T3 (c)\n\nthree\n");
    let (text, owed) =
        merged_with(base, &added, base, &mut |w, _| Ok(w == Whose::Builder)).unwrap();
    assert_eq!((text.as_str(), owed.len()), (base, 1));
    let (text, owed) = merged_with(base, base, &added, &mut |w, _| Ok(w == Whose::Clone)).unwrap();
    assert_eq!((text.as_str(), owed.len()), (base, 1));
    // no side archived it: the merge stops, and a failing ask is said
    assert_eq!(
        merged(base, gone, &edited),
        Err("the builder changed the section `### T2 (b)`, which the clone removed".to_owned())
    );
    assert_eq!(
        merged_with(base, &edited, gone, &mut |_, _| Err("no git".to_owned())),
        Err("no git".to_owned())
    );
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.archived_section_wins.
#[test]
fn the_tree_route_carries_into_the_part_and_says_a_failing_grep_or_a_missing_part() {
    use karo_gate_core::ci::fixtures::{git, put};
    let (_dir, root) = crate::held::repo("sections-archived");
    let before = git(&root, &["rev-parse", "HEAD"]);
    let part = "specs/open/features/451-x/archive/plan-done/001-T2-T2.md";
    put(&root, part, &format!("# part\n\n{MARK}### T2 (b)\n\ntwo\n"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "T2 archived"]);
    let plan = "specs/open/features/451-x/plan.md";
    let base = "# Plan\n\n### T1 (a)\n\none\n\n### T2 (b)\n\ntwo\n";
    let gone = "# Plan\n\n### T1 (a)\n\none\n\n";
    let edited = base.replace("two", "two, edited");
    let sides = [base, gone, edited.as_str()];
    // the clone (HEAD) archived T2, the commit did not: carried into the part, staged
    assert_eq!(
        super::by_section(&root, plan, "HEAD", &before, sides),
        Ok(gone.to_owned())
    );
    let now = std::fs::read_to_string(root.join(part)).unwrap();
    assert!(now.ends_with("### T2 (b)\n\ntwo, edited\n"), "{now}");
    assert_eq!(git(&root, &["diff", "--cached", "--name-only"]), part);
    // a rev git cannot read, and a part the tree lacks: said
    let bad = super::by_section(&root, plan, "HEAD", "nowhere", sides).unwrap_err();
    let said = bad.starts_with("git grep in nowhere's archive failed:");
    assert!(said, "{bad}");
    std::fs::remove_file(root.join(part)).unwrap();
    assert_eq!(
        super::by_section(&root, plan, "HEAD", &before, sides),
        Err(
            "the section `### T2 (b)` is archived, but no archive part in the tree holds it"
                .to_owned()
        )
    );
}

// The commits' route: the side whose commit archived the section is asked of the two commits, and the plan is handed back with the section
// for the caller to carry, nothing written here.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.archived_section_wins.
#[test]
fn the_commits_route_hands_back_the_carried_section_and_writes_nothing() {
    use karo_gate_core::ci::fixtures::{git, put};
    let (_dir, root) = crate::held::repo("sections-archived-commits");
    let before = git(&root, &["rev-parse", "HEAD"]);
    let part = "specs/open/features/451-x/archive/plan-done/001-T2-T2.md";
    put(&root, part, &format!("# part\n\n{MARK}### T2 (b)\n\ntwo\n"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "T2 archived"]);
    let base = "# Plan\n\n### T1 (a)\n\none\n\n### T2 (b)\n\ntwo\n";
    let gone = "# Plan\n\n### T1 (a)\n\none\n\n";
    let edited = base.replace("two", "two, edited");
    let (text, carried_back) = super::of_commits(
        &root,
        "specs/open/features/451-x/plan.md",
        "HEAD",
        &before,
        [base, gone, &edited],
    )
    .unwrap();
    assert_eq!(text, gone);
    assert_eq!(
        carried_back,
        [carried(
            "### T2 (b)",
            Some("### T2 (b)\n\ntwo\n"),
            "### T2 (b)\n\ntwo, edited\n"
        )]
    );
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

// The tree route: two sections carried into one part, the second read from the first's change; one the part already says left; and an
// archive file holding the heading only as a longer heading's start passed over for the part that holds it.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.archived_section_wins.
#[test]
fn the_tree_route_carries_two_sections_into_one_part_and_passes_a_longer_heading_over() {
    use karo_gate_core::ci::fixtures::{git, put};
    let (_dir, root) = crate::held::repo("sections-in-tree");
    let part = "specs/open/features/451-x/archive/plan-done/001-T2-T3.md";
    let later = "specs/open/features/451-x/archive/plan-done/002-T9-T9.md";
    let text = format!("# part\n\n{MARK}### T2 (b)\n\ntwo\n\n{MARK}### T3 (c)\n\nthree\n");
    put(&root, part, &text);
    put(
        &root,
        later,
        &format!("# part\n\n{MARK}### T2 (b) longer\n\nnine\n"),
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "T2 and T3 archived"]);
    let of = git(&root, &["rev-parse", "HEAD"]);
    let carry = [
        carried("### T2 (b)", None, "### T2 (b)\n\ntwo, edited\n"),
        carried("### T3 (c)", None, "### T3 (c)\n\nthree\n"),
        carried(
            "### T3 (c)",
            Some("### T3 (c)\n\nthree\n"),
            "### T3 (c)\n\nthree, edited\n",
        ),
    ];
    let changed = super::in_tree(&root, &of, "specs/open/features/451-x/plan.md", &carry).unwrap();
    let want = text
        .replace("two\n", "two, edited\n")
        .replace("three\n", "three, edited\n");
    assert_eq!(changed, [("100644".to_owned(), part.to_owned(), want)]);
}
