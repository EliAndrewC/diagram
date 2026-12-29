// PROCESS: BUILDER_SCHEDULING_POLICY.priority_asked
// WHAT THE GM CALLED OUT, read in a task's title: his words quoted with their date (`the GM, 2026-12-28: "..."`), or a message of his named
// by its date (`the GM's message of 2026-12-28`, `the GM, 2026-12-28, 2:30 PM ET`). What he noticed enough to speak of goes to the front of
// the queue, and no session has to remember it: `make task-add` refuses `PRIORITY=no` for such a title while its date is fresh ([`fresh`]),
// and `make queue` names each such task that stands behind other work ([`behind`]).

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_os::iso;

use super::policy::{run, Ranking, Source};

// PROCESS: BUILDER_SCHEDULING_POLICY.priority_asked
// How many days what he said stays fresh (GUESS, a knob): the week the task that asked for this named.
pub const FRESH_DAYS: f64 = 7.0;

// The seconds of a day.
// PROCESS: NONE
const DAY_S: f64 = 86_400.0;

fn built(form: &str) -> Regex {
    karo_text::regex::build(form).unwrap_or_else(|e| unreachable!("{e}"))
}

// His words as a title quotes them, with their date, up to a closing quote mark that no letter follows (an apostrophe closes nothing). What
// stands between the date and the quote may hold a clock time.
static QUOTED: LazyLock<Regex> = LazyLock::new(|| {
    built(
        r#"\b[Tt]he GM,? (?:on )?(\d{4}-\d\d-\d\d)(?:[^:'"]|(?<=\d):(?=\d)){0,40}: *(['"])(.*?)\2(?!\w)"#,
    )
});

// A message of his named by its date, before it or after.
static MESSAGE: LazyLock<Regex> = LazyLock::new(|| {
    built(
        r"(?x)
        \b(?:[Tt]he\ GM's|[Hh]is|[Tt]heir)\ (?:[\w-]+\ ){0,2}messages?\b[^.;:'\x22]{0,30}?(\d{4}-\d\d-\d\d)
        | \b[Tt]he\ GM,?\ (?:on\ )?(\d{4}-\d\d-\d\d),?\ (?:at\ )?~?\d{1,2}:\d\d",
    )
});

// The GM's words that `title` quotes, each with its date.
#[must_use]
pub fn quoted(title: &str) -> Vec<(&str, &str)> {
    QUOTED
        .captures_iter(title)
        .map_while(Result::ok)
        .filter_map(|c| Some((c.get(1)?.as_str(), c.get(3)?.as_str())))
        .collect()
}

// The dates of what he said that `title` quotes or names, in the order [`fresh`] asks them: for a reader that asks of many moments, since
// the title is searched once.
#[must_use]
pub fn dates(title: &str) -> Vec<&str> {
    let named = MESSAGE.captures_iter(title).map_while(Result::ok);
    let named = named.filter_map(|c| c.get(1).or_else(|| c.get(2)).map(|d| d.as_str()));
    let quotes = quoted(title).into_iter().map(|(date, _)| date);
    quotes.chain(named).collect()
}

// Whether `date` is one of the last [`FRESH_DAYS`] at `now` (epoch seconds). The clock's zone may put the GM's today a day ahead.
#[must_use]
pub fn is_fresh(date: &str, now: f64) -> bool {
    iso::parse(date).is_some_and(|at| (-DAY_S..FRESH_DAYS * DAY_S).contains(&(now - at)))
}

// The date of what he said lately, where `title` quotes it or names the message; none where it does neither or it is older.
#[must_use]
pub fn fresh(title: &str, now: f64) -> Option<&str> {
    dates(title).into_iter().find(|date| is_fresh(date, now))
}

// The tasks of the ranking `r` over `clone` that hold what he called out lately and stand behind other work, each its place (from 1), its
// feature's key and its id. One given a place on the priority's or the run list has been answered for and is not said; nor is one with
// nothing ahead of it but owed repairs, blocking work, the status line's bugs, those lists' tasks and others he called out.
#[must_use]
pub fn behind(clone: &Path, r: &Ranking, now: f64) -> Vec<(usize, String, String)> {
    let mut placed = run::priority_of(clone);
    if let Some(s) = &r.run {
        placed.extend(s.run.tasks.iter().cloned());
    }
    let mut other = false;
    let mut out = Vec::new();
    for (n, w) in r.work.iter().map(|w| &w.work).enumerate() {
        let names = || w.tasks.iter().map(|t| format!("{} {t}", w.key));
        if matches!(w.source, Source::Repair(_))
            || w.blocking
            || w.status_line
            || names().any(|x| placed.contains(&x))
        {
            continue;
        }
        let said = |name: &String| {
            run::line_of(clone, name).is_some_and(|line| fresh(&line, now).is_some())
        };
        let called: Vec<&String> = w
            .tasks
            .iter()
            .filter(|t| said(&format!("{} {t}", w.key)))
            .collect();
        if other {
            out.extend(called.iter().map(|t| (n + 1, w.key.clone(), (*t).clone())));
        }
        other |= called.is_empty();
    }
    out
}

#[cfg(test)]
mod tests;
