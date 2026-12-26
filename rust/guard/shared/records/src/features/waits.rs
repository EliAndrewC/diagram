// PROCESS: `POOL_TREES_KEPT_BUSY.unread_wait_refused`
// A TASK LINE'S WAIT CLAUSE, `(waits: <when>)` right after its id's bracketed tags or ending the line: the one reading of it
// ([`landing`]), which the set-down hook, the scheduling policy and the builders' queue ask, and the refusal of one they cannot
// read ([`unread`]), which `make task-add` and spec-lint's check 10 ask. The line's end counts too, since a clause is often written
// last, and read as prose it would let the task start while the one it waits on still runs. In the middle of the line it is prose,
// so a line that only quotes the clause waits on nothing.
//
// `<when>` is a landing, `T88 lands` or `T38, T39 land` (no task it names still open), or a day after one, `a full day after
// T02-T21 land` (24 hours past the latest landing of the tasks it names, a CONVENTION: the plain reading of "the first full day of
// work after"). Anything else in the parentheses is no wait: it fails toward a start the session sees named, never a task hidden
// for good.
//
// Or a UTC time, `(waits: 2026-12-25T00:00Z)` ([`until`]): the task waits until the clock reaches it, and nothing lifts it by hand. On a
// `[perf]` task's line it is no form: the clock against a typed date, with no landing behind it, would take the task out of the
// scheduler's refusal with no reason recorded, so its date goes on `make pool-hold TASKS= UNTIL= REASON=`, which records one. A date
// with no time stays unread: which hour of which zone it means is the reader's guess.
//
// WHY REFUSED WHERE IT IS WRITTEN: a clause in no form is read as no wait, so its task would be started too early and nobody told.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::re;

// The clause after the tags (group 1) or ending the line (group 2).
static WAITS: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:\[[^\]\n]*\] +)*\(waits: ([^)\n]+)\)|\(waits: ([^)\n]+)\)\s*$"));
// A clause as it opens, whatever follows, or one ending the line ([`unread`]).
static OPENS: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:\[[^\]\n]*\] +)*(\(waits:[^)\n]*\)?)|(\(waits:[^)\n]*\))\s*$"));
// A `<when>` that is a landing: one task (`T88`), a range of them (`T02-T21`, every task numbered in it) or a list of either, by
// commas, `and` or both (`T38, T39`, `T01-T04 and T07`), a day after it or not.
static LANDS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(a full day after )?(T\d{1,9}[a-z]?(?:-T\d{1,9})?(?:(?:, and |, | and )T\d{1,9}[a-z]?(?:-T\d{1,9})?)*) lands?$",
    )
});
// One task or range of a landing's list ([`LANDS`]): its number, its letter, the range's last number.
static LANDED: LazyLock<Regex> = LazyLock::new(|| re(r"T(\d{1,9})([a-z]?)(?:-T(\d{1,9}))?"));
// A task's number and letter (`T11a`).
static ID: LazyLock<Regex> = LazyLock::new(|| re(r"^T(\d{1,9})([a-z]?)$"));

// A UTC time to the minute or the second, as [`time`] reads it.
static TIME: LazyLock<Regex> = LazyLock::new(|| re(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(?::\d{2})?Z$"));
// FR-013's tag: `[perf]` among the bracketed tags right after the id (`- [ ] T28 [P] [perf] ...`), never a `[perf]` the title quotes - T28's
// own line names "a [perf] tag" in its prose. A moved task's leading `(<feature> T<n>)` stands before the tags (461 T222: 462's
// `- [ ] T509 (451 T509) [perf] ...` and T22 read as no performance work); no other parenthesis does.
static PERF_TAG: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:\(\d+ T\d+\) +)?(?:\[[^\]\n]*\] +)*\[perf\](?: |$)"));

// The forms a refusal names.
pub const FORMS: &str = "(waits: T1 lands), (waits: T1, T3-T5 land) or (waits: a full day after T1 lands), the tasks of the line's own feature, or (waits: 2026-12-25T00:00Z), a UTC time (a [perf] task's goes on make pool-hold TASKS= UNTIL= REASON=, its reason recorded); another feature's task goes on the queue entry, make queue-add WAITS=<feature>:T<n>, and any other condition in the line's words";

// The clause of `title` (a task line after its id) that opens as a wait and reads as none ([`landing`]), as written; none where it
// has no clause or a read one.
#[must_use]
pub fn unread(title: &str) -> Option<&str> {
    let c = OPENS.captures(title).ok().flatten()?;
    let clause = c.get(1).or_else(|| c.get(2))?.as_str();
    (landing(title).is_none() && until(title).is_none()).then_some(clause)
}

// `text`, a UTC time (`2026-12-25T00:00Z`, its seconds or none), as epoch seconds; none for any other words, a date alone among them.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "whole epoch seconds, asked to be no earlier than the epoch"
)]
pub fn time(text: &str) -> Option<u64> {
    TIME.is_match(text).ok().filter(|m| *m)?;
    l7r_os::iso::parse(text)
        .filter(|t| *t >= 0.0)
        .map(|t| t as u64)
}

// Whether `title` (a task line after its id) carries the `[perf]` tag ([`PERF_TAG`]).
#[must_use]
pub fn perf_tagged(title: &str) -> bool {
    PERF_TAG.is_match(title).unwrap_or(false)
}

// What a line's `(waits: ...)` clause names (`WAITS`).
fn when(title: &str) -> Option<String> {
    // the plain words first, for speed: every task's line is asked, and few have a clause
    if !title.contains("(waits: ") {
        return None;
    }
    let w = WAITS.captures(title).ok().flatten()?;
    Some(w.get(1).or_else(|| w.get(2))?.as_str().trim().to_owned())
}

// The UTC time a line's `(waits: <time>)` clause names, epoch seconds, past or ahead; none for a `[perf]` task (the
// module's doc).
#[must_use]
pub fn until(title: &str) -> Option<u64> {
    if perf_tagged(title) {
        return None;
    }
    time(&when(title)?)
}

// A line's `(waits: ...)` clause that is a landing (`WAITS`, `LANDS`): whether it is a day after it, and the test of a task id it
// names - one task by its id, a range by every number in it, whatever its letter, a list by each of its tasks and ranges.
#[must_use]
pub fn landing(title: &str) -> Option<(bool, impl Fn(&str) -> bool)> {
    let when = when(title)?;
    let c = LANDS.captures(&when).ok().flatten()?;
    let num = |s: &str| s.parse::<u64>().unwrap_or_default();
    let list: Vec<(u64, String, Option<u64>)> = LANDED
        .captures_iter(&c[2])
        .map_while(Result::ok)
        .map(|l| {
            (
                num(&l[1]),
                l[2].to_owned(),
                l.get(3).map(|m| num(m.as_str())),
            )
        })
        .collect();
    let named = move |t: &str| {
        ID.captures(t).ok().flatten().is_some_and(|i| {
            let n = num(&i[1]);
            list.iter().any(|(lo, letter, hi)| {
                hi.map_or(n == *lo && i[2] == *letter, |hi| (*lo..=hi).contains(&n))
            })
        })
    };
    Some((c.get(1).is_some(), named))
}

// `title` without its clause, and the test of a task id the clause names, where it is a landing and no day after one ([`landing`]): what a
// task's file says in a field of its own. None for a title with no such clause.
#[must_use]
pub fn cut(title: &str) -> Option<(String, impl Fn(&str) -> bool)> {
    let (_, named) = landing(title).filter(|(day_after, _)| !day_after)?;
    let c = WAITS.captures(title).ok().flatten()?;
    let when = c.get(1).or_else(|| c.get(2))?;
    let (before, after) = (
        title[..when.start()].strip_suffix("(waits: ")?,
        &title[when.end() + 1..],
    );
    let left = format!("{} {}", before.trim_end(), after.trim_start());
    Some((left.trim().to_owned(), named))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
    #[test]
    fn a_clause_is_read_unread_or_none() {
        for read in [
            "(waits: T1 lands) x",
            "[perf] [kind: docs/tooling] (waits: T90, T91 land) x",
            "(waits: T01-T23, T29 land) x",
            "(waits: a full day after T1 and T3 land) x",
            "no clause",
            "quotes (waits: soon) in its words",
            "[kind: local/tooling] step 1, its tests as they are (waits: T32 lands)",
            "a wait last (waits: T1, T3-T5 land)  ",
            "[kind: speed/tooling] (waits: 2026-12-25T00:00Z) x",
            "x (waits: 2026-12-25T06:30:05Z)",
        ] {
            assert_eq!(unread(read), None, "{read}");
        }
        for (title, clause) in [
            (
                "(waits: T06 lands; by hand) x",
                "(waits: T06 lands; by hand)",
            ),
            ("[perf] (waits: 489 T47 lands) x", "(waits: 489 T47 lands)"),
            ("(waits:T1 lands) x", "(waits:T1 lands)"),
            ("(waits: ) x", "(waits: )"),
            ("(waits: T1 lands", "(waits: T1 lands"),
            ("ends on one (waits: T26)", "(waits: T26)"),
            ("(waits: 2026-12-25) x", "(waits: 2026-12-25)"),
            ("(waits: 2026-13-25T00:00Z) x", "(waits: 2026-13-25T00:00Z)"),
            (
                "[P] [perf] (waits: 2026-12-25T00:00Z) x",
                "(waits: 2026-12-25T00:00Z)",
            ),
        ] {
            assert_eq!(unread(title), Some(clause), "{title}");
        }
    }

    // Asserts POOL_TREES_KEPT_BUSY.ready_entry.
    #[test]
    fn a_landing_names_each_task_of_its_list_and_the_day_form() {
        let (day, named) = landing("(waits: T3-T5, T9a land) x").unwrap();
        assert!(!day);
        let all = ["T3", "T4", "T5a", "T9a", "T9", "T6", "x"];
        let of: Vec<&str> = all.into_iter().filter(|t| named(t)).collect();
        assert_eq!(of, ["T3", "T4", "T5a", "T9a"]);
        assert!(landing("(waits: a full day after T1 lands)").unwrap().0);
    }

    // A time is read to the second in UTC alone, and a performance task's is none.
    // Asserts POOL_TREES_KEPT_BUSY.decision_clears.
    #[test]
    fn a_time_is_read_in_utc_and_a_performance_task_s_is_none() {
        assert_eq!(time("1970-01-02T00:00Z"), Some(86_400));
        assert_eq!(until("x (waits: 1970-01-01T00:01:05Z)"), Some(65));
        for none in [
            "1970-01-02",
            "1970-01-02T00:00",
            "1969-12-31T00:00Z",
            "soon",
        ] {
            assert_eq!(time(none), None, "{none}");
        }
        assert_eq!(until("(451 T9) [perf] x (waits: 2026-12-25T00:00Z)"), None);
        assert_eq!(until("quotes (waits: 2026-12-25T00:00Z) in prose"), None);
        assert!(perf_tagged("[P] [perf] x") && !perf_tagged("a [perf] tag"));
    }

    // A clause ending the line is a wait as one after the tags is; one inside the prose is none.
    // Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
    #[test]
    fn a_clause_ending_the_line_is_a_wait_and_one_inside_the_prose_is_none() {
        let (day, named) = landing("[kind: local/tooling] step 1 (waits: T32 lands)").unwrap();
        assert!(!day && named("T32") && !named("T31"));
        assert!(landing("x (waits: a full day after T2 lands) ").unwrap().0);
        assert!(
            landing("still waits on its (waits: T32 lands) though T32 ran, a test red first")
                .is_none()
        );
        // the clause after the tags is the one read where a line holds both
        let (_, first) = landing("(waits: T1 lands) x (waits: T2 lands)").unwrap();
        assert!(first("T1") && !first("T2"));
    }
}
