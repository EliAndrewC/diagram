// THE MESSAGE A HAND-IN'S COMMIT WILL CARRY. A hand-in asks its first pass BEFORE it commits - the work stands uncommitted on
// the hand-in base - so a gate that reads the delta's commit messages (the review gate's `Occasion:` lines, a tweak's
// declaration: `rust/gate/crates/review_owed/src/reviews/owed/declared.rs`) finds no commit there, and would never see the
// `Occasion:` line in `MSG`. A batch's fix-up has no task section to declare in either, so its edit of drawing or placement
// code could only be reverted. So the hand-in hands its pending message in [`VAR`] to the gates it runs, and that reader takes
// its lines as the commit will carry them. Only `make builder-done`'s first pass sets it, on its own child processes; a
// landing's own pass hands it empty, its commits' messages being in its delta already.

// The variable the hand-in names its pending commit message in (the message's text).
pub const VAR: &str = "L7R_PENDING_MESSAGE";

// A message GIVEN on this thread, in place of the process's variable: a test's environment, as `delta_base`'s base is given.
thread_local! {
    static GIVEN: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

// The pending message [`VAR`] names, or "" where none is.
#[must_use]
pub fn text() -> String {
    GIVEN
        .with(|g| g.borrow().clone())
        .or_else(process)
        .unwrap_or_default()
}

fn process() -> Option<String> {
    crate::program::env(VAR)
}

// `f` run with the pending message given as `message` on this thread only, in place of [`VAR`]; the one given before is restored
// after.
pub fn with<R>(message: &str, f: impl FnOnce() -> R) -> R {
    let prior = GIVEN.with(|g| g.borrow_mut().replace(message.to_owned()));
    let out = f();
    GIVEN.with(|g| *g.borrow_mut() = prior);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // a program built with `testkit` on reads what its caller hands it; a test, never
    #[test]
    fn a_program_reads_the_process_s_message() {
        std::env::set_var(VAR, "from the hand-in");
        assert_eq!(text(), "");
        assert_eq!(crate::program::as_program(text), "from the hand-in");
        std::env::remove_var(VAR);
    }

    #[test]
    fn a_message_given_is_read_on_its_thread_and_the_prior_one_restored() {
        assert_eq!(text(), "");
        let inner = with("outer", || (with("inner", text), text()));
        assert_eq!(inner, ("inner".to_owned(), "outer".to_owned()));
        assert_eq!(text(), "");
    }
}
