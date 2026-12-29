// Where in a file a tie stands: in its code, in a comment, in a test, or in a record of work done. A comment or a test is cheaper to mend,
// and a record is not to be mended at all, so the count shows them apart.

use karo_gate_comments::comment_form::opener;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    Code,
    Comment,
    Test,
    Record,
}

// Whether the file is read by people, or is a record a program wrote, and is no program nor what one reads.
#[must_use]
pub fn document(path: &str) -> bool {
    path.starts_with("docs/")
        || path.starts_with("specs/")
        // a module may be called `logs` too
        || (path.contains("/logs/") && !path.ends_with(".rs"))
        || path.rsplit('.').next() == Some("md")
}

// Whether the file records work done: a closed feature or task, what a measurement saved, or a log.
pub(crate) fn record(path: &str) -> bool {
    let within = |folder: &str| path.contains(folder);
    path.starts_with("specs/closed/")
        || (document(path)
            && ["/closed/", "/measurements/", "/logs/"]
                .into_iter()
                .any(within))
}

// Whether the whole file is a test's, by the names tests have here.
fn test(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let folders = ["tests", "testkit", "fixtures"];
    name.starts_with("test-")
        || name.ends_with("tests.rs")
        || name == "testkit.rs"
        || path.split('/').any(|part| folders.contains(&part))
}

// The lines of a file, told one after the other.
pub struct Places {
    whole: Option<Place>,
    opener: Option<&'static str>,
    // the line before opened a test's part, and a part has begun
    marked: bool,
    tests: bool,
}

// One line: what stands from `comment` on is a comment.
pub struct Line {
    whole: Option<Place>,
    comment: usize,
}

impl Line {
    // Whether a comment stands at `at`, in a test's file too.
    #[must_use]
    pub const fn comments(&self, at: usize) -> bool {
        at >= self.comment
    }

    #[must_use]
    pub const fn at(&self, at: usize) -> Place {
        match self.whole {
            Some(place) => place,
            None if at >= self.comment => Place::Comment,
            None => Place::Code,
        }
    }
}

impl Places {
    #[must_use]
    pub fn of(path: &str, text: &str) -> Self {
        let first = || text.lines().next().map(str::to_owned);
        let whole = if record(path) {
            Some(Place::Record)
        } else if document(path) {
            Some(Place::Code)
        } else {
            test(path).then_some(Place::Test)
        };
        let script = [".js", ".c"].iter().any(|ext| path.ends_with(ext));
        Self {
            whole,
            opener: opener(path, &first).or_else(|| script.then_some("//")),
            marked: false,
            tests: false,
        }
    }

    // The next line. In a Rust file the module after `#[cfg(test)]` is its tests, down to the file's end, where they stand here.
    pub fn next(&mut self, line: &str) -> Line {
        self.tests |= self.marked && line.starts_with("mod ") && line.ends_with('{');
        self.marked = line == "#[cfg(test)]";
        Line {
            whole: self.whole.or_else(|| self.tests.then_some(Place::Test)),
            comment: self.opener.map_or(usize::MAX, |o| comment(line, o)),
        }
    }
}

// Where the comment of `line` begins, past its end where it has none: at an `opener` that begins the line or follows a space, with no
// quotation open before it. A block comment's inner lines and a string over many lines are not told, so the place is an estimate.
fn comment(line: &str, opener: &str) -> usize {
    let begins = |(at, _): &(usize, &str)| {
        let before = &line[..*at];
        let quotes = before.matches('"').count() - before.matches("\\\"").count();
        (before.is_empty() || before.ends_with([' ', '\t'])) && quotes % 2 == 0
    };
    let mut all = line.match_indices(opener);
    all.find(begins).map_or(usize::MAX, |(at, _)| at)
}

#[cfg(test)]
mod tests;
