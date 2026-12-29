// The stand-in readings that the checkpoint's tests hand in, read from the world's own files under `.git/` with no process started, and the
// tests of the commands [`Readings::of`] runs.

use std::path::Path;

use karo_project::listed::{file, COMMANDS};

use super::super::tests::{bare, feature, put, real_repo};
use super::{owed, Readings, Review};

// Two reviews owed, neither answered.
pub(crate) const OWED: &str = "oven-check--m\tno\ntaste--m\tno\n";

// A feature is open while a box of its tasks is.
pub(crate) fn state_of(dir: &Path) -> String {
    let open = karo_records::features::task_view::open_tasks(dir).contains("- [ ]");
    (if open { "open" } else { "closed" }).to_owned()
}

// The readings of a world by its files: each line of `.git/owed` a review and its answer, `none` alone a command that failed; never
// reopened, no user.
pub(crate) fn stub(root: &Path) -> Readings<'_> {
    let read = move || std::fs::read_to_string(root.join(".git/owed")).unwrap_or_default();
    let review = |l: &str| {
        let (unit, answered) = l.split_once('\t').ok_or("a broken answer")?;
        let (unit, answered) = (unit.to_owned(), answered == "yes");
        Ok(Review { unit, answered })
    };
    Readings {
        reviews: Box::new(move || read().lines().map(review).collect()),
        state: Box::new(state_of),
        reopened: Box::new(|_, _| None),
        user: Box::new(String::new),
    }
}

// Would catch a command that failed, an answer of another form or a file gone missing read as nothing owed.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn the_projects_own_command_says_what_it_owes() {
    let r = bare("owed-command");
    let list = file(COMMANDS);
    let list = list.as_str();
    let ask = |command: &str| {
        put(&r, list, &format!("reviews-owed = \"{command}\"\n"));
        owed(&r)
    };
    assert_eq!(owed(&r), Ok(Vec::new()), "a project with no such file");
    put(&r, "said", "oven-check--m\tyes\ntaste--m\tno\n");
    let review = |unit: &str, answered| Review {
        unit: unit.to_owned(),
        answered,
    };
    let both = vec![review("oven-check--m", true), review("taste--m", false)];
    assert_eq!(ask("cat said"), Ok(both));
    let failed = ask("cat gone").unwrap_err();
    let opening = format!(
        "the project's `reviews-owed` (`cat gone`, in {}) failed: ",
        r.join(list).display()
    );
    assert!(failed.starts_with(&opening), "{failed}");
    assert!(ask("tools/none x")
        .unwrap_err()
        .contains("could not be started"));
    for (said, line) in [
        ("taste--m\n", "taste--m"),
        ("taste--m\tperhaps\n", "taste--m\tperhaps"),
    ] {
        put(&r, "said", said);
        let wanted = format!("it printed `{line}`, not `<name><tab>yes|no`");
        assert!(ask("cat said").unwrap_err().ends_with(&wanted));
    }
    put(&r, list, "# nothing named\n");
    assert_eq!(owed(&r), Ok(Vec::new()));
    put(&r, list, "reviews-owed\n");
    assert!(owed(&r).unwrap_err().contains("cannot be read: "));
    std::fs::remove_file(r.join(list)).unwrap();
    put(&r, karo_project::settings::PROJECT_MARK, "");
    assert!(owed(&r).unwrap_err().contains("commands.toml is missing: "));
}

// The tests kept on the real program, each saying why no value stands in for it.
mod e2e {
    use super::*;

    // Kept on real commands: the one test that every reading asks what the checkpoint's tests stand in for.
    // Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
    #[test]
    fn each_reading_asks_the_tree_by_command() {
        let r = real_repo("checkpoint-readings");
        let by = Readings::of(&r);
        assert_eq!((by.reviews)(), Ok(Vec::new()));
        feature(&r, "900-x", "- [ ] T1\n");
        assert_eq!((by.state)(&r.join("specs/open/features/900-x")), "planned");
        assert_eq!((by.reopened)("900-x", 0.0), None);
        assert_eq!((by.user)(), "T Tester");
    }
}
