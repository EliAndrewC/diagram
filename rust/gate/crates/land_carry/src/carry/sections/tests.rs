// A text both sides hold, judged by [`super::chosen`] alone. The three-sided fixtures reach this case only through a whole carry: the
// clone changed a section's words while the builder changed its archive markers alone, and the clone's is kept.

use super::{chosen, merged, rank, split};

const MARK: &str =
    "<!-- plan-archive: T9 to T9 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->\n";

#[test]
fn the_clone_s_words_are_kept_where_the_builder_changed_its_markers_alone() {
    let was = "### T1 (a)\n\nold words\n";
    let ours = "### T1 (a)\n\nnew words\n";
    let theirs = format!("{was}\n{MARK}");
    assert_eq!(
        chosen(was, ours, &theirs, "### T1 (a)").unwrap().as_deref(),
        Some(ours)
    );
}

// A stub as a filing appends it, two headings of one task.
const STUB: &str = "### T44 (<why>)\n\n- fill me\n\n### T44 Approach\n\n1. a goal\n\n";

// A stub repeated in the base and on both sides, as crossed filings leave it, each side appending a section of its own, merges with the
// stub written once; a side that repeats it alone does too.
#[test]
fn a_section_repeated_with_the_same_words_is_merged_as_one() {
    let head = "# Plan\n\n### T1 (a)\n\none\n\n";
    let (ours, theirs) = ("### T45 (b)\n\nours\n\n", "### T46 (c)\n\ntheirs\n");
    let once = format!("{head}{STUB}{ours}{theirs}");
    let base = format!("{head}{}", STUB.repeat(11));
    assert_eq!(
        merged(
            &base,
            &format!("{base}{ours}"),
            &format!("{head}{}{theirs}", STUB.repeat(3)),
        ),
        Ok(once.clone())
    );
    assert_eq!(
        merged(
            head,
            &format!("{head}{STUB}{ours}"),
            &format!("{head}{STUB}{STUB}{theirs}"),
        ),
        Ok(once)
    );
}

#[test]
fn a_repeated_section_s_new_marker_goes_to_the_text_before_it_and_one_held_already_does_not() {
    let two = "### T2 (b)\n\ntwo\n\n";
    // the first copy bare, the second with the marker, the third with the same marker again
    let text = format!("# Plan\n\n{two}### T3 (c)\n\nthree\n\n{two}{MARK}{two}{MARK}");
    let (opening, sections) = split(&text).unwrap();
    assert_eq!(opening, "# Plan\n\n");
    let texts: Vec<&str> = sections.iter().map(|s| s.1.as_str()).collect();
    let three = format!("### T3 (c)\n\nthree\n\n{MARK}");
    assert_eq!(texts, [two, three.as_str()]);
    // a marker the opening holds already
    let text = format!("# Plan\n{MARK}\n{two}{two}{MARK}");
    let ended = format!("{}\n", two.trim_end());
    assert_eq!(split(&text).unwrap().1, [("### T2 (b)".into(), ended)]);
}

#[test]
fn a_heading_over_two_different_texts_is_still_named() {
    let text = format!("{STUB}{}", STUB.replace("a goal", "another goal"));
    assert_eq!(split(&text), Err("### T44 Approach".to_owned()));
}

// Would catch a late note's lettered task whose sections are left out of the order its host's keep.
#[test]
fn a_lettered_task_s_heading_ranks_as_any_task_s() {
    for kind in ["Approach", "part B (a)", "(why)"] {
        let of = |ids: &str| rank(&format!("### {ids} {kind}"));
        assert_eq!(of("S12a"), of("S12"), "{kind}");
        assert_eq!(of("T1a, T2"), of("T1, T2"), "{kind}");
    }
    assert!(rank("### S12a Approach").is_some());
}
