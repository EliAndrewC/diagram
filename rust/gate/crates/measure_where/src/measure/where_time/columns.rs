// `make where-time`'s columns: every Bash run of a window booked by its `make` target through the guard's one category table, its
// phases split from the `Phase` lines it holds, its end read where the session learned it. A run is booked by its target and not by
// the category the event log wrote with it, so that a past log follows the table as it is now.
//
// The runs table books each Bash call of every session and agent, foreground from its `PreToolUse` to its `PostToolUse`, background
// from its launch to its end, under the task its line names, by [`line_bucket`]. It is needed because the tests run in the
// builders, between the main session's turns, where the critical path (`where_time::tables`) shows only a wait. Runs overlap, so
// its minutes are machine minutes beside the wall clock, never part of it.
//
// A background run ends when its notice was queued, seconds after the run ended: the main transcript's `queue-operation` `enqueue`
// row naming its `<tool-use-id>`. The `BgEnd` line's own time is when the notice reached the session, which can be minutes later in
// the middle of a turn, so it is only the next choice. After it come a subagent's `queued_command` attachment, the `TaskStop` call
// that stopped the run ([`stopped`]), and the first stop line listing the session's background tasks that leaves it out
// ([`dropped`]). With none of these the run is open to the window's end, never zero.
//
// Compile is the union of the `build`, `cover-build` and `tool-build` phase spans a run holds, less the build-slot waits inside
// them, whatever the run: a `make land` compiles too. The rest of the run stays its own bucket. A phase is tied to the run of its
// session whose span holds it and whose target is the phase's `make`, or whose task is the phase's `task`, because a phase's `make`
// names the outermost make it saw and often matches no run's target. Among several, the one of its target, then of its task, then
// the one started last: a builder waiting on the run lock holds a span that another builder's phases fall inside. A phase that runs on
// over several calls of its own check is cut over them (`ran::spread`). A phase tied to
// none is counted as loose, but for those that `ran::tie` books, lists or leaves out, as its comments say.
//
// A landing is booked land however it is launched: a call running several targets (its line's `makes`) is booked by the first of
// them in [`PRECEDENCE`], and a phase ties to a run that runs its `make` at all. Landings are often launched behind review targets
// (`make claims-owed ...; make land`), and by their first target they would be review. A landing's `gate` and `cohort` phases
// (never its `end`, the whole landing) are split out as gate, less every category before it in [`PHASE_COLUMNS`].

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::make::DEFAULT_GOAL;
use l7r_event_log::guards::event_log_hooks::bucket_of;
use serde_json::Value;

use super::super::events::{
    cmp_f, fixed, get, is, names, or_s, re, t_of, ts, Event, Raised, Tally, Word,
};
use super::super::feature_report::tables::OLD_FEATURE_STEP;
use super::super::lean;
use super::super::shared::program;
use super::task_at;

// The runs table's buckets, in the guard's table's order, compile after tests, the hook suites and map generation after it.
pub const RUN_COLUMNS: [&str; 11] = [
    "tests",
    "compile",
    // a wait on a build slot is split out of its run as compile is, so it needs a column here for its seconds to count in the
    // minutes
    SLOT_WAIT,
    "hook suites",
    "map generation",
    "gate",
    "land",
    "review",
    "docs",
    "feature step",
    "other",
];
// The runs table's column of the background minutes, already in their buckets.
pub const BACKGROUND: &str = "in the background";

static TOOL_USE: LazyLock<Regex> =
    LazyLock::new(|| re(r"<tool-use-id>(toolu_[A-Za-z0-9_-]+)</tool-use-id>"));

// A line's frozen `cat` read as a table bucket, for a line with no `make`: a past log's `quick test` and `test file` are tests.
#[must_use]
pub fn cat_bucket(cat: &str) -> &'static str {
    match cat {
        "tests" | "quick test" | "test file" => "tests",
        "gate" => "gate",
        "land" => "land",
        "review" => "review",
        "docs" => "docs",
        "feature step" | OLD_FEATURE_STEP => "feature step",
        _ => "other",
    }
}

// A line's make target, a make with no goal (`l7r_base::make::invoked`'s `.DEFAULT_GOAL`) read as the Makefile's default goal.
#[must_use]
pub fn target<'a>(make: &'a str, goal: &'a str) -> &'a str {
    if make == DEFAULT_GOAL && !goal.is_empty() {
        goal
    } else {
        make
    }
}

// Which bucket a call running several targets is booked by, in order of precedence: a landing launched `make claims-owed ...; make
// ledger-owed; make land` is a landing, and a `make decide ... && make quick` is its tests.
pub const PRECEDENCE: [&str; 7] = [
    "land",
    "gate",
    "tests",
    "review",
    "docs",
    "feature step",
    "other",
];

// A line's make targets: its `makes` when it runs several, else its `make`; each [`target`]ed.
fn targets_of(e: &Event, goal: &str) -> Vec<String> {
    let all: Vec<String> = match get(e, "makes") {
        Value::Array(list) => list
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        _ => vec![or_s(e, "make")],
    };
    all.iter()
        .filter(|m| !m.is_empty())
        .map(|m| target(m, goal).to_owned())
        .collect()
}

// The bucket of a tool line: its make targets through the guard's table, the first in [`PRECEDENCE`]; else the `cat` the log wrote.
#[must_use]
pub fn line_bucket(e: &Event, goal: &str) -> &'static str {
    let buckets: Vec<&str> = targets_of(e, goal).iter().map(|m| bucket_of(m)).collect();
    if buckets.is_empty() {
        return cat_bucket(&or_s(e, "cat"));
    }
    PRECEDENCE
        .iter()
        .find(|b| buckets.contains(b))
        .copied()
        .unwrap_or("other")
}

// The Makefile's default goal as GNU make finds it: a `.DEFAULT_GOAL` it sets, else the first target of its first rule that does not
// start with a dot. A recipe or continuation line (leading whitespace), a comment, an assignment and a line naming a variable are no rule.
#[must_use]
pub fn default_goal(makefile: &str) -> String {
    let mut first = String::new();
    for line in makefile.lines() {
        if let Some(rest) = line.strip_prefix(".DEFAULT_GOAL") {
            let value = rest.trim_start().trim_start_matches([':', '?', '=']).trim();
            if !value.is_empty() {
                return value.to_owned();
            }
        }
        if !first.is_empty() || line.starts_with(char::is_whitespace) || line.starts_with('#') {
            continue;
        }
        let Some((head, tail)) = line.split_once(':') else {
            continue;
        };
        if head.contains(['=', '$']) || tail.starts_with('=') {
            continue;
        }
        if let Some(t) = head.split_whitespace().find(|t| !t.starts_with('.')) {
            t.clone_into(&mut first);
        }
    }
    first
}

// A main transcript's `queue-operation` `enqueue` rows naming a `<tool-use-id>` into `out`: tool-use id -> when it queued its run's
// notice, the first kept. A row that is no JSON, or names no time, is skipped: a transcript the session is still writing can end on
// half a row. `lines` are those [`marked::lines`] marks; the rows wanted are marked [`marked::ENQUEUE`].
fn enqueue_rows(lines: &[(&str, u8)], out: &mut HashMap<String, f64>) {
    for line in marked::of(lines, marked::ENQUEUE) {
        let Ok(Value::Object(row)) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let of = |k: &str| row.get(k).and_then(Value::as_str);
        let (Some(content), Some(at)) = (of("content"), of("timestamp").and_then(|t| ts(t).ok()))
        else {
            continue;
        };
        if of("type") != Some("queue-operation") {
            continue;
        }
        if let Ok(Some(c)) = TOOL_USE.captures(content) {
            out.entry(c[1].to_owned()).or_insert(at);
        }
    }
}

// `TaskStop` call id -> the background task it stopped, from each session's transcript and its subagents'
// (`<projects>/*/<sid>.jsonl`, `<projects>/*/<sid>/subagents/*.jsonl`). A stopped run sends no notice, so without this it would be
// booked open to the window's end. `KillShell` is another name of the tool.
#[must_use]
pub fn stopped(sids: &[String], projects: &Path) -> HashMap<String, String> {
    read_subagents(sids, projects, (f64::MIN, f64::MAX)).stopped
}

#[cfg(test)]
thread_local! {
    // Each transcript's reads in this thread, a test's count of what the readers re-read.
    pub static READS: std::cell::RefCell<HashMap<std::path::PathBuf, usize>> = std::cell::RefCell::default();
}

// The slack before the window, seconds. A transcript last written more than this before the window's start is not read, since those
// are often most of the gigabytes there are and hold nothing a report of the window reads: its usage rows are before the window,
// and a run of the window has its `Bash` call, its notice and any `TaskStop` of it written at or after its start, the call seconds
// before the start's hook line. GUESS, a knob: an hour is far past those seconds.
const SLACK_S: f64 = 3600.0;

// Whether `path` was last written before `lo` less [`SLACK_S`]; never for an unbounded window or a time the file system cannot give.
fn before(path: &Path, lo: f64) -> bool {
    let modified = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    lo > f64::MIN && modified.is_some_and(|d| d.as_secs_f64() < lo - SLACK_S)
}

// How much of a transcript is held at once. The longest are hundreds of megabytes and a row a few kilobytes; a row longer than this is
// held whole all the same. GUESS, a knob.
// PROCESS: NONE
const PIECE: usize = 1 << 20;

// The text of the transcript at `path` given to `each` in pieces of about `piece` bytes, each ending where a line does; an empty one is
// given once, as an empty text. One that cannot be opened is not given at all, and one that cannot be read on ends there; invalid UTF-8
// is replaced. Each transcript read is counted in a test ([`READS`]).
fn pieces(path: &Path, piece: usize, each: &mut dyn FnMut(&str)) {
    let Ok(mut file) = std::fs::File::open(path).map(BufReader::new) else {
        return;
    };
    #[cfg(test)]
    READS.with(|r| *r.borrow_mut().entry(path.to_path_buf()).or_default() += 1);
    let mut held = Vec::with_capacity(piece);
    loop {
        let more = file.read_until(b'\n', &mut held).unwrap_or(0) > 0;
        if !more || held.len() >= piece {
            each(&String::from_utf8_lossy(&held));
            held.clear();
        }
        if !more {
            return;
        }
    }
}

// What [`read_subagents`] reads of the transcripts.
#[derive(Debug, Default)]
pub struct Subagents {
    // tool-use id -> when the main transcript queued its run's notice ([`enqueue_rows`]).
    pub enqueued: HashMap<String, f64>,
    // [`stopped`]'s map.
    pub stopped: HashMap<String, String>,
    // tool-use id -> when a subagent's background run's notice was queued.
    pub queued: HashMap<String, f64>,
    // agent id -> its tokens inside the window (`spent::tokens`).
    pub tokens: HashMap<String, spent::Tok>,
    // agent id -> its model calls inside the window, each message id once.
    pub calls: HashMap<String, usize>,
    // session id -> its own model calls inside the window, each its time, tokens and tool calls, in time order.
    pub session: HashMap<String, Vec<spent::Call>>,
    // agent id -> its model calls and their tokens by model.
    pub models: HashMap<String, spent::Models>,
    // agent id -> each model call's time, tokens and model, in time order.
    pub timed: HashMap<String, Vec<(f64, spent::Tok, Word)>>,
    // tool-use id -> a Bash call's command, the session's and its subagents', as [`program::kept`] cuts it: a call running no make target
    // is listed by its program, and the event log keeps no command.
    pub commands: HashMap<Word, Word>,
}

// What one line of a transcript that names a tool says: when a background run's notice was queued, a `Bash` call's command, and the
// background task that a `TaskStop` stopped. It is read for these fields alone, because a tool result's text is long: it is scanned, never
// built.
fn tool_line(
    line: &str,
    queued: &mut HashMap<String, f64>,
    commands: &mut HashMap<Word, Word>,
    stopped: &mut HashMap<String, String>,
) {
    let Some(row) = lean::tool_row(line) else {
        return;
    };
    if let (Some("queued_command"), Some(prompt), Some(Ok(at))) =
        (row.kind.get(), row.prompt.get(), row.at.get().map(ts))
    {
        if let Ok(Some(c)) = TOOL_USE.captures(prompt) {
            queued.entry(c[1].to_owned()).or_insert(at);
        }
    }
    for b in &row.blocks {
        if let (Some("Bash"), Some(id), Some(cmd)) = (b.name.get(), b.id.get(), b.command.get()) {
            commands.insert(id.into(), program::kept(cmd).into());
            continue;
        }
        if let (Some(id), Some(task)) = (b.id.get(), b.task_id.get().or_else(|| b.shell_id.get())) {
            stopped.insert(id.to_owned(), task.to_owned());
        }
    }
}

// Everything the reports read of the transcripts, in one pass, so that each is read once a report; one last written before `window`
// is not read at all ([`SLACK_S`]).
//
// A subagent's background run is ended by `queued`: the `queued_command` attachment of its transcript naming its `<tool-use-id>`,
// the first kept. A subagent has no prompt line and its session's transcript no enqueue row for it, so without this a builder's
// background run would be open to the window's end. The attachment's time was measured to be within 30 ms of the run's end.
#[must_use]
pub fn read_subagents(sids: &[String], projects: &Path, window: (f64, f64)) -> Subagents {
    let (mut out, mut queued, mut commands) = (HashMap::new(), HashMap::new(), HashMap::new());
    let mut enqueued = HashMap::new();
    let mut tokens = spent::Tokens::default();
    for sid in sids {
        for project in names(projects) {
            let dir = projects.join(&project);
            let subs = dir.join(sid).join("subagents");
            let mut files = vec![dir.join(format!("{sid}.jsonl"))];
            files.extend(names(&subs).into_iter().map(|n| subs.join(n)));
            for (i, path) in files.into_iter().enumerate() {
                // a transcript last written before the window is not read, its agent or session still named with no calls
                if before(&path, window.0) {
                    tokens.read(&path, "", window);
                    continue;
                }
                // a piece at a time: what one piece says of a call or a message is kept in the maps the next adds to
                pieces(&path, PIECE, &mut |text| {
                    // each line holding a word read for, found in one pass and cut once
                    let lines = marked::lines(text);
                    tokens.read_marked(&path, &lines, window);
                    if i == 0 {
                        enqueue_rows(&lines, &mut enqueued);
                    }
                    for line in marked::of(&lines, marked::TOOL) {
                        tool_line(line, &mut queued, &mut commands, &mut out);
                    }
                });
            }
        }
    }
    Subagents {
        enqueued,
        stopped: out,
        queued,
        calls: tokens.calls(),
        session: tokens.session(),
        models: tokens.models(),
        tokens: tokens.sums(),
        timed: tokens.timed(),
        commands,
    }
}

// One Bash run.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    // Its tool-use id.
    pub id: Word,
    // Its start: the `PreToolUse` line's time.
    pub t0: f64,
    // Its end: its `PostToolUse`, or a background run's end as the opening comment finds it, else the window's end.
    pub t1: f64,
    // Its session.
    pub sid: Word,
    // The subagent whose call it is, empty for the session's own.
    pub by: Word,
    // Its background task id, empty for a foreground run.
    pub bg_id: Word,
    // Its make targets, every one it runs ([`targets_of`]), the default goal for a goal-less make.
    pub makes: Vec<String>,
    // Its bucket ([`line_bucket`]).
    pub bucket: &'static str,
    // The task its line names, else the mark at its start.
    pub task: Word,
    // Whether it ran in the background.
    pub bg: bool,
    // Whether no end was found: booked open to the window's end.
    pub open: bool,
    // The phases it holds, by category ([`Split`]).
    pub split: Split,
    // Whether it failed: a foreground run's end a `PostToolUseFailure`, a background run's `BgEnd` a non-zero `exit`.
    pub failed: bool,
    // The tree a `make carry` carried into, its directory's name, read from its own `overlap` line's `clone` ([`carry_trees`]);
    // empty for any other run, and for a carry that wrote none (refused before it carried).
    pub tree: Word,
}

impl Run {
    // Its seconds compiling.
    #[must_use]
    pub fn compile_s(&self) -> f64 {
        overlap(self.split.spans("compile"), self.t0, self.t1)
    }

    // Its seconds in a landing's gate, less every category before it in [`PHASE_COLUMNS`].
    #[must_use]
    pub fn gate_s(&self) -> f64 {
        overlap(self.split.spans("gate"), self.t0, self.t1)
    }
}

// The time a compiling cargo call waited for one of the machine's build slots: a category of its own, so that `make task-time`
// shows what the slot costs beside the compile it spreads out.
pub const SLOT_WAIT: &str = "waiting on a build slot";

// The scratch holds whose lines carry no `scratch` mark, and so read like real waits: (the tree's name, the first and last start,
// UTC). The one known is a measurement's own scripted hold, whose four waits are the only `slot-wait` lines of that tree and span.
const KNOWN_SCRATCH: [(&str, &str, &str); 1] = [(
    "diagram-backlog-t270",
    "2026-11-27T01:48:50Z",
    "2026-11-27T02:01:30Z",
)];

// A `slot-wait` line that a measurement's own scripted hold wrote: marked `"scratch": true` by the writer (`rustc/slot.rs`), or one
// of [`KNOWN_SCRATCH`]. Such a wait is booked to no category, neither waiting nor the compile whose span holds it, so its seconds
// are its run's own; the runs table's note and the task time breakdown's footnote count it.
#[must_use]
pub fn scratch_wait(p: &Event) -> bool {
    if !(is(p, "src", "rust") && is(p, "step", "slot-wait")) {
        return false;
    }
    if matches!(get(p, "scratch"), Value::Bool(true)) {
        return true;
    }
    let (tree, t0) = (or_s(p, "clone"), or_s(p, "t0"));
    let name = Path::new(&tree).file_name().unwrap_or_default();
    KNOWN_SCRATCH.iter().any(|(n, lo, hi)| {
        name == *n
            && ts(&t0).is_ok_and(|t| ts(lo).is_ok_and(|a| a <= t) && ts(hi).is_ok_and(|b| t <= b))
    })
}

// The spans of a run's scratch waits, which [`Split::of`] takes out before every category.
const SCRATCH: &str = "a measurement's scratch slot hold";

// PROCESS: GATE_TIME_ATTRIBUTED.compile_by_crate
// The categories a phase is booked to, in order of precedence: a second that two phases hold goes to the earlier one. A wait on a
// build slot is before all, because the step it was part of (a lint, a test build) spans it and is to hold only what ran. Compile
// is next, since a hook suite or a map run that compiles is compiling; then the hook suites and map generation, before the tests
// that hold them; and a landing's gate after all of those.
pub const PHASE_COLUMNS: [&str; 8] = [
    SLOT_WAIT,
    "compile",
    "hook suites",
    "map generation",
    "tests",
    "gate",
    "docs",
    "review",
];

// PROCESS: GATE_TIME_ATTRIBUTED.time_by_piece
// A `Phase` line's category, or None for a step that holds others and is booked by its run (a landing's `end`, `make done`'s
// `static` or `hooks-test`, a lint). A cohort, the gate's seeds and its reference map are map generation, because each rolls maps.
#[must_use]
pub fn category(p: &Event) -> Option<&'static str> {
    let (src, step) = (or_s(p, "src"), or_s(p, "step"));
    Some(match (src.as_str(), step.as_str()) {
        ("rust", "slot-wait") => SLOT_WAIT,
        // a launcher's `tool-build` (`scripts/hooks/lib/build-slot.sh`): the tool a make runs, built on its path
        (_, "build" | "cover-build") | ("rust", "tool-build") => "compile",
        ("rust", "test" | "cover-run")
        | ("quick" | "preflight", _)
        | ("gate", "counters-inert" | "preflight") => "tests",
        ("hooks", _) => "hook suites",
        ("map" | "cohort", _) | ("gate", "seeds" | "reference") => "map generation",
        ("land", "gate" | "cohort") => "gate",
        ("record", _) | ("page-session", "write") => "docs",
        ("page-session", _) => "review",
        _ => return None,
    })
}

// (category, its spans) - one call's phases of one category, the form [`Split`] holds and is built from.
pub type Parts = Vec<(&'static str, Vec<(f64, f64)>)>;

// A call's spans split out of its gap, by category: each category's spans in [`PHASE_COLUMNS`]' order, disjoint from every earlier
// one's and in order.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Split {
    // (category, its spans), in [`PHASE_COLUMNS`]' order.
    pub parts: Parts,
    // Its counted lines ([`ran::kind`]: every compile, unit-test run, coverage run and link heal), a `make task-time` count and
    // listing beside its minutes.
    pub ran: Vec<Ran>,
}

impl Split {
    // Each category's phases, each made disjoint from those of every category before it.
    #[must_use]
    pub fn of(held: &[(&'static str, Vec<(f64, f64)>)]) -> Self {
        // a scratch wait is taken out first and booked to none: its seconds stay the run's own
        let mut taken = union(
            held.iter()
                .filter(|(c, _)| *c == SCRATCH)
                .flat_map(|(_, s)| s.iter().copied())
                .collect(),
        );
        let mut parts = Vec::new();
        for col in PHASE_COLUMNS {
            let spans: Vec<(f64, f64)> = held
                .iter()
                .filter(|(c, _)| *c == col)
                .flat_map(|(_, s)| s.iter().copied())
                .collect();
            let own = minus(&union(spans), &taken);
            if own.is_empty() {
                continue;
            }
            taken = union(taken.into_iter().chain(own.iter().copied()).collect());
            parts.push((col, own));
        }
        Self {
            parts,
            ran: Vec::new(),
        }
    }

    // One category's spans, none where it holds none.
    #[must_use]
    pub fn spans(&self, col: &str) -> &[(f64, f64)] {
        self.parts
            .iter()
            .find(|(c, _)| *c == col)
            .map_or(&[], |(_, s)| s.as_slice())
    }

    // Each category's seconds inside `[lo, hi]`, a category with none left out.
    #[must_use]
    pub fn booked(&self, lo: f64, hi: f64) -> Vec<(&'static str, f64)> {
        self.parts
            .iter()
            .map(|(c, s)| (*c, overlap(s, lo, hi)))
            .filter(|(_, x)| *x > 0.0)
            .collect()
    }
}

// The window's runs and what could not be tied to one.
#[derive(Debug, Default)]
pub struct Runs {
    // Every run, in start order.
    pub runs: Vec<Run>,
    // `PreToolUse` Bash lines with no `PostToolUse`: refused by a guard before they ran, or still running when the logs were read;
    // booked as no run.
    pub refused: usize,
    // Phases tied to no run, and their seconds.
    pub loose: (usize, f64),
    // The page sessions' phases (task, category, seconds): a detached runner's, which no Bash run can hold, so they are booked
    // under their task directly and never counted loose.
    pub detached: Vec<(String, &'static str, f64)>,
    // The scratch waits' spans ([`scratch_wait`]), every one read, the reports counting their window's.
    pub scratch: Vec<(f64, f64)>,
    // Every `slot-wait` line's span, whoever wrote it: the total that `make task-time`'s footnote reconciles its booked waits to.
    pub waits: Vec<(f64, f64)>,
    // The `slot-wait` lines' spans tied to no run and to no task, among [`Runs::loose`].
    pub loose_waits: Vec<(f64, f64)>,
    // What no run holds of a `slot-wait` line tied to no one run, under its tree's task at its time ([`ran::spread`]): ((feature,
    // task), its span). Its other seconds are its runs' own.
    pub placed: Vec<((String, String), (f64, f64))>,
}

// What the runs are cut and ended by.
pub struct Window<'a> {
    // The window's end (UTC seconds): `UNTIL=`, else the last line's time.
    pub end: f64,
    // [`Subagents::enqueued`]'s map.
    pub enqueued: &'a HashMap<String, f64>,
    // [`stopped`]'s map.
    pub stopped: &'a HashMap<String, String>,
    // [`read_subagents`]' queued map: a subagent's background run's end.
    pub queued: &'a HashMap<String, f64>,
    // The Makefile's [`default_goal`].
    pub goal: &'a str,
}

// The summed length of `spans` (disjoint) inside `[lo, hi]`.
#[must_use]
pub fn overlap(spans: &[(f64, f64)], lo: f64, hi: f64) -> f64 {
    spans
        .iter()
        .fold(0.0, |n, (a, b)| n + (b.min(hi) - a.max(lo)).max(0.0))
}

#[must_use]
pub fn union(mut spans: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    spans.sort_by(|a, b| cmp_f(a.0, b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (a, b) in spans {
        match out.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

// Every Bash run of `stream` (each session's and agent's) started by the window's end, its end found and clipped there, and the
// phases of `aside` (`load_all`'s set-aside lines) tied to it.
//
// # Errors
//
// A line's time, or a `Phase` line's `t0`/`t1`, that cannot be read.
pub fn runs(
    stream: &[Event],
    aside: &[Event],
    starts: &[(f64, String)],
    w: &Window,
) -> Result<Runs, Raised> {
    // id, read in its line -> its end, its background task id, and whether it failed
    let mut ends: HashMap<&str, (f64, Word, bool)> = HashMap::new();
    for e in stream {
        let failed = is(e, "ev", "PostToolUseFailure");
        if (is(e, "ev", "PostToolUse") || failed) && is(e, "tool", "Bash") {
            ends.entry(e.text("id").unwrap_or_default()).or_insert((
                t_of(e)?,
                or_s(e, "bg").into(),
                failed,
            ));
        }
    }
    let mut bg_ends: HashMap<String, f64> = HashMap::new();
    // a background run's exit, where its notice named one
    let mut bg_failed: HashMap<String, bool> = HashMap::new();
    for e in aside.iter().filter(|e| is(e, "ev", "BgEnd")) {
        bg_ends.entry(or_s(e, "id")).or_insert(t_of(e)?);
        if let Some(code) = get(e, "exit").as_i64() {
            bg_failed.entry(or_s(e, "id")).or_insert(code != 0);
        }
    }
    // background task id -> when a `TaskStop` call stopped it
    let mut stops: HashMap<&str, f64> = HashMap::new();
    for e in stream.iter().filter(|e| is(e, "ev", "PreToolUse")) {
        if let Some(task) = w.stopped.get(&or_s(e, "id")) {
            stops.entry(task.as_str()).or_insert(t_of(e)?);
        }
    }
    // session -> its `Stop` and `SubagentStop` lines that list its background tasks, in time order: when, and the ids they name
    let mut lists: HashMap<String, Vec<(f64, Vec<String>)>> = HashMap::new();
    for e in stream
        .iter()
        .filter(|e| is(e, "ev", "Stop") || is(e, "ev", "SubagentStop"))
    {
        if let Value::Array(list) = get(e, "inflight") {
            let named = list
                .iter()
                .filter_map(|x| x.get("id").and_then(Value::as_str).map(str::to_owned))
                .collect();
            lists
                .entry(or_s(e, "sid"))
                .or_default()
                .push((t_of(e)?, named));
        }
    }
    let mut out = Runs::default();
    // the runs of a week are the most it holds, and a list that grows by doubling holds up to three times its length as it does
    out.runs.reserve_exact(ends.len());
    for e in stream {
        if !(is(e, "ev", "PreToolUse") && is(e, "tool", "Bash")) {
            continue;
        }
        let (id, t0) = (e.word("id"), t_of(e)?);
        if t0 > w.end {
            continue;
        }
        let Some((post, bg_id, post_failed)) = ends.get(id.as_str()) else {
            out.refused += 1;
            continue;
        };
        let bg = !bg_id.is_empty();
        let found = if bg {
            w.enqueued
                .get(id.as_str())
                .or_else(|| bg_ends.get(id.as_str()))
                .or_else(|| w.queued.get(id.as_str()))
                .or_else(|| stops.get(bg_id.as_str()))
                .copied()
                .or_else(|| dropped(&lists, &or_s(e, "sid"), bg_id, *post))
        } else {
            Some(*post)
        };
        let task = or_s(e, "task");
        let failed = if bg {
            bg_failed.get(id.as_str()).copied().unwrap_or(false)
        } else {
            *post_failed
        };
        out.runs.push(Run {
            t0,
            t1: found.unwrap_or(w.end).min(w.end).max(t0),
            sid: or_s(e, "sid").into(),
            by: or_s(e, "by").into(),
            bg_id: *bg_id,
            makes: targets_of(e, w.goal),
            bucket: line_bucket(e, w.goal),
            task: if task.is_empty() {
                task_at(starts, t0).into()
            } else {
                task.into()
            },
            bg,
            open: found.is_none(),
            split: Split::default(),
            failed,
            tree: Word::default(),
            id,
        });
    }
    tie(&mut out, aside, starts, w.end)?;
    carry_trees(&mut out, aside)?;
    Ok(out)
}

// Each `make carry` run's tree: the `clone` of the `overlap` `carry` line its session wrote inside its span, by its directory's
// name. `make task-time` reads a carry beside a gate in flight as held behind it only where this tree is the gate's
// (`task_time::book::gates`): a lane run's gate holds the lane's tree, never the clone a session carries into.
//
// # Errors
//
// A carry line's `t0` or `t1` that cannot be read.
fn carry_trees(out: &mut Runs, aside: &[Event]) -> Result<(), Raised> {
    for p in aside
        .iter()
        .filter(|p| is(p, "ev", "Phase") && is(p, "src", "overlap") && is(p, "step", "carry"))
    {
        let (a, b) = (ts(&or_s(p, "t0"))?, ts(&or_s(p, "t1"))?);
        let sid = or_s(p, "sid");
        if let Some(r) = out.runs.iter_mut().find(|r| {
            r.sid == sid
                && r.tree.is_empty()
                && r.makes.iter().any(|m| m == "carry")
                && r.t0 <= a
                && b <= r.t1
        }) {
            let clone = or_s(p, "clone");
            let name = clone.trim_end_matches('/').rsplit('/').next();
            r.tree = name.unwrap_or("").into();
        }
    }
    Ok(())
}

// When background run `bg_id` of session `sid`, its launch returned at `launched`, is known gone: the first of its session's stop
// lines listing the background tasks, at or after `launched`, that leaves it out. It is the only sign of a shell that died with no
// notice. Counted from the launch's `PostToolUse`, not its `PreToolUse`: the task id exists only once the call returns, so a list
// written between the two cannot name it.
fn dropped(
    lists: &HashMap<String, Vec<(f64, Vec<String>)>>,
    sid: &str,
    bg_id: &str,
    launched: f64,
) -> Option<f64> {
    lists
        .get(sid)?
        .iter()
        .find(|(t, named)| *t >= launched && !named.iter().any(|n| n == bg_id))
        .map(|(t, _)| *t)
}

// `spans` less `cut`, both disjoint and in order.
#[must_use]
pub fn minus(spans: &[(f64, f64)], cut: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for &(mut a, b) in spans {
        for &(c, d) in cut {
            if d <= a || c >= b {
                continue;
            }
            if c > a {
                out.push((a, c));
            }
            a = d;
        }
        if a < b {
            out.push((a, b));
        }
    }
    out
}

// Seconds by task and [`RUN_COLUMNS`] (and [`BACKGROUND`], `runs` the count), tasks in the order first booked.
#[must_use]
pub fn by_task(runs: &Runs) -> Vec<(String, Tally<String>)> {
    let mut rows: Vec<(String, Tally<String>)> = Vec::new();
    for r in &runs.runs {
        let i = rows
            .iter()
            .position(|(k, _)| *k == r.task)
            .unwrap_or_else(|| {
                rows.push((r.task.to_string(), Tally::default()));
                rows.len() - 1
            });
        let row = &mut rows[i].1;
        row.add(&"runs".to_owned(), 1.0);
        let mut split = 0.0;
        for (col, x) in r.split.booked(r.t0, r.t1) {
            row.add(&col.to_owned(), x);
            split += x;
        }
        row.add(&r.bucket.to_owned(), r.t1 - r.t0 - split);
        if r.bg {
            row.add(&BACKGROUND.to_owned(), r.t1 - r.t0);
        }
    }
    for (task, col, secs) in &runs.detached {
        let i = rows.iter().position(|(k, _)| k == task).unwrap_or_else(|| {
            rows.push((task.clone(), Tally::default()));
            rows.len() - 1
        });
        rows[i].1.add(&(*col).to_owned(), *secs);
    }
    for ((_, task), (a, b)) in &runs.placed {
        let i = rows.iter().position(|(k, _)| k == task).unwrap_or_else(|| {
            rows.push((task.clone(), Tally::default()));
            rows.len() - 1
        });
        rows[i].1.add(&SLOT_WAIT.to_owned(), b - a);
    }
    rows
}

// tool-use id -> its run's [`Split`]: what the critical path splits a call's gap by.
#[must_use]
pub fn splits_by_id(runs: &Runs) -> HashMap<String, Split> {
    runs.runs
        .iter()
        .filter(|r| !r.split.parts.is_empty())
        .map(|r| (r.id.to_string(), r.split.clone()))
        .collect()
}

// The runs table as Markdown, its rows in `order` and then any task `order` lacks, with its footnote.
#[must_use]
pub fn render(runs: &Runs, order: &[String]) -> String {
    let rows = by_task(runs);
    let mut ordered: Vec<&(String, Tally<String>)> = order
        .iter()
        .filter_map(|k| rows.iter().find(|(r, _)| r == k))
        .collect();
    ordered.extend(rows.iter().filter(|(k, _)| !order.contains(k)));
    let cols: Vec<&str> = RUN_COLUMNS.iter().copied().chain([BACKGROUND]).collect();
    let mut text = format!(
        "| task | runs | minutes | {} |\n|---|---|---|{}\n",
        cols.join(" | "),
        "---|".repeat(cols.len())
    );
    let mut all: Tally<String> = Tally::default();
    let mut line = |k: &str, t: &Tally<String>| {
        let minutes = RUN_COLUMNS
            .iter()
            .fold(0.0, |n, c| n + t.get(&(*c).to_owned()));
        let cells: Vec<String> = cols
            .iter()
            .map(|c| fixed(t.get(&(*c).to_owned()) / 60.0, 1))
            .collect();
        let _ = writeln!(
            text,
            "| {k} | {} | {} | {} |",
            t.get(&"runs".to_owned()),
            fixed(minutes / 60.0, 1),
            cells.join(" | ")
        );
    };
    for (k, t) in ordered {
        for (c, v) in t.items() {
            all.add(c, *v);
        }
        line(k, t);
    }
    line("all", &all);
    let bg = runs.runs.iter().filter(|r| r.bg).count();
    let open = runs.runs.iter().filter(|r| r.open).count();
    let _ = write!(
        text,
        "\nruns: {} Bash calls of every session and agent ({bg} in the background, {open} open at the window's end), booked by their `make` \
         target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; {} refused before \
         running; phases tied to no run: {} ({} min){}\n",
        runs.runs.len(),
        runs.refused,
        runs.loose.0,
        fixed(runs.loose.1 / 60.0, 1),
        scratch_note(&runs.scratch, f64::NEG_INFINITY)
    );
    text
}

// The note on the scratch waits from `from` on, as a clause to append: how many and their minutes, and where they went; nothing
// where there were none.
#[must_use]
pub fn scratch_note(spans: &[(f64, f64)], from: f64) -> String {
    let inside: Vec<&(f64, f64)> = spans.iter().filter(|(a, _)| *a >= from).collect();
    if inside.is_empty() {
        return String::new();
    }
    let secs = inside.iter().fold(0.0, |n, (a, b)| n + (b - a));
    let what = if from.is_finite() {
        " in the window"
    } else {
        ""
    };
    format!(
        "; waits on a scratch slot directory (451 T426): {}{what} ({} min), booked to no category - a measurement's own scripted holds \
         (`L7R_BUILD_SLOT_DIR` away from the default), their seconds their run's own, never `{SLOT_WAIT}`",
        inside.len(),
        fixed(secs / 60.0, 1)
    )
}

mod flight;
pub mod marked;
pub mod ran;
pub mod spent;
pub use flight::{flight, Agent, Flight};
use ran::tie;
pub use ran::Ran;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod waits_tests;

#[cfg(test)]
mod scratch_tests;

#[cfg(test)]
mod spent_tests;

#[cfg(test)]
mod transcripts_tests;
