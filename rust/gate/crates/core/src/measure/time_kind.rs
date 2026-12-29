// WHICH MINUTES BLOCK: every report that states time, and what each of its figures is. A minute the work waits on is a lever for
// time; a minute that runs beside the work is none, however many there are, so a report that states one sum of both misleads whoever
// reads it. What makes a minute blocking is in `docs/process/measurement/part-1.md`, section 3.
//
// [`REPORTS`] is the list. `karo-gate measure` prints a report's row above it ([`headed`]); a report behind another door calls
// [`headed`] itself. A report that states no time is in [`NO_TIME`], and the measure crate's test holds that each of its subcommands is
// in one of the two.

use crate::Reply;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    // The work's next step waits on it.
    Waited,
    // It runs while the work goes on, or overlaps other figures of its kind.
    Beside,
    // The report does not read whether anything waited on it.
    Unmeasured,
}

use Kind::{Beside, Unmeasured, Waited};

impl Kind {
    const ALL: [Self; 3] = [Waited, Beside, Unmeasured];

    const fn said(self) -> &'static str {
        match self {
            Waited => "the work waits on it",
            Beside => "runs beside the work, or overlaps",
            Unmeasured => "not measured whether the work waits",
        }
    }
}

// A report's name on its command line, and its figures.
type Report = (&'static str, &'static [(Kind, &'static str)]);

// PROCESS: `GATE_TIME_ATTRIBUTED.blocking_told_apart`
pub const REPORTS: &[Report] = &[
    (
        "task-time",
        &[
            (Waited, "the blocking columns"),
            (
                Beside,
                "the minutes columns (every actor's own time, the blocking part in it)",
            ),
        ],
    ),
    (
        "compare",
        &[
            (
                Waited,
                "the blocking and cross-blocking rows, and the tables by category",
            ),
            (Beside, "each side's minutes"),
        ],
    ),
    (
        "task-progress",
        &[(
            Unmeasured,
            "every figure (time since a start, and minutes so far)",
        )],
    ),
    (
        "task-time-turns-and-tokens",
        &[
            (
                Waited,
                "what held a task up, the first column of its table; its minutes, build minutes and the minutes by category (each second booked once)",
            ),
            (Beside, "what ran beside it, the second column; the minutes by agent"),
        ],
    ),
    (
        "where-time",
        &[
            (
                Waited,
                "the first table (the sessions' own clock) and the critical path",
            ),
            (
                Beside,
                "agent minutes, and the runs table's minutes and background",
            ),
        ],
    ),
    (
        "feature-report",
        &[
            (
                Waited,
                "the time by category and by tool (the session's own clock) and the critical path",
            ),
            (Beside, "the subagents' time and agent minutes"),
            (Unmeasured, "the checks' wall time"),
        ],
    ),
    (
        "turn-time",
        &[(Waited, "every figure (the model's own turns)")],
    ),
    (
        "step-back",
        &[
            (
                Waited,
                "time.md's wall, model and tool time, and each command's waited minutes",
            ),
            (Beside, "each command's summed minutes"),
        ],
    ),
    (
        "tree-idle",
        &[(
            Unmeasured,
            "busy and idle time (a tree's; whether a task waited for one is not read)",
        )],
    ),
    (
        "pool-count",
        &[
            (Waited, "a deferred take's wait (its task's)"),
            (
                Unmeasured,
                "the hours at each count, and a tree held past its hand-in",
            ),
        ],
    ),
    (
        "tier-counts",
        &[(
            Unmeasured,
            "every figure (the tiers run beside the builders; what waited on a landing is in make task-time)",
        )],
    ),
    (
        "check-changes",
        &[(
            Beside,
            "the tier's minutes (it runs beside the builders)",
        )],
    ),
    (
        "slot-tell",
        &[(
            Unmeasured,
            "slot waits (the build stands still; whether its builder waits on the build is not read)",
        )],
    ),
    (
        "builders-table",
        &[(
            Unmeasured,
            "every minute (a tree's hold, its compiles and their waits; whether the builder waited on a compile is not read)",
        )],
    ),
    (
        "tool-builds",
        &[(
            Unmeasured,
            "building and slot waits (whether a builder waits on the build is not read)",
        )],
    ),
    (
        "fixup-builders",
        &[
            (
                Waited,
                "dispatch to fixed (the batch waits on it), and the model's rest",
            ),
            (Beside, "minutes by target (runs can overlap)"),
        ],
    ),
    (
        "fixup-reruns",
        &[
            (Waited, "each attempt's minutes (the batch waits on it)"),
            (Beside, "the shards' and suites' seconds"),
        ],
    ),
    (
        "cover-builds",
        &[(Unmeasured, "every build's wall time")],
    ),
    ("crate-split", &[(Unmeasured, "every build's wall time")]),
    (
        "holders",
        &[(Unmeasured, "the spans' time (the report is of memory)")],
    ),
    ("census", &[(Unmeasured, "the episodes' seconds")]),
    (
        "spent --task",
        &[(
            Unmeasured,
            "the working minutes (any of the task's agents at work, its waits left out)",
        )],
    ),
    (
        "sampler report",
        &[(
            Unmeasured,
            "every figure (stall seconds, slot waits and hours, over all trees together)",
        )],
    ),
    (
        "pre-review",
        &[(
            Unmeasured,
            "a builder's wall minutes (what in them waited is in make task-time)",
        )],
    ),
    ("review-yield", &[(Unmeasured, "each check's hours")]),
    (
        "process-changes",
        &[(Unmeasured, "the minutes of the reviews")],
    ),
    ("fix-yield", &[(Unmeasured, "the cost ruled")]),
    (
        "push-check-times",
        &[(Unmeasured, "each check's time, run alone")],
    ),
    ("audit runs", &[(Unmeasured, "each run's seconds")]),
    ("review-cost", &[(Unmeasured, "the agent's wall time")]),
    (
        "test-times",
        &[(Unmeasured, "each test's time, run alone")],
    ),
];

// The subcommands of `karo-gate measure` that state no time to a reader, or whose output a recipe or a recorded measurement reads.
// PROCESS: `GATE_TIME_ATTRIBUTED.blocking_told_apart`
pub const NO_TIME: &[&str] = &[
    "builder-context",
    "builder-turns",
    "standard-change",
    "trials",
    "how-sure",
    "tasks-landed",
    "week-usage",
    "token-spend",
    "throttle-spend",
    "busy-spend",
    "figures",
    "gatecost",
    "ratchet",
    "runstats",
    "sampler",
    "guard-log",
    "tier-findings",
    "wave-report",
    "subagent-cache",
    "agent-census",
    "model-trial",
    "handover",
    "event-log",
    "tool-yield",
    "spent",
    "prompt-head",
    "usage-fill",
    "bug-origins",
    "docs-audit",
    "reads",
    "hook-output",
    "spec",
];

// The lines that say what each figure of `report` is; empty for one not in [`REPORTS`].
#[must_use]
pub fn legend(report: &str) -> String {
    let Some((_, figures)) = REPORTS.iter().find(|(name, _)| *name == report) else {
        return String::new();
    };
    let mut out = "Which minutes block (never add one kind to another):\n".to_owned();
    for kind in Kind::ALL {
        let of: Vec<&str> = figures
            .iter()
            .filter(|f| f.0 == kind)
            .map(|f| f.1)
            .collect();
        if !of.is_empty() {
            out.extend(["- ", kind.said(), ": ", &of.join("; "), "\n"]);
        }
    }
    out + "\n"
}

// What stands above a report of times that does not say how busy the machine was.
const LOAD: &str = "How busy the machine was is not on this page, and the same step takes several times as long on a busy one: before a time here is held \
     against another's, make sampler-report SINCE= UNTIL= over both (its cpu stall and load).\n\n";

// `reply`, headed by the legend of the report `words` ask (`task-time ...`, `sampler report ...`): on stderr where `parsed`, or the
// report is JSON, so that what reads it still can. A failed or empty reply is left as it is.
#[must_use]
pub fn headed(words: &[String], parsed: bool, mut reply: Reply) -> Reply {
    if reply.code != 0 || reply.stdout.is_empty() {
        return reply;
    }
    let first = words.first().map_or("", String::as_str);
    let pair = words.get(1).map(|w| legend(&format!("{first} {w}")));
    let said = pair
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| legend(first));
    // a time moves with the machine's load too, so a report that states none of it says what prints it
    let bare = !said.is_empty() && first != "sampler" && !reply.stdout.contains("The machine");
    let said = if bare { said + LOAD } else { said };
    if parsed || reply.stdout.starts_with(['{', '[']) {
        reply.stderr.insert_str(0, &said);
    } else {
        reply.stdout.insert_str(0, &said);
    }
    reply
}

// What each of `spans` held the clock for: each second goes once, to the span over it that ends last, which is the one a caller of
// several at once waited on. Their sum is the time any of them ran.
#[must_use]
pub fn waited(spans: &[(f64, f64)]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..spans.len()).collect();
    order.sort_by(|&a, &b| spans[b].1.total_cmp(&spans[a].1).then(a.cmp(&b)));
    // from the last end back: a span holds its part before the earliest start of those that end after it
    let mut out = vec![0.0; spans.len()];
    let mut from = f64::INFINITY;
    for i in order {
        let (a, b) = spans[i];
        out[i] = (b.min(from) - a).max(0.0);
        from = from.min(a);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(words: &[&str], parsed: bool, (stdout, code): (&str, i32)) -> (String, String) {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        let reply = crate::measure::reply(stdout.to_owned(), "e".to_owned(), code);
        let r = headed(&words, parsed, reply);
        (r.stdout, r.stderr)
    }

    // Asserts GATE_TIME_ATTRIBUTED.blocking_told_apart.
    #[test]
    fn a_report_is_headed_by_what_each_of_its_figures_is() {
        let (out, err) = asked(&["where-time", "451"], false, ("| task |\n", 0));
        let want = "Which minutes block (never add one kind to another):\n\
            - the work waits on it: the first table (the sessions' own clock) and the critical path\n\
            - runs beside the work, or overlaps: agent minutes, and the runs table's minutes and background\n\n";
        let want = &(want.to_owned() + LOAD + "| task |\n");
        assert_eq!((out.as_str(), err.as_str()), (want.as_str(), "e"));
        // a page that says it, or that is the load itself, is not told to
        let has = asked(&["compare"], false, ("The machine before: x", 0)).0;
        let is = asked(&["sampler", "report"], false, ("x", 0)).0;
        assert!(!has.contains(LOAD) && !is.contains(LOAD));
        // a report of two words, and the same first word asking something else
        let two = asked(&["sampler", "report"], false, ("x", 0)).0;
        assert!(two.contains("- not measured whether the work waits: every figure"));
        assert_eq!(asked(&["sampler", "status"], false, ("x", 0)).0, "x");
    }

    #[test]
    fn what_a_program_reads_is_left_whole() {
        for (parsed, text) in [(false, "{\"hours\": 1}"), (false, "[]"), (true, "3 min")] {
            let (out, err) = asked(&["review-yield"], parsed, (text, 0));
            assert_eq!(out, text);
            assert!(err.starts_with("Which minutes block") && err.ends_with('e'));
        }
        let left = |words: &[&str], of| asked(words, false, of).0;
        assert_eq!(left(&["census"], ("x", 2)), "x");
        assert_eq!(left(&["census"], ("", 0)), "");
        assert_eq!(left(&[], ("x", 0)), "x");
    }

    #[test]
    fn each_second_goes_to_the_span_that_ends_last() {
        // two side by side, one inside another, one alone after a gap
        let spans = [
            (0.0, 10.0),
            (0.0, 30.0),
            (20.0, 40.0),
            (25.0, 35.0),
            (50.0, 60.0),
        ];
        assert_eq!(waited(&spans), [0.0, 20.0, 20.0, 0.0, 10.0]);
        // the same end: the first of them holds it, the other what came before
        assert_eq!(waited(&[(5.0, 10.0), (0.0, 10.0)]), [5.0, 5.0]);
        assert!(waited(&[]).is_empty());
    }
}
