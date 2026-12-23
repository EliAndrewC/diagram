// `l7r-gate measure sampler report` (`make sampler-report`, feature 451 T274): the samples of a window as one table, a row for
// every count of pool trees held, so the builder count is read straight from it - anonymous memory median, 95th percentile and
// peak against `memory.max`, the samples over the margin, the memory and CPU stall, the load against the cores, the most
// `rustc` processes and the OOM kills.
//
// - THE SOURCE is the clone's samples (every rotated file, oldest first, then `mem-samples.jsonl`: [`super::files`], 477 T630),
//   or each `--log <file>`: a file of the sampler's JSON lines, or one of the hand loop's of 2026-11-26 (`<utc> anon=.. cur=..
//   mem_some_us=.. load=.. [peak=..] [oom_kill=..] [rustc=..] [builders=..]`,
//   `docs/records/measurements/2026-11-26/builder-count/mem-samples-*.log`), a table a file.
// - THE WINDOW is `--since`/`--until`, ISO UTC, compared as text with each sample's `utc`.
// - THE FIGURES: the median is the middle sample (the mean of the middle two), the 95th percentile the nearest rank (the
//   sample at `ceil(0.95 n)`), which reproduce the figures recorded for the kept logs. A stall and the OOM kills are counters
//   since the cgroup began, so a row's are the sum of the rises between one sample and the next, booked to the later sample's
//   row; a pair more than [`GAP_S`] apart (the sampler was not running) or whose counter fell (the cgroup was made again) is
//   booked to no row and counted as a gap.
// - HELD IS NOT AT WORK: a row's count is the pool trees a task holds by the registry at the sample (`builders=` in a hand log,
//   `?` where the log has none); a held tree's builder may be reading or idle, so a row is "at most N builders at work". So the
//   same samples are rowed again by the trees AT WORK (471 T09): a pool tree with a build, test, lint or cover `Phase` span over
//   the sample ([`beside::WORK`]), a builder count certified from work done and not from holds; no such rows where the event logs
//   hold no work span (a hand loop's log).
// - AGAINST `memory.peak`: the cgroup's own peak is of `memory.current`, page cache included, so the report sets the sampled
//   `cur` peak beside it - a sampled peak over the cgroup's is a broken report - and says how far `memory.peak` rose in the
//   window, which is what the samples can have missed between two of them.
// - THE BUILDER-COUNT QUESTION IN ONE COMMAND (461 T163; what 461 T35's own script printed,
//   `docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-28/t35-builders/t35-analyze.py`): a row is keyed by the trees held AND the
//   code builders among them (`code`: a held tree whose brief's kind is not `measurement`, by the pool's log, [`beside`]) - a measurement's
//   tree compiles nothing of its own - and beside each row the 90th percentile, the samples within 1 GiB of `memory.max`, the HOURS the row
//   rests on (each counted pair's seconds, booked to the EARLIER sample's row - what the sampler saw over the span - so a gap rests on no
//   row), the hand-ins (the pool's `done` lines) a clock hour, the pool trees' slot-wait minutes a tree-hour (hours times trees held), and
//   the largest process outside the builds the samples name (`top`, `top_rss`, its pid `top_pid`: [`super::largest`]; the rust-analyzer
//   went unseen for six hours on 2026-11-28). A hand-in or a wait is booked, as a span's seconds are, to the row of the sample before it,
//   where that span is counted: a hand-in's `done` line is written the second before its tree's release, so booking it after would put most
//   at a tree fewer.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::{reply, Env, DIR, FILE};
use crate::Reply;

pub mod beside;
pub mod contention;
use beside::Beside;

// The seconds between two samples past which the pair is a gap. GUESS: twelve of the default interval, so a late sample under
// load is no gap and a stopped sampler is.
pub const GAP_S: f64 = 120.0;

pub(super) const GIB: f64 = 1_073_741_824.0;

// One line of either form as the sampler's fields: the hand loop's `load` is `load1` and its `builders` the count held.
fn fields(line: &str) -> Option<Map<String, Value>> {
    if line.starts_with('{') {
        let mut row = serde_json::from_str::<Value>(line)
            .ok()?
            .as_object()?
            .clone();
        let held = row.get("held").and_then(Value::as_array).map(Vec::len);
        row.insert("held_n".to_owned(), Value::from(held));
        return Some(row);
    }
    let mut words = line.split_whitespace();
    let mut row = Map::new();
    row.insert("utc".to_owned(), Value::from(words.next()?));
    for (key, value) in words.filter_map(|w| w.split_once('=')) {
        let name = match key {
            "load" => "load1",
            "builders" => "held_n",
            k => k,
        };
        let whole = value.parse::<u64>().map(Value::from);
        row.insert(
            name.to_owned(),
            Value::from(
                whole
                    .or_else(|_| value.parse::<f64>().map(Value::from))
                    .ok(),
            ),
        );
    }
    Some(row)
}

// A sample as the report reads it: its time, its bucket and its numbers.
pub(super) struct Sample {
    utc: String,
    at: f64,
    held: Option<u64>,
    row: Map<String, Value>,
}

// A row's key: the trees held, and the code builders among them (none where the sample names no holders).
type Key = (Option<u64>, Option<u64>);

impl Sample {
    fn num(&self, key: &str) -> Option<f64> {
        self.row.get(key).and_then(Value::as_f64)
    }
}

// The margin the sample `s` is counted over, bytes (489 T76): the knob's, else its own limit's - the lower of its `max` and its
// shared slice's, else `max`, else the full one - less the headroom.
fn margin_of(s: &Sample, env: &Env, max: Option<f64>) -> f64 {
    use l7r_base::mem_limit;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a memory limit is far under 2^52 bytes"
    )]
    let less = |limit: u64| mem_limit::margin(limit) as f64;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive count of bytes under 2^52"
    )]
    let whole = max.map(|m| m as u64);
    env.margin_gib.map_or_else(
        || {
            less(
                mem_limit::of_row(&s.row)
                    .or(whole)
                    .unwrap_or(mem_limit::FULL),
            )
        },
        |g| g * GIB,
    )
}

// The samples of `text` inside the window, and the lines that are none (no time, or no `anon`).
fn samples(text: &str, since: &str, until: &str) -> (Vec<Sample>, usize) {
    let mut skipped = 0;
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let read = fields(line).and_then(|row| {
            let utc = row.get("utc")?.as_str()?.to_owned();
            let at = l7r_base::iso::epoch(&utc);
            row.get("anon")?.as_f64()?;
            (at > 0.0).then(|| Sample {
                held: row.get("held_n").and_then(Value::as_u64),
                utc,
                at,
                row,
            })
        });
        match read {
            Some(s) if s.utc.as_str() >= since && (until.is_empty() || s.utc.as_str() <= until) => {
                out.push(s);
            }
            Some(_) => {}
            None => skipped += 1,
        }
    }
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    (out, skipped)
}

// One row of the table: the samples of one count of held trees.
#[derive(Default)]
struct Bucket {
    anon: Vec<f64>,
    load: Vec<f64>,
    over: usize,
    within: usize,
    rustc: Option<f64>,
    stall: BTreeMap<&'static str, f64>,
    secs: f64,
    dones: u32,
    wait_s: f64,
    top: Option<(String, f64)>,
}

const COUNTERS: [&str; 4] = ["mem_some_us", "mem_full_us", "cpu_some_us", "oom_kill"];

impl Bucket {
    fn take(&mut self, s: &Sample, margin: f64, max: Option<f64>) {
        // `margin` in bytes
        let anon = s.num("anon").unwrap_or(0.0);
        self.anon.push(anon);
        self.over += usize::from(anon > margin);
        self.within += usize::from(s.num("max").or(max).is_some_and(|m| anon > m - GIB));
        if let (Some(comm), Some(rss)) =
            (s.row.get("top").and_then(Value::as_str), s.num("top_rss"))
        {
            if self.top.as_ref().is_none_or(|(_, was)| rss > *was) {
                // its pid where the sample gives one (461 T209), so a process can be followed from row to row
                let pid = s.row.get("top_pid").and_then(Value::as_u64);
                self.top = Some((
                    pid.map_or_else(|| comm.to_owned(), |p| format!("{comm} (pid {p})")),
                    rss,
                ));
            }
        }
        self.load.extend(s.num("load1"));
        self.rustc = s
            .num("rustc")
            .map(|r| r.max(self.rustc.unwrap_or(0.0)))
            .or(self.rustc);
    }
}

pub(super) fn median(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    if n % 2 == 1 {
        sorted[n / 2]
    } else {
        f64::midpoint(sorted[n / 2 - 1], sorted[n / 2])
    }
}

// The nearest-rank percentile `p`: the sample at `ceil(p n / 100)`.
fn rank(sorted: &[f64], p: usize) -> f64 {
    sorted[(sorted.len() * p).div_ceil(100) - 1]
}

// `median / <each rank> / max` of `values` over `unit`, `-` for none.
fn spread(values: &[f64], ranks: &[usize], unit: f64, places: usize) -> String {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    if sorted.is_empty() {
        return "-".to_owned();
    }
    let show = |v: f64| format!("{:.places$}", v / unit);
    let mut parts = vec![show(median(&sorted))];
    parts.extend(ranks.iter().map(|p| show(rank(&sorted, *p))));
    parts.push(show(sorted[sorted.len() - 1]));
    parts.join(" / ")
}

// The code builders among a sample's holders: those whose brief's kind is not `measurement`; none where it names no holders.
fn code(s: &Sample, beside: &Beside) -> Option<u64> {
    let held = s.row.get("held")?.as_array()?;
    let n = held
        .iter()
        .filter_map(Value::as_str)
        .filter(|h| beside.kind(h, s.at) != Some("measurement"))
        .count();
    u64::try_from(n).ok()
}

fn opt(value: Option<f64>, unit: f64, places: usize) -> String {
    value.map_or_else(|| "-".to_owned(), |v| format!("{:.places$}", v / unit))
}

// Each hand-in and slot wait of `beside` booked by `booked` (each sample's counted span's row) into `all` and `rows`; the
// tree-hours of the rows.
fn book(
    window: &[Sample],
    booked: &[Option<Key>],
    beside: &Beside,
    all: &mut Bucket,
    rows: &mut BTreeMap<Key, Bucket>,
) -> f64 {
    let at = |t: f64| {
        booked
            .get(window.partition_point(|s| s.at < t))
            .copied()
            .flatten()
    };
    for t in &beside.dones {
        if let Some(key) = at(*t) {
            all.dones += 1;
            rows.entry(key).or_default().dones += 1;
        }
    }
    let mut tree_hours = 0.0;
    for ((held, _), b) in rows.iter() {
        #[expect(clippy::cast_precision_loss, reason = "a count of trees")]
        let trees = held.unwrap_or(0) as f64;
        tree_hours += trees * b.secs / 3600.0;
    }
    for (t, secs) in &beside.waits {
        if let Some(key) = at(*t) {
            all.wait_s += secs;
            rows.entry(key).or_default().wait_s += secs;
        }
    }
    tree_hours
}

// One row of the table into `out`: `tree_h` the tree-hours its slot waits are read over, `limits` memory.max and the cores.
fn row_line(
    out: &mut String,
    label: &str,
    coded: &str,
    b: &Bucket,
    tree_h: f64,
    limits: (Option<f64>, f64),
) {
    let (max, cores) = limits;
    let peak = b.anon.iter().copied().fold(0.0, f64::max);
    let top = b.load.iter().copied().fold(0.0, f64::max);
    let stall = |k: &str| opt(b.stall.get(k).copied(), 1e6, 1);
    let hours = b.secs / 3600.0;
    let per = |n: f64, over: f64| {
        if over > 0.0 {
            format!("{:.2}", n / over)
        } else {
            "-".to_owned()
        }
    };
    let _ = writeln!(
        out,
        "  {label:>4} | {coded:>4} | {:>7} | {hours:.2} | {} | {} | {} | {} | {} / {} | {} | {} | {:.1}x | {} | {} | {}, {} | {} | {}",
        b.anon.len(),
        spread(&b.anon, &[90, 95], GIB, 2),
        max.map_or_else(|| "-".to_owned(), |m| format!("{:.0}%", 100.0 * peak / m)),
        b.within,
        b.over,
        stall("mem_some_us"),
        stall("mem_full_us"),
        stall("cpu_some_us"),
        spread(&b.load, &[95], 1.0, 1),
        top / cores,
        opt(b.rustc, 1.0, 0),
        opt(b.stall.get("oom_kill").copied(), 1.0, 0),
        b.dones,
        per(f64::from(b.dones), hours),
        per(b.wait_s / 60.0, tree_h),
        b.top.as_ref().map_or_else(|| "-".to_owned(), |(comm, rss)| format!("{comm} {:.2} GiB", rss / GIB))
    );
}

// THE TABLE over `list`, named `source`: the head line, a row for all and for each count held, then the lines beneath.
fn table(source: &str, window: &[Sample], skipped: usize, env: &Env) -> String {
    let mut out = String::new();
    let (Some(first), Some(last)) = (window.first(), window.last()) else {
        let _ = writeln!(
            out,
            "sampler-report: {source} - no sample in the window ({skipped} lines that are none)"
        );
        return out;
    };
    let beside = &beside::read(&env.common, first.at);
    let live_max = super::read(&env.cgroup.join("memory.max"))
        .trim()
        .parse::<f64>()
        .ok();
    let max = last.num("max").or(live_max);
    #[expect(clippy::cast_precision_loss, reason = "a count of cores")]
    let cores = last.num("cores").unwrap_or(env.cores as f64);
    let (all, rows, gaps, tree_hours) =
        bucketed(window, beside, env, max, |s| (s.held, code(s, beside)));
    let _ = writeln!(
        out,
        "sampler-report: {source} - {} samples, {} to {} ({:.1} minutes); memory.max {} GiB, {cores:.0} cores, margin {:.2} GiB (the limit less 3, a GUESS; L7R_MEM_MARGIN_GIB sets one)",
        window.len(),
        first.utc,
        last.utc,
        (last.at - first.at) / 60.0,
        opt(max, GIB, 2),
        margin_of(last, env, max) / GIB
    );
    let _ = writeln!(out, "  held | code | {COLUMNS}");
    let mut line = |label: String, coded: String, b: &Bucket, tree_h: f64| {
        row_line(&mut out, &label, &coded, b, tree_h, (max, cores));
    };
    line("all".to_owned(), "-".to_owned(), &all, tree_hours);
    let shown = |n: Option<u64>| n.map_or_else(|| "?".to_owned(), |n| n.to_string());
    for ((held, coded), b) in &rows {
        #[expect(clippy::cast_precision_loss, reason = "a count of trees")]
        let trees = held.unwrap_or(0) as f64;
        line(shown(*held), shown(*coded), b, trees * b.secs / 3600.0);
    }
    let cur = window
        .iter()
        .filter_map(|s| s.num("cur"))
        .fold(0.0, f64::max);
    match (first.num("peak"), last.num("peak")) {
        (Some(was), Some(is)) => {
            let verdict = if cur <= is {
                "agree"
            } else {
                "DISAGREE: a sampled figure over the cgroup's own peak is a broken report"
            };
            let _ = writeln!(out, "  memory.current: sampled peak {:.2} GiB; the cgroup's memory.peak {:.2} GiB at the last sample, risen {:.2} GiB in the window - {verdict}", cur / GIB, is / GIB, (is - was) / GIB);
        }
        _ => {
            let _ = writeln!(
                out,
                "  memory.current: sampled peak {:.2} GiB; no memory.peak in these samples",
                cur / GIB
            );
        }
    }
    let _ = writeln!(out, "  gaps: {gaps} (two samples more than {GAP_S:.0} s apart, or a counter that fell: the stall and OOM kills across one are in no row); lines that are no sample: {skipped}");
    let _ = writeln!(out, "  held = the pool trees a task holds at the sample (a hand log's builders=, ? where it has none); a held tree's builder may be idle, so a row is at most that many at work; code = those whose brief is not a measurement (the pool log's brief lines; ? where the sample names no holders)");
    let _ = writeln!(out, "  hours = the row's counted pairs; hand-ins = the pool log's done lines, slot waits = the pool trees' slot-wait Phase lines, each booked to the sample before it, as a span's hours are; largest outside the builds = the samples' top, with its pid since 461 T209 (none before 461 T163)");
    at_work(&mut out, window, beside, env, (max, cores));
    out + &contention::lines(window, &env.common)
}

// The columns after a row's key.
const COLUMNS: &str = "samples | hours | anon GiB median / 90th / 95th / peak | peak of max | within 1 GiB of max | over margin | mem stall s some / full | cpu stall s | load median / 95th / max | max over cores | rustc max | OOM kills | hand-ins, a clock hour | slot-wait min a tree-hour | largest outside the builds";

// THE ROWS BY TREES AT WORK (471 T09): the same samples keyed by the pool trees with a build, test, lint or cover span over each
// ([`Beside::at_work`]), so a builder count is certified from work done and not from holds - on 2026-11-26, 65 samples at 4 held
// showed `rustc` max 4 and an anonymous peak of 2.13 GiB, a batch mostly reading. None where no work span was read.
fn at_work(
    out: &mut String,
    window: &[Sample],
    beside: &Beside,
    env: &Env,
    limits: (Option<f64>, f64),
) {
    if window.iter().all(|s| beside.at_work(s.at).is_none()) {
        return;
    }
    let (_, rows, _, _) = bucketed(window, beside, env, limits.0, |s| {
        (beside.at_work(s.at), None)
    });
    let _ = writeln!(out, "  at work = the pool trees with a build, test, lint or cover Phase span over the sample (the event logs; a tree held and idle is not at work), each count a row; its slot-wait minutes are over the trees at work");
    let _ = writeln!(out, "  work |    - | {COLUMNS}");
    for ((work, _), b) in &rows {
        #[expect(clippy::cast_precision_loss, reason = "a count of trees")]
        let trees = work.unwrap_or(0) as f64;
        let label = work.unwrap_or(0).to_string();
        row_line(out, &label, "-", b, trees * b.secs / 3600.0, limits);
    }
}

// The samples of `window` booked by `key`: the all row, a row a key, the gaps, and the rows' tree-hours (the key's first count
// the trees).
fn bucketed(
    window: &[Sample],
    beside: &Beside,
    env: &Env,
    max: Option<f64>,
    key: impl Fn(&Sample) -> Key,
) -> (Bucket, BTreeMap<Key, Bucket>, usize, f64) {
    let mut all = Bucket::default();
    let mut rows: BTreeMap<Key, Bucket> = BTreeMap::new();
    let mut gaps = 0;
    let mut before: Option<&Sample> = None;
    // each sample's pair with the one before, where counted: the row of the EARLIER sample (what the sampler saw over the span),
    // which the span's seconds and any hand-in or wait inside it are booked to
    let mut booked: Vec<Option<Key>> = Vec::with_capacity(window.len());
    let mut was: Option<Key> = None;
    for s in window {
        let key = key(s);
        let margin = margin_of(s, env, max);
        all.take(s, margin, max);
        let row = rows.entry(key).or_default();
        row.take(s, margin, max);
        let mut counted = None;
        if let Some(b) = before {
            let rises: Vec<(&str, f64)> = COUNTERS
                .iter()
                .filter_map(|k| Some((*k, s.num(k)? - b.num(k)?)))
                .collect();
            if s.at - b.at > GAP_S || rises.iter().any(|(_, r)| *r < 0.0) {
                gaps += 1;
            } else {
                for (key, rise) in rises {
                    *all.stall.entry(key).or_default() += rise;
                    *row.stall.entry(key).or_default() += rise;
                }
                all.secs += s.at - b.at;
                counted = was;
            }
        }
        booked.push(counted);
        before = Some(s);
        was = Some(key);
    }
    for (i, key) in booked.iter().enumerate() {
        if let (Some(key), Some(b)) = (key, i.checked_sub(1).and_then(|j| window.get(j))) {
            rows.entry(*key).or_default().secs += window[i].at - b.at;
        }
    }
    let tree_hours = book(window, &booked, beside, &mut all, &mut rows);
    (all, rows, gaps, tree_hours)
}

// `report [--since <ISO UTC>] [--until <ISO UTC>] [--log <file>]...`: the clone's samples, or each log, as its table.
pub(super) fn cli(args: &[String], env: &Env) -> Reply {
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
            .unwrap_or_default()
    };
    let (since, until) = (flag("--since"), flag("--until"));
    let logs: Vec<PathBuf> = args
        .iter()
        .zip(args.iter().skip(1))
        .filter(|(f, _)| *f == "--log")
        .flat_map(|(_, v)| v.split_whitespace().map(PathBuf::from).collect::<Vec<_>>())
        .collect();
    let mut out = String::new();
    if logs.is_empty() {
        let dir = env.common.join(DIR);
        let text: String = super::files(&dir).iter().map(|p| super::read(p)).collect();
        let (list, skipped) = samples(&text, &since, &until);
        out.push_str(&table(
            &dir.join(FILE).to_string_lossy(),
            &list,
            skipped,
            env,
        ));
    }
    let mut missing = String::new();
    for log in &logs {
        if !log.is_file() {
            let _ = writeln!(missing, "sampler-report: {} is no file", log.display());
            continue;
        }
        let (list, skipped) = samples(&super::read(log), &since, &until);
        out.push_str(&table(&name(log), &list, skipped, env));
    }
    Reply {
        stdout: out,
        ..reply(missing.clone(), i32::from(!missing.is_empty()) * 2)
    }
}

fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests;
