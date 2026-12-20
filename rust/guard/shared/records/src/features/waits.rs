// A TASK LINE'S WAIT CLAUSE (451 T102), `(waits: <when>)` right after its id's bracketed tags or ending the line (499 T41), so a line
// that only quotes the clause inside its prose waits on nothing: the one reading of it ([`landing`]), which the set-down hook, the scheduling policy and the builders'
// queue ask, and the refusal of one they cannot read ([`unread`]), which `make task-add` and spec-lint's check 10 ask (494 T60).
//
// `<when>` is a landing, `T88 lands` or `T38, T39 land` (no task it names still open), or a day after one, `a full day after T02-T21
// land` (24 hours past the latest landing of the tasks it names, a CONVENTION: the plain reading of 451 T22's "first full day of work
// after T02-T21 land"). Anything else in the parentheses is no wait: it fails toward a start the session sees named, never a task
// hidden for good. A bare date is deliberately not a form (451 T102's plan review, D7e): the clock against a typed date, with no
// landing behind it, would take a performance task out of 461 FR-013's refusal with no reason recorded.
//
// WHY REFUSED WHERE IT IS WRITTEN (494 T60): a clause in no form was read as no wait and nobody was told - 490 T92's builder started
// with T91 open, 2026-12-19.
//
// WHY THE LINE'S END TOO (499 T41): on 2026-12-20 `make builder-next` offered 499 T37, its line ending `(waits: T32 lands)`, while
// T32's builder still ran - a clause written last was read as prose, and so were 499 T38's and T40's. A clause in the middle of the
// line stays prose (499 T41's own line quotes one).
// GUARD_EDIT_OK: feature 494 T60 - the clause's reading moved here whole from the set-down hook, so the gate's checks share it
// GUARD_EDIT_OK: feature 499 T41 - a wait clause ending its line read as a wait, where it held nothing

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
// commas, `and` or both (`T38, T39`, `T01-T04 and T07`, 497 T02), a day after it or not. WHY THE LIST: on 2026-12-19 `make
// builder-next` offered 495 T40, its line `(waits: T38, T39 land)`, with both open: the clause was read as no wait.
static LANDS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(a full day after )?(T\d{1,9}[a-z]?(?:-T\d{1,9})?(?:(?:, and |, | and )T\d{1,9}[a-z]?(?:-T\d{1,9})?)*) lands?$",
    )
});
// One task or range of a landing's list ([`LANDS`]): its number, its letter, the range's last number.
static LANDED: LazyLock<Regex> = LazyLock::new(|| re(r"T(\d{1,9})([a-z]?)(?:-T(\d{1,9}))?"));
// A task's number and letter (`T11a`).
static ID: LazyLock<Regex> = LazyLock::new(|| re(r"^T(\d{1,9})([a-z]?)$"));

// The forms a refusal names.
pub const FORMS: &str = "(waits: T1 lands), (waits: T1, T3-T5 land) or (waits: a full day after T1 lands), the tasks of the line's own feature; another feature's task goes on the queue entry, make queue-add WAITS=<feature>:T<n>, and any other condition in the line's words";

// The clause of `title` (a task line after its id) that opens as a wait and reads as none ([`landing`]), as written; none where it
// has no clause or a read one.
#[must_use]
pub fn unread(title: &str) -> Option<&str> {
    let c = OPENS.captures(title).ok().flatten()?;
    let clause = c.get(1).or_else(|| c.get(2))?.as_str();
    landing(title).is_none().then_some(clause)
}

// A line's `(waits: ...)` clause that is a landing (`WAITS`, `LANDS`): whether it is a day after it, and the test of a task id it
// names - one task by its id, a range by every number in it, whatever its letter, a list by each of its tasks and ranges (497 T02).
#[must_use]
pub fn landing(title: &str) -> Option<(bool, impl Fn(&str) -> bool)> {
    let w = WAITS.captures(title).ok().flatten()?;
    let when = w.get(1).or_else(|| w.get(2))?.as_str().trim().to_owned();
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

#[cfg(test)]
mod tests {
    use super::*;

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
        ] {
            assert_eq!(unread(title), Some(clause), "{title}");
        }
    }

    #[test]
    fn a_landing_names_each_task_of_its_list_and_the_day_form() {
        let (day, named) = landing("(waits: T3-T5, T9a land) x").unwrap();
        assert!(!day);
        let all = ["T3", "T4", "T5a", "T9a", "T9", "T6", "x"];
        let of: Vec<&str> = all.into_iter().filter(|t| named(t)).collect();
        assert_eq!(of, ["T3", "T4", "T5a", "T9a"]);
        assert!(landing("(waits: a full day after T1 lands)").unwrap().0);
    }

    // 499 T41: a clause ending the line is a wait as one after the tags is; one inside the prose is none.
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
