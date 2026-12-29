// What the checkpoint reads by command: which reviews the project owes, a feature's state and its reopening, and who works here.
// [`Readings::of`] is the one place that runs them, each asked only when a decision comes to it.

use std::path::Path;

use l7r_text::settings_file::{entries, PROJECT};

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
    // a feature directory's state, "" where it cannot be read ([`l7r_records::features::state`])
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
            state: Box::new(|dir| l7r_records::features::state(dir).unwrap_or_default()),
            reopened: Box::new(|feature, since| {
                super::feature_clock::last_reopening(root, feature, since)
            }),
            user: Box::new(|| super::git(root, &["config", "user.name"]).unwrap_or_default()),
        }
    }
}

// The reviews that the project of `root` owes, by its own command: `reviews-owed` of `.settings/project.toml`, words parted by spaces and
// run at `root`. It prints a line a review, `<name><tab>yes|no`, `yes` where a verdict that still stands answers it. A project that names
// no command has no reviews; a file missing from a tree of this project, a command that fails and a line of another form are each said,
// never read as nothing owed.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset
fn owed(root: &Path) -> Result<Vec<Review>, String> {
    if let Some(why) = l7r_project::settings::missing(root, PROJECT) {
        return Err(why);
    }
    let text = std::fs::read_to_string(root.join(PROJECT)).unwrap_or_default();
    let named = entries(&text).map_err(|e| format!("{PROJECT} cannot be read: {e}"))?;
    let Some(command) = named.get("reviews-owed") else {
        return Ok(Vec::new());
    };
    let command = command.as_str().unwrap_or_default();
    let mut words = command.split_whitespace();
    let program = words.next().unwrap_or_default();
    let program = if program.contains('/') {
        root.join(program).to_string_lossy().into_owned()
    } else {
        program.to_owned()
    };
    let words: Vec<&str> = words.collect();
    let failed = |why: &str| {
        format!("the project's command `{command}` (`reviews-owed` in {PROJECT}) failed: {why}")
    };
    let said = l7r_os::tool::ask(root, &program, &words, "");
    if !said.ok() {
        return Err(failed(said.err.trim()));
    }
    let read = |line: &str| {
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
            read(l).ok_or_else(|| failed(&format!("it printed `{l}`, not `<name><tab>yes|no`")))
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests;
