// `karo-gate measure tier-counts` (`make tier-counts`): what the landing tiers cost and catch, counted under both settings of the
// `hand-in-base` knob from log lines that exist under both, so that the settings can be compared.
//
// THE WINDOW (`--since`, default the last 24 hours; `--until`, default now) is cut at every `knob` line of the lane's log whose `knob` is
// `hand-in-base`. Each piece has the setting its last knob line set (`to`); the window's first piece, where no knob line comes before it,
// has the setting the first one after its start moved FROM, else `origin`. The pieces of one setting are one COLUMN; a piece at any other
// setting than `SETTINGS`' two is in none. Every column is headed by its concurrency, since two windows of unlike concurrency are not to be
// compared bare: the hours it holds, the pool trees held over them, time-weighted from the pool's log (`builder-pool.log`,
// `task_time::held`'s holds), and the machine's median load (`load1` of the sampler's samples, `karo-events/samples/`).
//
// THE COUNTS, a line each, read in the column its START falls in:
// - hand-in to `develop` (staged only, else "-"): a `done` line of the pool's log (`handed_in`, `base` `staged`) to the first
//   `moved` line of the correctness tier (`tier` `check`) whose snapshot's `changes` hold its commit;
// - `develop` to `main` (staged only): that `moved` line to the commit's landing on main, read as in the next count;
// - hand-in to `main`, the figure the two are read against: the `done` line to the commit's landing on main - in the `origin` column
//   every hand-in not made at `staged` or `start` (a build half's, which never lands). The landing is the earliest of the successful
//   `push` line (`code` 0, no `failed`) of the batch whose `changes` hold the commit, a `landed` line listing it, `origin/main`'s first
//   holding it (a hand landing, [`reached`]), and the landing of the later hand-in superseding it (`counts`' `landed`);
// - tasks that waited on a landing: `make task-time`'s cross-blocking figure, computed for each piece in process ([`task_time::waited`]),
//   the event logs and the transcripts read once over the window and `--back` hours before it. A piece's figure is what
//   `make task-time SINCE=<its start> UNTIL=<its end>` prints. A column's is the sum of its pieces', its two sources beside it; a
//   second is counted once, so the pieces sum to the window's;
// - conflicts met at hand-in: the pool's `hand-in-conflict` lines (written under every setting), with their tasks;
// - conflicts returned later: the lane's `eject` lines whose `why` is `conflict` or `carry` (and, staged, `with`), and, staged, the
//   repairs log's `integrate` entries whose `why` is `main`;
// - what broke on work a later tier refused: the `built-on-refused` lines (lane or pool log), by what became of each (`became`),
//   staged only - none by construction at `origin`, where no tree starts on unlanded work;
// - the minutes main waited behind a hold: from the `owed` line of the first batch a hold ended (its `landed` line's `hold`) to the
//   successful push of a batch holding the held change, or to the repairs log's `integrate` entry (`why` `hold`) naming it. The
//   reading is one under both settings; the `origin` lane writes no such hold, so its column counts none;
// - the tier review's findings by class: `make tier-findings`, named, not repeated.
//
// A duration is `n, median, total` in minutes, with the starts that have no end yet named apart ("open").

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::BufRead;
use std::path::Path;

use karo_gate_core::record::args::{parse_with, Spec};
use karo_gate_core::record::repo::git;
use karo_text::layout::common_git_dir;
use serde_json::Value;

use super::events::{fixed, ts};
use super::reply;
use super::shared::{held, iso_of, samples, since_of};
use super::task_time;
use super::task_time::cross::{self, Cross};
use crate::Reply;

mod counts;
pub use counts::{counts, Counts, Span};

// The two settings, in the column order.
pub const SETTINGS: [&str; 2] = ["staged", "origin"];

// The knob whose lines cut the window.
pub const KNOB: &str = "hand-in-base";

// Every log the counts read, each line with its time.
#[derive(Debug, Default, Clone)]
pub struct Logs {
    // The lane's log (`karo-lane/lane.jsonl`), of its lines what the counts ask ([`of_lane`]).
    pub lane: Vec<(f64, Value)>,
    // The builder pool's log (`builder-pool.log`), its lines the counts ask ([`of_pool`]).
    pub pool: Vec<(f64, Value)>,
    // The pool's log's text, for the holds.
    pub pool_text: String,
    // The lane's repairs (`karo-lane/repairs.jsonl`).
    pub repairs: Vec<(f64, Value)>,
    // The sampler's samples: (when, `load1`).
    pub load: Vec<(f64, f64)>,
    // Each hand-in commit `origin/main` came to hold, with when ([`reached`]): a hand landing's or the session's carry.
    pub main: BTreeMap<String, f64>,
    // The cross-blocking figure of each piece of the window, `(from, to, figure)` ([`task_time::waited`]).
    pub waited: Vec<(f64, f64, Cross)>,
    // Why the cross-blocking figures were not read, empty where they were.
    pub waited_why: String,
}

// When `origin/main` first held each hand-in of `pool` made at or after `lo`: the time of the first entry of its reflog in the git common
// directory `common` whose history brought in the commit's author time and subject. That is the one rule of "carried"
// (`karo_gate_task_base::held::held_by`), and a cherry-pick or the session's carry keeps both. The reflog's time is when this clone saw
// main move (its push, or a fetch of another clone's), the nearest the logs hold to the landing; a commit's own times are the builder's.
// It costs one `git log` for each reflog entry from the one before `lo`, and stops once every hand-in `origin/main` holds is placed.
#[must_use]
pub fn reached(common: &Path, pool: &[(f64, Value)], lo: f64) -> BTreeMap<String, f64> {
    let commits: Vec<&str> = pool
        .iter()
        .filter(|(t, v)| *t >= lo && v["event"] == "done" && v["handed_in"] == true)
        .filter_map(|(_, v)| v["commit"].as_str())
        .collect();
    let mut out = BTreeMap::new();
    if commits.is_empty() {
        return out;
    }
    let mut args = vec![
        "log",
        "--no-walk",
        "--ignore-missing",
        "--format=%H%x09%at%x09%s",
    ];
    args.extend(&commits);
    let keyed = git(common, &args);
    // the zone is written because git takes `@<n>` alone for a timestamp only from 100000000 up
    let since = format!("--since=@{} +0000", (lo - 1.0).floor());
    let held = git(common, &["log", "--format=%at%x09%s", &since, MAIN]);
    let held: BTreeSet<&str> = held.lines().collect();
    // the hand-ins main holds, by key, each with the sha the pool's line wrote
    let mut owed: BTreeMap<String, String> = keyed
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, key)| held.contains(key))
        .filter_map(|(sha, key)| {
            let line = commits.iter().find(|c| sha.starts_with(**c))?;
            Some((key.to_owned(), (*line).to_owned()))
        })
        .collect();
    let reflog = git(
        common,
        &["log", "-g", "--date=unix", "--format=%H%x09%gd", MAIN],
    );
    let mut entries: Vec<(f64, &str)> = reflog
        .lines()
        .filter_map(|l| {
            let (sha, sel) = l.split_once('\t')?;
            let at = sel
                .rsplit_once("@{")?
                .1
                .trim_end_matches('}')
                .parse()
                .ok()?;
            Some((at, sha))
        })
        .collect();
    entries.reverse();
    let first = entries.iter().rposition(|(t, _)| *t < lo).unwrap_or(0);
    let mut before: Option<&str> = entries.get(first).filter(|(t, _)| *t < lo).map(|(_, s)| *s);
    for (t, sha) in entries.iter().skip(first) {
        if owed.is_empty() {
            break;
        }
        let range = before.map_or_else(|| (*sha).to_owned(), |b| format!("{b}..{sha}"));
        for key in git(common, &["log", "--format=%at%x09%s", &range]).lines() {
            if let Some(c) = owed.remove(key) {
                out.insert(c, *t);
            }
        }
        before = Some(sha);
    }
    out
}

// The ref whose reflog [`reached`] reads.
// NAMES MAIN: says where main itself stands
const MAIN: &str = "refs/remotes/origin/main";

// Each JSON line of `text` with its `utc`, in time order.
fn lines(text: &str) -> Vec<(f64, Value)> {
    kept(text.as_bytes(), Some)
}

// The events of the lane's log that the counts ask, and what they ask of each: a line of any other event, and any other field, is let go as
// it is read. The log is 18 MB and all of it as JSON objects was the most this report held.
const LANE_EVENTS: [&str; 9] = [
    "knob",
    "batch",
    "push",
    "snapshot",
    "moved",
    "landed",
    "eject",
    "owed",
    "built-on-refused",
];
const LANE_FIELDS: [&str; 16] = [
    "event", "knob", "from", "to", "batch", "changes", "code", "failed", "tier", "id", "landed",
    "ejected", "change", "why", "hold", "became",
];

// What the counts ask of the lane's log line `v`; none where they ask nothing of it.
fn of_lane(v: Value) -> Option<Value> {
    if !LANE_EVENTS.contains(&v["event"].as_str()?) {
        return None;
    }
    // the line's own map had room for every field, so what is asked goes into a map of its own
    let asked = LANE_FIELDS
        .iter()
        .filter_map(|k| Some(((*k).to_owned(), v.get(k)?.clone())));
    Some(Value::Object(asked.collect()))
}

// The pool's log line `v` where the counts ask it: a hand-in's, those that say what kind of builder made it (`lane_log::DoneLines`), or a
// conflict met at a hand-in.
fn of_pool(v: Value) -> Option<Value> {
    let asked = [
        "done",
        "take",
        "make",
        "adopt",
        "brief",
        "hand-in-conflict",
        "built-on-refused",
    ]
    .contains(&v["event"].as_str()?);
    asked.then_some(v)
}

// The JSON lines of `text`, read one at a time, that `of` keeps something of, each with its `utc`, in time order.
fn kept(text: impl BufRead, of: impl Fn(Value) -> Option<Value>) -> Vec<(f64, Value)> {
    let mut out: Vec<(f64, Value)> = text
        .split(b'\n')
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_slice::<Value>(&l).ok())
        .filter_map(|v| Some((ts(v.get("utc")?.as_str()?).ok()?, of(v)?)))
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

// What the counts ask of the lane's log of the git common directory `common`; nothing where there is none.
fn lane_of(common: &Path) -> Vec<(f64, Value)> {
    std::fs::File::open(common.join("karo-lane/lane.jsonl"))
        .map(|f| kept(std::io::BufReader::new(f), of_lane))
        .unwrap_or_default()
}

// Each sample of a sampler's file: when, and its load.
fn loads(text: &str) -> Vec<(f64, f64)> {
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| Some((ts(v.get("utc")?.as_str()?).ok()?, v.get("load1")?.as_f64()?)))
        .collect()
}

// The logs of the git common directory `common`.
#[must_use]
pub fn read(common: &Path) -> Logs {
    let text = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    let pool_text = held::log_text(&common.join("builder-pool.log"));
    let samples = common.join(samples::DIR);
    // a file at a time, and of each sample its load alone
    let mut load: Vec<(f64, f64)> = samples::files(&samples)
        .iter()
        .flat_map(|p| loads(&text(p)))
        .collect();
    load.sort_by(|a, b| a.0.total_cmp(&b.0));
    Logs {
        lane: lane_of(common),
        pool: kept(pool_text.as_bytes(), of_pool),
        pool_text,
        repairs: lines(&text(&common.join("karo-lane/repairs.jsonl"))),
        load,
        main: BTreeMap::new(),
        waited: Vec::new(),
        waited_why: String::new(),
    }
}

// The window `(lo, hi)` cut at every `hand-in-base` knob line: (setting, from, to), in time order.
#[must_use]
pub fn pieces(lane: &[(f64, Value)], (lo, hi): (f64, f64)) -> Vec<(String, f64, f64)> {
    let knobs: Vec<(f64, &Value)> = lane
        .iter()
        .filter(|(_, v)| v["event"] == "knob" && v["knob"] == KNOB)
        .map(|(t, v)| (*t, v))
        .collect();
    let word = |v: &Value, k: &str| v[k].as_str().unwrap_or("origin").to_owned();
    let mut at = knobs
        .iter()
        .rev()
        .find(|(t, _)| *t <= lo)
        .map(|(_, v)| word(v, "to"))
        .or_else(|| {
            knobs
                .iter()
                .find(|(t, _)| *t > lo)
                .map(|(_, v)| word(v, "from"))
        })
        .unwrap_or_else(|| "origin".to_owned());
    let mut out = Vec::new();
    let mut from = lo;
    for (t, v) in knobs.iter().filter(|(t, _)| *t > lo && *t < hi) {
        if *t > from {
            out.push((at.clone(), from, *t));
        }
        (at, from) = (word(v, "to"), *t);
    }
    if hi > from {
        out.push((at, from, hi));
    }
    out
}

// A setting's concurrency over its pieces: (hours, pool trees held time-weighted, median load, samples).
#[must_use]
pub fn concurrency(logs: &Logs, pieces: &[(f64, f64)]) -> (f64, f64, Option<f64>, usize) {
    let secs = pieces.iter().fold(0.0, |s, (a, b)| s + (b - a));
    let holds = held::holds_in(std::slice::from_ref(&logs.pool_text));
    let tree_secs: f64 = holds
        .iter()
        .flat_map(|h| {
            pieces
                .iter()
                .map(move |(a, b)| (h.until.min(*b) - h.from.max(*a)).max(0.0))
        })
        .sum();
    let mut load: Vec<f64> = logs
        .load
        .iter()
        .filter(|(t, _)| pieces.iter().any(|(a, b)| a <= t && t <= b))
        .map(|(_, l)| *l)
        .collect();
    load.sort_by(f64::total_cmp);
    let n = load.len();
    let median = (n > 0).then(|| {
        if n % 2 == 1 {
            load[n / 2]
        } else {
            f64::midpoint(load[n / 2 - 1], load[n / 2])
        }
    });
    let trees = if secs > 0.0 { tree_secs / secs } else { 0.0 };
    (secs / 3600.0, trees, median, n)
}

// A column of the report: its setting, the spans of the window it held, and its counts.
type Column<'a> = (&'a str, Vec<(f64, f64)>, Counts);
// A row's cell, from a column's setting, spans and counts.
type CellOf<'a> = dyn Fn(&str, &[(f64, f64)], &Counts) -> String + 'a;

// The report over the window `(lo, hi)`.
#[must_use]
pub fn render(logs: &Logs, (lo, hi): (f64, f64)) -> String {
    let cut = pieces(&logs.lane, (lo, hi));
    let mut out = format!(
        "# The tiers' counts, {} to {} UTC (464 FR-012, 461 US7 and plan D23)\n\nThe window cut at every `{KNOB}` knob line: {}.\n\n",
        iso_of(lo),
        iso_of(hi),
        cut.iter()
            .map(|(s, a, b)| format!("{s} {} to {}", iso_of(*a), iso_of(*b)))
            .collect::<Vec<_>>()
            .join("; ")
    );
    let cols: Vec<Column> = SETTINGS
        .iter()
        .map(|s| {
            let mine: Vec<(f64, f64)> = cut
                .iter()
                .filter(|(x, _, _)| x == s)
                .map(|(_, a, b)| (*a, *b))
                .collect();
            let c = counts(logs, s, &mine);
            (*s, mine, c)
        })
        .collect();
    let head: Vec<String> = cols
        .iter()
        .map(|(s, mine, _)| {
            let (h, trees, load, n) = concurrency(logs, mine);
            format!(
                "{s}: {} h, {} trees held, median load {}",
                fixed(h, 1),
                fixed(trees, 2),
                load.map_or_else(
                    || "- (no samples)".to_owned(),
                    |l| format!("{} ({n} samples)", fixed(l, 2))
                )
            )
        })
        .collect();
    let _ = writeln!(out, "| count | {} |\n|---|---|---|", head.join(" | "));
    let row = |out: &mut String, name: &str, f: &CellOf<'_>| {
        let cells: Vec<String> = cols.iter().map(|(s, m, c)| f(s, m, c)).collect();
        let _ = writeln!(out, "| {name} | {} |", cells.join(" | "));
    };
    let staged_only = |s: &str, text: String| if s == "staged" { text } else { "-".to_owned() };
    row(&mut out, "hand-in to develop", &|s, _, c| {
        staged_only(s, c.to_develop.said())
    });
    row(&mut out, "develop to main", &|s, _, c| {
        staged_only(s, c.to_main.said())
    });
    row(&mut out, "hand-in to main (the two summed)", &|_, _, c| {
        c.hand_in_to_main.said()
    });
    row(&mut out, "tasks that waited on a landing", &|_, m, _| {
        waited(logs, m)
    });
    row(&mut out, "conflicts met at hand-in", &|_, _, c| {
        tally(c.conflicts_in.len(), &c.conflicts_in)
    });
    row(&mut out, "conflicts returned later", &|_, _, c| {
        tally(c.returned.len(), &by_word(&c.returned))
    });
    row(
        &mut out,
        "what broke on work a later tier refused",
        &|s, _, c| {
            if s == "staged" {
                tally(c.built_on.len(), &by_word(&c.built_on))
            } else {
                "0 (none by construction: no tree starts on unlanded work)".to_owned()
            }
        },
    );
    row(&mut out, "minutes main waited behind a hold", &|_, _, c| {
        c.hold.said()
    });
    out.push_str(
        "\nThe tier review's findings, by class, whether a dependent had to change and whether the wrong case had occurred: \
         `make tier-findings` (464 T06).\n",
    );
    out
}

// A column's cross-blocking cell: its pieces' figures summed, each source named, `-` for a setting with no piece.
fn waited(logs: &Logs, mine: &[(f64, f64)]) -> String {
    if mine.is_empty() {
        return "-".to_owned();
    }
    if !logs.waited_why.is_empty() {
        return format!("not read ({})", logs.waited_why);
    }
    let mut sum = Cross::default();
    for piece in mine {
        let Some((_, _, c)) = logs.waited.iter().find(|(a, b, _)| (*a, *b) == *piece) else {
            return format!(
                "not read (no figure for {} to {})",
                iso_of(piece.0),
                iso_of(piece.1)
            );
        };
        sum.add(c);
    }
    let m = |x: f64| fixed(x / 60.0, 1);
    format!(
        "{} min (a free tree during a landing {} min; a handout refused uncarried {} min, {} refused; builder places {})",
        m(sum.both),
        m(sum.idle),
        m(sum.refused),
        sum.n_refused,
        cross::ran_said(&sum.ran)
    )
}

// `n` with its parts named, `0` alone where there are none.
fn tally(n: usize, parts: &[String]) -> String {
    if n == 0 {
        "0".to_owned()
    } else {
        format!("{n} ({})", parts.join(", "))
    }
}

// Each distinct word of `words` with how many times it came, in first-seen order.
fn by_word(words: &[String]) -> Vec<String> {
    let mut seen: Vec<(String, usize)> = Vec::new();
    for w in words {
        match seen.iter_mut().find(|(x, _)| x == w) {
            Some((_, n)) => *n += 1,
            None => seen.push((w.clone(), 1)),
        }
    }
    seen.into_iter().map(|(w, n)| format!("{w} {n}")).collect()
}

// `karo-gate measure tier-counts [--since 24h|ISO] [--until ISO] [--common DIR] [--back 48h]`: the report for the clone `root`
// belongs to, the cross-blocking figures read from the root's event logs and pool logs and the transcripts
// under `projects`, `--back` hours before the window, as `make task-time` reads them.
#[must_use]
pub fn cli(args: &[String], root: &Path, projects: &Path, now: f64) -> Reply {
    let specs = [
        Spec::value("--since"),
        Spec::value("--until"),
        Spec::value("--common"),
        Spec::value("--back"),
    ];
    let usage = "usage: karo-gate measure tier-counts [--since 24h|ISO] [--until ISO] [--common DIR] [--back 48h]";
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => return reply(String::new(), format!("{usage}\n{why}\n"), 2),
    };
    // the same knob and default as `make task-time`'s `BACK=`, so a piece's figure is the one it prints
    let back = p.text("--back", "48h");
    let Some(back_h) = back.strip_suffix('h').and_then(|n| n.parse::<f64>().ok()) else {
        return reply(
            String::new(),
            format!("tier-counts: BACK={back}: <N>h\n"),
            1,
        );
    };
    let common = match p.text("--common", "") {
        "" => common_git_dir(root),
        c => c.into(),
    };
    let window = since_of(p.text("--since", "24h"), now).and_then(|since| {
        let lo = ts(&since)?;
        let hi = match p.text("--until", "") {
            "" => now,
            u => ts(u)?,
        };
        Ok((lo, hi))
    });
    match window {
        Ok(w) if w.1 > w.0 => {
            let cut: Vec<(f64, f64)> = pieces(&lane_of(&common), w)
                .iter()
                .map(|(_, a, b)| (*a, *b))
                .collect();
            // the events are read and let go before the logs are, so that the two are never held at once
            let waited = task_time::waited(root, &cut, back_h, projects);
            karo_os::arena::trim();
            let mut logs = read(&common);
            logs.main = reached(&common, &logs.pool, w.0);
            match waited {
                Ok(got) => {
                    logs.waited = cut.iter().zip(got).map(|((a, b), c)| (*a, *b, c)).collect();
                }
                Err(why) => logs.waited_why = why,
            }
            reply(render(&logs, w), String::new(), 0)
        }
        Ok(_) => reply(
            String::new(),
            "tier-counts: the window ends before it starts\n".to_owned(),
            1,
        ),
        Err(why) => reply(String::new(), format!("tier-counts: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
