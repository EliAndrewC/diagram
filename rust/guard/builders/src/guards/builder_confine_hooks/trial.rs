// A BUILDER'S TIMED TRIALS TAKE 10 MINUTES IN ALL, AND NO MORE. The list for speed-ups says so, and S1111's builder had read it: under twice
// as much load as the machine has cores it timed three versions for 52 minutes, a build made for the timing among them, and `make how-sure`
// answered CANNOT TELL on every pair. Each trial was short enough by itself. So the minutes are added up here, from the builder's own
// transcript, and the first trial after the 10 is refused.
//
// A TRIAL is a Bash call that holds a timing form ([`FORM`]) or runs a script that an earlier call wrote with one, by a heredoc or the Write
// tool, or that stands in the task's scratch: a second builder ran the scripts S2348's first had written. A call that also runs one of the
// builder's own slow checks (`last_run_hooks::SLOW`) is that check's and no trial, but for a build at another setting ([`Seen::raised`]):
// S2373's builder wrote `opt-level = 3` into its manifest twice and waited 32 minutes on `make rust-test` for one bench. `builder-checks` is
// never counted so, since a change of the setting itself must be able to hand in.
//
// CALLGRIND counts instructions and is waited on all the same, S2391's in a task that was typed no speed-up: it is held as a replay is.
//
// THE MINUTES ARE THE TASK'S, over all its builders ([`earlier`]): S2348's two waited 15 and 40 minutes.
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
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use karo_base::make::invoked;
use karo_base::state::field;
use karo_lane_facts::builder_brief;
use karo_lane_facts::context::brief;
use karo_records::features::{spec_dir, task_file};
use karo_text::regex::{build, Lazy};
use karo_text::shape::{strip_heredocs, strip_quotes};

use crate::guards::last_run_hooks::SLOW;

// The escape's token, in a Bash command.
// ESCAPE RECORDED ELSEWHERE: TRIAL_OK
pub(crate) const TOKEN: &str = "TRIAL_OK";

// What the name of a replay's script holds.
const REPLAY: &str = "replay";

// What a run of callgrind holds, and the script or the wait of one.
const CALLGRIND: &str = "--tool=callgrind";

// PROCESS: GUESS
// How long ago a task's earlier builder may have written its transcript last. Older ones are not opened: thousands are kept.
const EARLIER: Duration = Duration::from_secs(3 * 24 * 3600);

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

// A setting above 0 that a manifest is given.
static OPT: Lazy = Lazy::new(
    |t| t.contains("opt-level"),
    || build(r#"opt-level\s*=\s*["']?[1-3sz]"#).expect("the setting's pattern"),
);
// One taken out: replaced by nothing, or its line deleted.
static TAKEN_OUT: Lazy = Lazy::new(
    |t| t.contains("opt-level"),
    || {
        build(r#"opt-level\s*=\s*["']?[1-3sz]["']?(?:\\n|\s)*(?:["']{1,3}\s*,\s*(?:''|"")|//|/d)"#)
            .expect("the setting taken out's pattern")
    },
);
// A manifest named in a command.
static MANIFEST: Lazy = Lazy::new(
    |t| t.contains("Cargo.toml"),
    || build(r#"[^\s;&|<>'"]*Cargo\.toml"#).expect("the manifest's pattern"),
);
// A script named in a command.
static SCRIPT: Lazy = Lazy::new(
    |t| t.contains(".sh") || t.contains(".py") || t.contains(".pl"),
    || build(r"[^\s;&|<>()=]+\.(?:sh|py|pl)\b").expect("the script's pattern"),
);
// The directory a command goes to first.
static CD: Lazy = Lazy::new(
    |t| t.contains("cd "),
    || build(r"(?:^|[;&|\n])[ \t]*cd[ \t]+([^\s;&|]+)").expect("the directory's pattern"),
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

// Whether `file` lies in a builder's scratch.
fn scratch(file: &Path) -> bool {
    file.starts_with("/tmp")
        || file.iter().any(|d| d == "karo-tmp-kept")
        || karo_lane_facts::builds_outside::scratch_over(file).is_some()
}

// What `cmd` does to the manifest it names from `from` to `to`: `sets`, whether the setting it holds is given and not taken out, where it
// writes there by a redirection, in place or by a script's `write`; false where it puts the file back, by a copy or from git; None where it does neither.
fn written(cmd: &str, from: usize, to: usize, sets: Option<bool>) -> Option<bool> {
    let line = cmd[..from].rsplit('\n').next().unwrap_or_default();
    let part = line.rsplit([';', '&', '|']).next().unwrap_or_default();
    let words: Vec<&str> = part.split_whitespace().collect();
    let has = |of: &[&str]| words.iter().any(|w| of.contains(w));
    let last = cmd[to..].trim_start_matches([' ', '\t']);
    let ends = last.is_empty() || last.starts_with(['\n', ';', '&', '|']);
    if (has(&["cp", "mv"]) && ends) || (has(&["git"]) && has(&["checkout", "restore"])) {
        return Some(false);
    }
    let mut on_line = line.split_whitespace();
    let in_place = on_line.any(|w| w == "sed" || w == "perl")
        && on_line.any(|w| w.starts_with('-') && w.contains('i'));
    let script = part.ends_with(['\'', '"']) && cmd[to..].contains("write");
    sets.filter(|_| part.trim_end().ends_with('>') || in_place || script)
}

// What a builder's calls so far say of the next one.
struct Seen {
    held: Held,
    // the scripts whose runs count
    scripts: BTreeSet<String>,
    // those looked at on the disk
    looked: BTreeSet<String>,
    // whether a manifest of the tree stands at a setting the builder gave it
    raised: bool,
}

impl Seen {
    fn new(held: Held) -> Self {
        Self {
            held,
            scripts: BTreeSet::new(),
            looked: BTreeSet::new(),
            raised: false,
        }
    }

    // Keeps the script `text` written at `path` where its runs count. One in Python or Perl counts by its own clock or by callgrind among the
    // arguments it starts alone: most are edits, and the section or the test they write may show a timed command, S2345's did.
    fn keep(&mut self, path: &str, text: &str) {
        let name = path.rsplit('/').next().unwrap_or_default();
        let (timed, callgrind) = if name.ends_with(".py") || name.ends_with(".pl") {
            let argument = |q: &str| text.contains(&format!("{q}{CALLGRIND}{q}"));
            (
                text.contains("perf_counter("),
                argument("'") || argument("\""),
            )
        } else {
            let own = strip_heredocs(text);
            (FORM.is_match(&own), own.contains(CALLGRIND))
        };
        if name.contains(REPLAY) || callgrind || (timed && self.held == Held::Trials) {
            self.scripts.insert(path.to_owned());
        }
    }

    // Reads the scripts of the task's scratch that `body` names and no call of this builder's was seen to write.
    fn look(&mut self, body: &str) {
        let cd = CD.captures(body);
        let dir = cd.map_or(String::new(), |c| c[1].to_owned());
        for word in SCRIPT.find_iter(body).map_while(Result::ok) {
            let file = Path::new(&dir).join(word.as_str());
            if scratch(&file) && self.looked.insert(word.as_str().to_owned()) {
                let text = std::fs::read_to_string(file).unwrap_or_default();
                self.keep(word.as_str(), &text);
            }
        }
    }

    // Whether `cmd` runs `make rust-test` while a manifest stands at a setting given it, by this call or an earlier one.
    fn builds(&mut self, cmd: &str) -> bool {
        let sets = OPT.is_match(cmd).then(|| !TAKEN_OUT.is_match(cmd));
        let named = MANIFEST.find_iter(cmd).map_while(Result::ok);
        let turns: Vec<(usize, bool)> = named
            .filter(|m| !scratch(Path::new(m.as_str())))
            .filter_map(|m| Some((m.start(), written(cmd, m.start(), m.end(), sets)?)))
            .collect();
        let make = cmd.find("rust-test").unwrap_or(cmd.len());
        let before = turns.iter().rfind(|(n, _)| *n < make);
        let then = before.map_or(self.raised, |(_, to)| *to);
        self.raised = turns.last().map_or(self.raised, |(_, to)| *to);
        then && invoked(cmd).iter().any(|t| t == "rust-test")
    }

    // Takes in what the call `input` writes by the Edit or the Write tool.
    fn wrote(&mut self, input: &Value) {
        let path = field(input, "file_path");
        self.keep(path, field(input, "content"));
        if path.ends_with("Cargo.toml") {
            let (old, new) = (field(input, "old_string"), field(input, "new_string"));
            self.raised = OPT.is_match(new) || (self.raised && !OPT.is_match(old));
        }
    }

    // Whether `cmd` is a trial or a replay that is counted, or a wait on one; the scripts of such that it writes are kept.
    fn counts(&mut self, cmd: &str) -> bool {
        for wrote in WROTE.captures_iter(cmd).map_while(Result::ok) {
            self.keep(&wrote[1], &wrote[3]);
        }
        if self.builds(cmd) && self.held == Held::Trials {
            return true;
        }
        let targets = invoked(cmd);
        if targets.iter().any(|t| SLOW.contains(&t.as_str())) {
            return false;
        }
        let text = strip_heredocs(cmd);
        let body = strip_quotes(&text);
        self.look(&body);
        (self.held == Held::Trials && FORM.is_match(&body))
            || body.contains(CALLGRIND)
            || targets.iter().any(|t| t == "callgrind")
            || waits(&text, REPLAY)
            || waits(&text, "callgrind")
            || self
                .scripts
                .iter()
                .any(|p| runs(&body, p) || waits(&text, p))
    }
}

// Whether `cmd` could be a trial, a replay or a wait on one: where it times nothing, names no script and waits on no pid, neither the task's
// file nor the transcript is read.
pub(crate) fn may_count(cmd: &str) -> bool {
    FORM.is_match(cmd)
        || WAIT.is_match(cmd)
        || cmd.contains("callgrind")
        || cmd.contains("rust-test")
        || [".sh", ".py", ".pl"].iter().any(|e| cmd.contains(e))
}

// The transcripts of the other builders of `tasks` of `feature`, beside `own`: a headless builder's lie in its tree's directory of the
// projects', one a tree, and a task's builders need not share a tree.
fn earlier(own: &Path, feature: &str, tasks: &str) -> Vec<PathBuf> {
    let list = |d: &Path| {
        let all = std::fs::read_dir(d).into_iter().flatten();
        all.filter_map(Result::ok).collect::<Vec<_>>()
    };
    let young = |f: &std::fs::DirEntry| {
        let at = f.metadata().and_then(|m| m.modified()).ok();
        at.is_some_and(|t| t.elapsed().map_or(true, |age| age < EARLIER))
    };
    let ours = |f: &PathBuf| {
        builder_brief::parse(&brief(f)).is_some_and(|m| {
            m.feature == feature && m.task.split(',').any(|t| tasks.split(',').any(|o| o == t))
        })
    };
    let dirs = own.ancestors().nth(2).map(list).unwrap_or_default();
    dirs.iter()
        .flat_map(|d| list(&d.path()))
        .filter(|f| f.path().extension().is_some_and(|e| e == "jsonl") && young(f))
        .map(|f| f.path())
        .filter(|f| f != own && ours(f))
        .collect()
}

// The minutes the builders of `tasks` of `feature` have waited on what `held` counts, where `cmd` is one more by the builder of the
// transcript `own`; None where it is none. Calls open at the same time are counted once.
pub(crate) fn minutes(
    own: &Path,
    held: Held,
    cmd: &str,
    (feature, tasks): (&str, &str),
) -> Option<f64> {
    let mut seen = Seen::new(held);
    let mut spans = waited(own, &mut seen);
    if !seen.counts(cmd) {
        return None;
    }
    for other in earlier(own, feature, tasks) {
        spans.extend(waited(&other, &mut Seen::new(held)));
    }
    Some(joined(spans) / 60.0)
}

// When the builder of the transcript `own` waited on what counts, each wait's start and end; `seen` holds then what its calls say.
fn waited(own: &Path, seen: &mut Seen) -> Vec<(f64, f64)> {
    let (mut open, mut spans) = (Vec::new(), Vec::new());
    let file = std::fs::File::open(own).into_iter();
    for line in file.flat_map(|f| BufReader::new(f).lines().map_while(Result::ok)) {
        if !line.contains("\"tool_use\"") && (open.is_empty() || !line.contains("\"tool_result\""))
        {
            continue;
        }
        let row: Value = serde_json::from_str(&line).unwrap_or_default();
        let Some(at) = karo_os::iso::parse(field(&row, "timestamp")) else {
            continue;
        };
        let content = row.pointer("/message/content").and_then(Value::as_array);
        for part in content.into_iter().flatten() {
            let (id, input) = (field(part, "id"), &part["input"]);
            seen.wrote(input);
            if seen.counts(field(input, "command")) {
                open.push((id.to_owned(), at));
            }
            let of = field(part, "tool_use_id");
            if let Some(n) = open.iter().position(|(id, _)| id == of) {
                spans.push((open.remove(n).1, at));
            }
        }
    }
    spans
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
    let pass = format!("{TOKEN}=\"<reason: 2+ words, 8+ characters>\" in the command.");
    if held == Held::Replays {
        return format!(
            "BLOCKED (builder-confine): {who} has waited {spent:.0} minutes on replays over past cases and callgrind runs, and {MOST_MIN:.0} is the most for all of a task's together.\n\nDecide on the cases judged so far, and say in the section or report how many of how many they are. Need the rest? Leave it running and do the plan section and the tests meanwhile, then read its output without waiting. Need another replay? Name a sample of the cases first, and have one process judge them all, not a start for each.\n\nNo replay, or one the change cannot be decided without: {pass}"
        );
    }
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let load = load.split(' ').next().unwrap_or_default();
    let cores = std::thread::available_parallelism().map_or(0, usize::from);
    format!(
        "BLOCKED (builder-confine): {who} has waited {spent:.0} minutes on timed trials and replays, and {MOST_MIN:.0} is the most for all of a task's together, over all its builders: builds made for them, trials of processor seconds and callgrind runs too. An `opt-level` added to a Cargo.toml makes each `make rust-test` such a build until the file is put back. The load is {load} on {cores} cores.\n\nDecide on the counts and figures you have, and hand in `not timed: <the load, or the minutes>`, the figure left to the change's `looks` trigger or a task of its own.\n\nNo trial, or one the change cannot be decided without: {pass}"
    )
}
