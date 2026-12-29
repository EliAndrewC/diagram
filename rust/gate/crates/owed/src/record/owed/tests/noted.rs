// A listed note, echoed with its unit and kept in the feature's `noted.jsonl`.

use super::super::answers::file_outside_with;

// Two notes a check lists without a wrong outcome - impl-drift's under `NOTED, NOT FILED`, modal-research's as prose under OUTSIDE THE
// CHANGE - are filed as nothing, so the recording command echoes and keeps them, or they would be lost. The lines are two real
// replies' own, verbatim, each in the frame it came in.
// Asserts DEFECT_IS_WRONG_OUTCOME.outside_note_filed.
#[test]
fn a_listed_note_is_echoed_with_its_unit_and_kept() {
    let root = crate::checks::scratch("owed-noted");
    let own = karo_text::env::Rooted::with(&root, &[]);
    let impl_5 = "VERDICT rust/phases/src/field/build.rs::build#the hem's line IN-STEP - `hem_in` gets wild-middle\n\nNOTED, NOT FILED\n- rust/phases/src/field/build.rs | build | where the middle is cleared and the winter crop is pinned bare (not barley), only the one hem band is drawn, while the page says \"a bare winter paddy is drawn only where the fan's dry ground can grow the hamlet's whole grain need\". The bundle shows no spec that sets this pin, so no map is shown to have this problem.\n";
    let got = file_outside_with(
        &own,
        "impl-drift",
        impl_5,
        "rust/phases/src/field/build.rs::build#the hem's line",
    )
    .unwrap();
    let said = got.said("claims-checked");
    assert!(got.filed.is_empty(), "{said}");
    assert!(
        said.starts_with("claims-checked: listed, not filed - rust/phases/src/field/build.rs | build | where the middle is cleared")
            && said.contains("kept in specs/_unfiled/noted.jsonl (451 T229)"),
        "{said}"
    );
    let research = "   >>>\n\nOUTSIDE THE CHANGE\nThe Depiction tab says the plan draws the quarters \"never a square block\". The Sakai block bears on that, but the Depiction tab is for `modal-depiction` to judge, not this check.\n\n---\n\nBundles judged:\n- /tmp/karo-check/p7c-modal-research/01-sheet-barracks/MANIFEST.md\n";
    let said = file_outside_with(
        &own,
        "modal-research",
        research,
        "modal-research:sheet/retainers--quarters",
    )
    .unwrap()
    .said("record-checked");
    assert_eq!(said.lines().count(), 2, "{said}");
    assert!(said.starts_with("record-checked: listed, not filed - modal-research:sheet/retainers--quarters | The Depiction tab says"), "{said}");
    // a note under NOTED is never filed, even naming an effect; one after a closing paragraph is no note; a row beside them still files
    let mixed = "## OUTSIDE THE CHANGE\n- a.rs | f | the door is drawn on the wrong wall | effect: sheet - a door on the wrong wall\n\n- b.rs | g | a wording\n\nA closing paragraph.\n- c.rs | h | not a note\n**NOTED, NOT FILED**:\n- d.rs | k | chosen not to file | effect: map - a reader meets it\nloose words\n# Next\n- e.rs | m | past the heading\n";
    let got = file_outside_with(&own, "impl-drift", mixed, "").unwrap();
    let said = got.said("claims-checked");
    assert_eq!((got.filed.len(), got.dropped.len()), (1, 3), "{said}");
    assert!(
        said.contains("listed, not filed - impl-drift's reply, no unit named | loose words")
            && !said.contains("c.rs")
            && !said.contains("e.rs"),
        "{said}"
    );
    // a section saying it is empty is no note, and its paragraph ends it: the forms real replies use; `None of ...` is a note
    for empty in [
        "OUTSIDE THE CHANGE\nNone.\n\nFiles:\n- /x/0295.html\n",
        "NOTED, NOT FILED\nnone (every block and note is listed under THE CHANGE).\n",
    ] {
        let said = file_outside_with(&own, "quote-check", empty, "")
            .unwrap()
            .said("record-checked");
        assert!(said.is_empty(), "{said}");
    }
    let said = file_outside_with(
        &own,
        "impl-drift",
        "NOTED, NOT FILED\nNone of the pages gives the width.\n",
        "k",
    )
    .unwrap()
    .said("x");
    assert!(
        said.starts_with("x: listed, not filed - k | None of the pages"),
        "{said}"
    );
    let kept = std::fs::read_to_string(root.join("specs/_unfiled/noted.jsonl")).unwrap();
    assert_eq!(kept.lines().count(), 6, "{kept}");
    // recorded again (after a refused line or a hold), nothing is kept twice
    file_outside_with(
        &own,
        "impl-drift",
        impl_5,
        "rust/phases/src/field/build.rs::build#the hem's line",
    )
    .unwrap();
    let again = std::fs::read_to_string(root.join("specs/_unfiled/noted.jsonl")).unwrap();
    assert_eq!(again, kept);
}

// Which replies keep a note in `noted.jsonl`: `make claims-checked` with no feature to keep it under refuses a reply only where the
// reply holds such a note.
// Asserts DEFECT_IS_WRONG_OUTCOME.outside_note_filed.
#[test]
fn a_reply_keeps_a_note_only_where_it_lists_one_not_filed() {
    use super::super::answers::keeps_notes;
    assert!(!keeps_notes("VERDICT a.rs::f#x IN-STEP - fine [§1]\n"));
    assert!(!keeps_notes(
        "VERDICT a.rs::f#x IN-STEP - fine\n\nNOTED, NOT FILED\nNone.\n"
    ));
    assert!(keeps_notes(
        "NOTED, NOT FILED\n- a.rs | f | the words differ\n"
    ));
    // an OUTSIDE row naming its wrong outcome is filed in found.jsonl, not kept; one naming none is kept
    let filed = "OUTSIDE THE CHANGE\n- a.rs | f | a lane drawn through a house | effect: map - a lane through a house\n";
    assert!(!keeps_notes(filed));
    assert!(keeps_notes(
        "OUTSIDE THE CHANGE\n- a.rs | f | an old wording\n"
    ));
}
