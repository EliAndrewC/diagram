// Check 11's readings: lines damaged by an appended sentence, and the forms of a research line that it must pass.

use std::path::Path;

use super::check_appended;

// Asserts SPEC_WORKING_FILES_WHOLE.research_line_ends_at_value.
#[test]
fn a_research_line_carrying_an_appended_sentence_is_named_at_its_line() {
    let text = "# Tasks - feature 500 - the fix the GM named (2026-12-21 ~05:30Z): a light tree\n - the fix the GM named\n\
- [ ] T10 [kind: docs/tooling] split - the fix the GM named\n      research: rendering - the fix the GM named (2026-12-21 ~05:30Z): a light tree starts\n\
- [ ] T11 two\n      research: rendering\n";
    let got = check_appended(Path::new("t/tasks.md"), text);
    let want = "t/tasks.md:4: a research line carries `- the fix the GM named (2026-12-21 ~05:30Z): a light tree st` past its value - the mark";
    assert_eq!(got.len(), 1, "{got:?}");
    let said = &got[0];
    assert!(said.starts_with(want), "{said}");
}

// Asserts SPEC_WORKING_FILES_WHOLE.research_line_ends_at_value.
#[test]
fn a_value_alone_or_with_its_note_passes() {
    // the forms the record's task files hold: a value alone, or with a note, in two spacings
    let text = "- [x] T1 one\n      research: rendering\n- [x] T2 two\n      research: physical  (how a stand's canopy is structured)\n\
- [x] T3 three\n      research: physical (research 'Polder siting')\n- [x] T4 four\n      research: rendering   \nresearch: not indented - prose\n";
    assert!(check_appended(Path::new("t/tasks.md"), text).is_empty());
}
