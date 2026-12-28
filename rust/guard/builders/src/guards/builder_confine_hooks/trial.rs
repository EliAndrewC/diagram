// A BUILDER'S TIMED TRIALS TAKE 10 MINUTES IN ALL, AND NO MORE. The list for speed-ups says so, and S1111's builder had read it: under twice
// as much load as the machine has cores it timed three versions for 52 minutes, a build made for the timing among them, and `make how-sure`
// answered CANNOT TELL on every pair. Each trial was short enough by itself. So the minutes are added up here, from the builder's own
// transcript, and the first trial after the 10 is refused.
//
// A TRIAL is a Bash call that holds a timing form ([`FORM`]) or runs a script that an earlier call wrote with one, by a heredoc or the Write
// tool. A call that also runs one of the builder's own slow checks (`last_run_hooks::SLOW`) is that check's and no trial. Not seen: a script
// changed into a trial by `sed`, the minutes of a trial put in the background, and a build for a trial in a call that times nothing.
//
// ONLY THE BUILDER OF A SPEED-UP IS HELD TO IT, by its task file's `type` ([`on_speed_up`]): the rule is about a trial of a speed-up, and a
// measurement's job is timing, or a run of some minutes that it times in passing. The escape, recorded: [`TOKEN`] in the command.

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

// PROCESS: GUESS
// The minutes a builder's trials may have taken before the next is refused; `docs/process/question-lists/speed-ups.md`, question 8, names it.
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
        build(r"(?:(?:^|[;&|({=])|\b(?:bash|sh|python3?|do|then|time)(?:[ \t]+-\S+)*|\btimeout(?:[ \t]+-\S+)*[ \t]+\w+|(?:^|[\s;])\w+=\S*)[ \t]*$")
            .expect("the run script's pattern")
    },
);

// Whether one of `tasks` (`T06,T07`) of `feature` is a speed-up, by the `type` of its file in the tree `home`. A task that is a measurement
// too is none, nor is one whose file is not there.
pub(crate) fn on_speed_up(home: &Path, feature: &str, tasks: &str) -> bool {
    let dirs = spec_dir::matching(home, feature);
    let files = dirs.iter().flat_map(|d| {
        tasks.split(',').flat_map(|t| {
            [
                d.join(format!("{t}.md")),
                d.join(format!("tasks/F{feature}.{t}.md")),
            ]
        })
    });
    files
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .any(|text| {
            let fields = task_file::split(&text).map(|(f, _)| f).unwrap_or_default();
            fields.iter().any(|(k, v)| {
                *k == task_file::TYPE && v.contains("Speed-up") && !v.contains("Measurement")
            })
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

// Whether `cmd` is a trial, the timing scripts written so far in `scripts`; those it writes itself are added.
fn is_trial(cmd: &str, scripts: &mut BTreeSet<String>) -> bool {
    for wrote in WROTE.captures_iter(cmd).map_while(Result::ok) {
        if FORM.is_match(&wrote[3]) {
            scripts.insert(wrote[1].to_owned());
        }
    }
    if invoked(cmd).iter().any(|t| SLOW.contains(&t.as_str())) {
        return false;
    }
    let body = strip_quotes(&strip_heredocs(cmd));
    FORM.is_match(&body) || scripts.iter().any(|p| runs(&body, p))
}

// The minutes the builder of the transcript `own` has waited on trials, where `cmd` is one more; None where it is none. Trials open at the
// same time are counted once.
pub(crate) fn minutes(own: &Path, cmd: &str) -> Option<f64> {
    // no timing word and no script: the transcript is not read
    if !FORM.is_match(cmd) && !cmd.contains(".sh") && !cmd.contains(".py") {
        return None;
    }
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
            if FORM.is_match(field(input, "content")) {
                scripts.insert(field(input, "file_path").to_owned());
            }
            if is_trial(field(input, "command"), &mut scripts) {
                open.push((id.to_owned(), at));
            }
            let of = field(part, "tool_use_id");
            if let Some(n) = open.iter().position(|(id, _)| id == of) {
                spans.push((open.remove(n).1, at));
            }
        }
    }
    is_trial(cmd, &mut scripts).then(|| joined(spans) / 60.0)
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

// The refusal of `who`'s next trial, `spent` minutes in.
pub(crate) fn refusal(who: &str, spent: f64) -> String {
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let load = load.split(' ').next().unwrap_or_default();
    let cores = std::thread::available_parallelism().map_or(0, usize::from);
    format!(
        "BLOCKED (builder-confine): {who} has waited {spent:.0} minutes on timed trials, and {MOST_MIN:.0} is the most for all of a task's together, builds made for them and trials of processor seconds too. The load is {load} on {cores} cores.\n\nDecide on the counts and figures you have, and hand in `not timed: <the load, or the minutes>`, the figure left to the change's `looks` trigger or a task of its own.\n\nNo trial, or one the change cannot be decided without: {TOKEN}=\"<reason>\" in the command, the reason two words or more and eight characters."
    )
}
