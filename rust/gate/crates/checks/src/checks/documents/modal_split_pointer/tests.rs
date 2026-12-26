use super::missing;

#[test]
fn an_m14_without_the_pointer_clause_is_named_with_its_fix() {
    let old = "**M14. References are exactly what the write-up covers.** The question the modal draws on most is listed first.\n\n**M15.";
    let research = format!("**REFERENCES** (M14). A statement resting on an unlisted page is a finding (add it).\n\n{old}");
    let bad = missing(&[
        ("map-data/interactive/modals/references.md", old.to_owned()),
        (".claude/agents/modal-research.md", research),
    ]);
    assert_eq!(bad.len(), 3, "{bad:?}");
    assert!(bad.iter().all(|b| b.contains("class=\"moved\"")));
}

// A D5, and `modal-depiction`'s LINKS contract, without the split's clause are named; with it, clean.
#[test]
fn a_d5_or_links_without_the_split_clause_is_named() {
    let d5 = "**D5. The drawing pages, linked.** The tab ends with the pages.\n\n";
    let links = "**LINKS** (D5, D6). The links are exactly the drawing pages.\n\n";
    let bad = missing(&[(".claude/agents/modal-depiction.md", format!("{d5}{links}"))]);
    assert_eq!(bad.len(), 2, "{bad:?}");
    assert!(bad[0].contains("its D5 does not say"));
    assert!(bad[1].contains("its LINKS contract does not say"));
    let clause = " A split adds its <a class=\"moved\"> target.\n\n";
    let good = format!(
        "{}{}",
        d5.replace(".\n\n", clause),
        links.replace(".\n\n", clause)
    );
    assert_eq!(
        missing(&[(".claude/agents/modal-depiction.md", good)]),
        Vec::<String>::new()
    );
}
