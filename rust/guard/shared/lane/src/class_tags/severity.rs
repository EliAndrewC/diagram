// PROCESS: TASK_IS_ITS_OWN_FILE.severity_said
// HOW BAD A BUG IS, told by what happened: one word of five on its task (`severity: major 2026-12-28`, the tag `[severity: ...]` of its
// line), given at its filing as `make task-add BUGFIX="major 2026-12-28 by S2100"`. It is a fact of the bug. A task's priority is worked
// out from it and more, and is another thing. Whoever counts bugs counts each word by itself: in one sum of them, fifty that never
// happened would hide one that stopped everyone.

use karo_records::features::line_tags;

// The field of a task's file, and the name of its tag.
pub const FIELD: &str = "severity";
// What goes in `BUGFIX=`, as a line to fill in shows it.
pub const PLACE: &str = "<severity> <day it happened>";

// From the worst: a bug has the first that is true of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Showstopper,
    Critical,
    Major,
    Minor,
    Theoretical,
}

// Each with its word and what it says of the bug.
pub const ALL: [(Severity, &str, &str); 5] = [
    (
        Severity::Showstopper,
        "showstopper",
        "everyone is stopped or much slowed: promotion, every compile",
    ),
    (
        Severity::Critical,
        "critical",
        "work was lost, or a wrong result passed unseen",
    ),
    (
        Severity::Major,
        "major",
        "it happened and costs time or tokens again and again, or needs working round",
    ),
    (Severity::Minor, "minor", "it happened and cost little"),
    (
        Severity::Theoretical,
        "theoretical",
        "it never happened to us, so no day",
    ),
];

// What `BUGFIX=` said: the severity, the field's value, and the task or commit that brought the bug in, as it was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub severity: Severity,
    pub value: String,
    pub cause: Option<String>,
}

fn word(given: &str) -> Option<Severity> {
    ALL.iter().find(|(_, w, _)| *w == given).map(|(s, ..)| *s)
}

// Is `w` a day's form, `2026-12-28`?
fn day(w: &str) -> bool {
    let dash = |i| i == 4 || i == 7;
    let fits = |(i, b): (usize, u8)| (b == b'-') == dash(i) && (dash(i) || b.is_ascii_digit());
    w.len() == 10 && w.bytes().enumerate().all(fits)
}

// `BUGFIX=`'s value read: `<severity> <day>`, `theoretical` alone, and after either ` by <task or commit>` where that is known.
//
// # Errors
// Any other form, with the five words and what each says.
pub fn read(given: &str) -> Result<Said, String> {
    let (what, cause) = given.split_once(" by ").unwrap_or((given, ""));
    let words: Vec<&str> = what.split_whitespace().collect();
    let severity = match words[..] {
        [w] => word(w).filter(|s| *s == Severity::Theoretical),
        [w, on] if day(on) => word(w).filter(|s| *s != Severity::Theoretical),
        _ => None,
    };
    let severity = severity.ok_or_else(asked)?;
    let cause = Some(cause.trim().to_owned()).filter(|c| !c.is_empty());
    Ok(Said {
        severity,
        value: words.join(" "),
        cause,
    })
}

// What a filing is asked.
fn asked() -> String {
    let each = ALL.map(|(_, w, says)| format!("{w} ({says})"));
    format!(
        "BUGFIX= is the first of these that is true, and the day it last happened, as BUGFIX=\"major 2026-12-28\", with \" by <task or commit>\" after it where you know what brought it in: {}",
        each.join(", ")
    )
}

// The severity a task's line says, `title` the line after its id; none where it says none, as the bugs filed before the field do.
#[must_use]
pub fn of(title: &str) -> Option<Severity> {
    let said = line_tags::value(title, FIELD)?;
    said.split_whitespace().next().and_then(word)
}

#[cfg(test)]
mod tests;
