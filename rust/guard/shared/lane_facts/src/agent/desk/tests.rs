use super::{of_desk, DESK, DESK_READER, ENV};

// Would catch a guard on the desk's helpers that holds every session, or one of the two alone.
// Asserts COORDINATOR_KEPT_AWAKE.desk_deletes_nothing.
#[test]
fn the_helper_and_the_reader_are_the_desk_s_and_no_other_agent() {
    assert!(!of_desk());
    for (who, is) in [
        (DESK, true),
        (DESK_READER, true),
        ("r12", false),
        ("", false),
    ] {
        karo_text::env::VARS.with(|v| v.borrow_mut().insert(ENV.to_owned(), who.to_owned()));
        assert_eq!(of_desk(), is, "{who}");
    }
}
