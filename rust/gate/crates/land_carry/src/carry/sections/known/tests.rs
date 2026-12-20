// 499 T06: the base a plan's sections are read against - each section a side's where its words alone are known, git's base where
// both sides' are and differ or neither's is, and git's base handed back untouched where nothing moves.

use super::based;

// A virtual base: the bases' conflict on the tail of T2 and in T3.
const VIRTUAL: &str = "# Plan\n\n### T1 (a)\n\none\n\n### T2 (b)\n\ntwo\n<<<<<<< Temporary merge branch 1\n### T3 (c)\n\nthree\n=======\n### T3 (c)\n\nthree, other\n>>>>>>> Temporary merge branch 2\n";

#[test]
fn a_section_a_side_holds_as_a_real_base_did_is_that_side_s_in_the_base() {
    let real = ["# Plan\n\n### T1 (a)\n\none\n\n### T2 (b)\n\ntwo\n".to_owned()];
    // ours as the real base; theirs dropped T2 and rewrote T1
    let ours = "# Plan\n\n### T1 (a)\n\none\n\n### T2 (b)\n\ntwo";
    let theirs = "# Plan\n\n### T1 (a)\n\none, rewritten\n";
    let got = based(VIRTUAL, &real, &[], ours, theirs);
    // T1 and T2 ours (known), T3 git's first copy (neither side holds it)
    assert_eq!(
        got,
        "# Plan\n\n### T1 (a)\n\none\n\n### T2 (b)\n\ntwo\n### T3 (c)\n\nthree\n=======\n"
    );
}

#[test]
fn a_section_only_theirs_holds_as_a_copy_is_theirs_and_two_known_words_that_differ_keep_git_s() {
    let base = "# Plan\n\n### T1 (a)\n\none\n";
    let copies = [
        "# part\n\n### T2 (b)\n\ntwo\n".to_owned(),
        "# part\n\n### T1 (a)\n\none, ours\n\n### T1 (a)\n\none, theirs\n".to_owned(),
    ];
    let ours = "# Plan\n\n### T1 (a)\n\none, ours\n";
    let theirs = "# Plan\n\n### T1 (a)\n\none, theirs\n\n### T2 (b)\n\ntwo\n";
    assert_eq!(
        based(base, &[], &copies, ours, theirs),
        "# Plan\n\n### T1 (a)\n\none\n### T2 (b)\n\ntwo\n"
    );
}

#[test]
fn a_base_nothing_moves_is_handed_back_untouched() {
    let base = "# Plan\n\n### T1 (a)\n\none\n\n### T1 (a)\n\nagain\n";
    let ours = "# Plan\n\n### T1 (a)\n\none, ours\n";
    assert_eq!(based(base, &[], &[], ours, ours), base);
    // a real base's opening the theirs side holds: its opening taken
    let real = ["# Plan, old\n\n".to_owned()];
    let theirs = "# Plan, old\n\n### T1 (a)\n\none\n";
    assert_eq!(
        based(base, &real, &[], ours, theirs),
        "# Plan, old\n\n### T1 (a)\n\none\n\n"
    );
}

// A section only one side added, whose words no real base or copy holds, has no base text: it is left out of the base.
#[test]
fn a_section_one_side_added_unknown_has_no_base_text() {
    let base = "# Plan\n\n### T1 (a)\n\none\n";
    let real = ["# Plan\n\n### T1 (a)\n\none, ours\n".to_owned()];
    let ours = "# Plan\n\n### T1 (a)\n\none, ours\n";
    let theirs = "# Plan\n\n### T1 (a)\n\none\n\n### T2 (b)\n\ntwo\n";
    assert_eq!(
        based(base, &real, &[], ours, theirs),
        "# Plan\n\n### T1 (a)\n\none, ours\n"
    );
}
