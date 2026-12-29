// What the checkpoint reads by command: which reviews the project owes, a feature's state and its reopening, and who works here.
// [`Readings::of`] is the one place that runs them, each asked only when a decision comes to it.

use std::path::Path;

use karo_project::listed::{read, COMMANDS};

// One review the project owes: its name, and whether a verdict that still stands answers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pub unit: String,
    pub answered: bool,
}

// One checkpoint's readings of its tree, each asked where it is wanted.
pub struct Readings<'a> {
    // every review the project owes, in the order it dispatches them, or why that cannot be told ([`owed`])
    pub reviews: Box<dyn Fn() -> Result<Vec<Review>, String> + 'a>,
    // a feature directory's state, "" where it cannot be read ([`karo_records::features::state`])
    pub state: Box<dyn Fn(&Path) -> String + 'a>,
    // when the feature named was last reopened, its first event at the time given ([`super::feature_clock::last_reopening`])
    pub reopened: Box<dyn Fn(&str, f64) -> Option<f64> + 'a>,
    // who works here, by `git config user.name`, "" where it names nobody
    pub user: Box<dyn Fn() -> String + 'a>,
}

impl<'a> Readings<'a> {
    // The readings of the tree at `root`, by command.
    #[must_use]
    pub fn of(root: &'a Path) -> Self {
        Self {
            reviews: Box::new(|| owed(root)),
            state: Box::new(|dir| karo_records::features::state(dir).unwrap_or_default()),
            reopened: Box::new(|feature, since| {
                super::feature_clock::last_reopening(root, feature, since)
            }),
            user: Box::new(|| super::git(root, &["config", "user.name"]).unwrap_or_default()),
        }
    }
}

// The reviews that the project of `root` owes, by the program it lists for that, `reviews-owed` of `.settings/project/commands.toml`. It
// prints a line a review, `<name><tab>yes|no`, `yes` where a verdict that still stands answers it. A project that lists none has no reviews;
// a list missing from a tree of this project, a program that cannot be started or fails, and a line of another form are each said, never
// read as nothing owed.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset, MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
fn owed(root: &Path) -> Result<Vec<Review>, String> {
    let listed = read(root, COMMANDS)?;
    let Some(listed) = listed.iter().find(|l| l.name == "reviews-owed") else {
        return Ok(Vec::new());
    };
    let said = karo_os::listed::start(root, listed, "")?;
    if !said.ok() {
        return Err(listed.failed(said.err.trim()));
    }
    let review = |line: &str| {
        let (unit, answered) = line.split_once('\t')?;
        let answered = match answered {
            "yes" => true,
            "no" => false,
            _ => return None,
        };
        let unit = unit.to_owned();
        Some(Review { unit, answered })
    };
    let lines = said.out.lines();
    lines
        .map(|l| {
            review(l)
                .ok_or_else(|| listed.failed(&format!("it printed `{l}`, not `<name><tab>yes|no`")))
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests;
