// A BUILDER'S TIMED TRIALS TAKE 10 MINUTES IN ALL, AND NO MORE. The list for speed-ups says so, and S1111's builder had read it: under twice
// as much load as the machine has cores it timed three versions for 52 minutes, a build made for the timing among them, and `make how-sure`
// answered CANNOT TELL on every pair. Each trial was short enough by itself. So the minutes are added up here, from the builder's own
// transcript, and the first trial after the 10 is refused.
//
// A TRIAL is a Bash call that holds a timing form ([`FORM`]) or runs a script that an earlier call wrote with one, by a heredoc or the Write
// tool. A call that also runs one of the builder's own slow checks (`last_run_hooks::SLOW`) is that check's and no trial. Not seen: a script
// changed into a trial by `sed`, and a build for a trial in a call that times nothing.
//
// A REPLAY over past cases is held to the same 10 minutes (S2453): S2086's builder waited 28 on two replays of all 535 changes to a
// `spec.md`, 357 of them judged within 6. It is known by its script's name, one that holds `replay`: a script that asks past cases looks like any other.
//
// A WAIT IS COUNTED TOO, `tail --pid` on a script known for either: both kinds run in the background and are waited on there.
//
// WHO IS HELD, by the task file's `type` ([`held`]): a speed-up's builder to its trials and replays together, any other to its replays
// alone, a measurement's to neither, since such runs are its job. The escape, recorded: [`TOKEN`] in the command.

use std::collections::BTreeSet;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

use serde_json::Value;

use l7r_base::make::invoked;
use l7r_base::state::field;
use l7r_records::features::{spec_dir, task_file};
use l7r_text::regex::{build, Lazy};
use l7r_text::shape::{strip_heredocs, strip_quotes};

use crate::guards::last_run_hooks::SLOW;

// The escape's token, in a Bash command.
pub(crate) const TOKEN: &str = "TRIAL_OK";

// What the name of a replay's script holds.
const REPLAY: &str = "replay";

// PROCESS: GUESS
// The minutes a builder's trials and replays may have taken before the next is refused; `docs/process/question-lists/speed-ups.md`, question 8, names it.
pub(crate) const MOST_MIN: f64 = 10.0;

static FORM: Lazy = Lazy::new(
    |t| {
        ["time", "TIMEFORMAT", "hyperfine", "perf_counter"]
            .iter()
            .any(|w| t.contains(w))
    },
    || {
        build(r"(?m)(?:^|[;&|({])[ \t]*(?:\S*/)?time[ \t]+[^\s=]|\bTIMEFORMAT=|(?:^|[;&|({])[ \t]*hyperfine[ \t]|perf_counter\(")
            .expect("the timing pattern")
    },
);
// A file written by a heredoc: its path, the heredoc's word and its text.
static WROTE: Lazy = Lazy::new(
    |t| t.contains("<<"),
    || {
        build(r#"(?s)\b(?:cat|tee)[ \t]*>?>?[ \t]*([^\s;&|<>]+)[ \t]*<<-?[ \t]*['"]?(\w+)['"]?\n(.*?)\n\2(?:\n|$)"#)
            .expect("the written file's pattern")
    },
);
// What stands before a script that is run and not only named: a command's start, an interpreter, `timeout <n>`, `time`, an assignment.
static RUN: Lazy = Lazy::new(
    |_| true,
    || {
        build(r"(?:(?:^|[;&|({=])|\b(?:bash|sh|perl|python3?|do|then|time)(?:[ \t]+-\S+)*|\btimeout(?:[ \t]+-\S+)*[ \t]+\w+|(?:^|[\s;])\w+=\S*)[ \t]*$")
            .expect("the run script's pattern")
    },
);

// A wait on a process by its pid.
static WAIT: Lazy = Lazy::new(
    |t| t.contains("--pid"),
    || build(r"\btail\b[^|;&\n]*--pid").expect("the wait's pattern"),
);

// What a builder's minutes are added up of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Held {
    // timed trials, and replays with them
    Trials,
    Replays,
}

// What the builder of `tasks` (`T06,T07`) of `feature` is held to, by the `type` of each one's file in the tree `home`: its trials where one
// is a speed-up, else its replays. None where every one is a measurement or has no file there.
pub(crate) fn held(home: &Path, feature: &str, tasks: &str) -> Option<Held> {
    let dirs = spec_dir::matching(home, feature);
    let files = dirs.iter().flat_map(|d| {
        tasks.split(',').flat_map(|t| {
            [
                d.join(format!("{t}.md")),
                d.join(format!("tasks/F{feature}.{t}.md")),
            ]
        })
    });
    let kinds = files
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .filter_map(|text| {
            let fields = task_file::split(&text).map(|(f, _)| f).unwrap_or_default();
            let kind = |w: &str| {
                fields
                    .iter()
                    .any(|(k, v)| *k == task_file::TYPE && v.contains(w))
            };
            (!kind("Measurement")).then(|| kind("Speed-up"))
        });
    let speed_up = kinds.reduce(|a, b| a || b)?;
    Some(if speed_up {
        Held::Trials
    } else {
        Held::Replays
    })
}

// Whether `body` runs the script at `path`.
fn runs(body: &str, path: &str) -> bool {
    body.match_indices(path).any(|(at, _)| {
        let line = body[..at].rfind('\n').map_or(0, |n| n + 1);
        let ends = body[at + path.len()..]
            .starts_with(|c: char| !c.is_whitespace() && !";&|)".contains(c));
        !ends && RUN.is_match(&body[line..at])
    })
}

// Whether `text` waits by its pid on the script at `path`, or on one named a replay. A `pgrep` pattern is read without the brackets that
// keep it from finding itself (`tria[l].sh`).
fn waits(text: &str, path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    WAIT.is_match(text) && text.replace(['[', ']', '\\'], "").contains(name)
}

// Keeps the script `text` written at `path` where `held` counts its runs.
fn keep(scripts: &mut BTreeSet<String>, held: Held, path: &str, text: &str) {
    let name = path.rsplit('/').next().unwrap_or_default();
    if name.contains(REPLAY) || (held == Held::Trials && FORM.is_match(text)) {
        scripts.insert(path.to_owned());
    }
}

// Whether `cmd` is a trial or a replay that `held` counts, or a wait on one, the scripts of such written so far in `scripts`; those it
// writes itself are added.
fn counts(cmd: &str, held: Held, scripts: &mut BTreeSet<String>) -> bool {
    for wrote in WROTE.captures_iter(cmd).map_while(Result::ok) {
        keep(scripts, held, &wrote[1], &wrote[3]);
    }
    if invoked(cmd).iter().any(|t| SLOW.contains(&t.as_str())) {
        return false;
    }
    let text = strip_heredocs(cmd);
    let body = strip_quotes(&text);
    (held == Held::Trials && FORM.is_match(&body))
        || waits(&text, REPLAY)
        || scripts.iter().any(|p| runs(&body, p) || waits(&text, p))
}

// Whether `cmd` could be a trial, a replay or a wait on one: where it times nothing, names no script and waits on no pid, neither the task's
// file nor the transcript is read.
pub(crate) fn may_count(cmd: &str) -> bool {
    FORM.is_match(cmd)
        || WAIT.is_match(cmd)
        || [".sh", ".py", ".pl"].iter().any(|e| cmd.contains(e))
}

// The minutes the builder of the transcript `own` has waited on what `held` counts, where `cmd` is one more; None where it is none. Calls open
// at the same time are counted once.
pub(crate) fn minutes(own: &Path, held: Held, cmd: &str) -> Option<f64> {
    let rows = BufReader::new(std::fs::File::open(own).ok()?);
    let (mut scripts, mut open, mut spans) = (BTreeSet::new(), Vec::new(), Vec::new());
    for line in rows.lines().map_while(Result::ok) {
        if !line.contains("\"tool_use\"") && (open.is_empty() || !line.contains("\"tool_result\""))
        {
            continue;
        }
        let row: Value = serde_json::from_str(&line).unwrap_or_default();
        let Some(at) = l7r_os::iso::parse(field(&row, "timestamp")) else {
            continue;
        };
        let content = row.pointer("/message/content").and_then(Value::as_array);
        for part in content.into_iter().flatten() {
            let (id, input) = (field(part, "id"), &part["input"]);
            keep(
                &mut scripts,
                held,
                field(input, "file_path"),
                field(input, "content"),
            );
            if counts(field(input, "command"), held, &mut scripts) {
                open.push((id.to_owned(), at));
            }
            let of = field(part, "tool_use_id");
            if let Some(n) = open.iter().position(|(id, _)| id == of) {
                spans.push((open.remove(n).1, at));
            }
        }
    }
    counts(cmd, held, &mut scripts).then(|| joined(spans) / 60.0)
}

// The seconds that `spans` cover.
fn joined(mut spans: Vec<(f64, f64)>) -> f64 {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut sum, mut end) = (0.0, 0.0_f64);
    for (from, to) in spans {
        sum += (to - from.max(end)).max(0.0);
        end = end.max(to);
    }
    sum
}

// The refusal of `who`'s next call that `held` counts, `spent` minutes in.
pub(crate) fn refusal(who: &str, held: Held, spent: f64) -> String {
    let pass = format!(
        "{TOKEN}=\"<reason>\" in the command, the reason two words or more and eight characters."
    );
    if held == Held::Replays {
        return format!(
            "BLOCKED (builder-confine): {who} has waited {spent:.0} minutes on replays over past cases, and {MOST_MIN:.0} is the most for all of a task's together.\n\nDecide on the cases judged so far, and say in the section or report how many of how many they are. Need the rest? Leave it running and do the plan section and the tests meanwhile, then read its output without waiting. Need another replay? Name a sample of the cases first, and have one process judge them all, not a start for each.\n\nNo replay, or one the change cannot be decided without: {pass}"
        );
    }
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let load = load.split(' ').next().unwrap_or_default();
    let cores = std::thread::available_parallelism().map_or(0, usize::from);
    format!(
        "BLOCKED (builder-confine): {who} has waited {spent:.0} minutes on timed trials and replays, and {MOST_MIN:.0} is the most for all of a task's together, builds made for them and trials of processor seconds too. The load is {load} on {cores} cores.\n\nDecide on the counts and figures you have, and hand in `not timed: <the load, or the minutes>`, the figure left to the change's `looks` trigger or a task of its own.\n\nNo trial, or one the change cannot be decided without: {pass}"
    )
}
