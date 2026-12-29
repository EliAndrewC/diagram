// Whether the lane makes progress, and not only whether it lives. A check that waits for hours on compiler tokens leaves its
// runner alive and its log written to, so neither [`super::stall`] nor the wait finds anything wrong with it. So the watch also
// looks for:
//
// - A slow run ([`SLOW`]): promotion's check (a `snapshot` of the tier whose id has no `run` since) or validation's batch (a
//   `batch` line with no `landed` since, and not awaiting its fix-up) that has run past [`Bounds::slow_x`] times the median of
//   the tier's last [`MEDIAN_N`] green first runs ([`median`]), and no less than [`Bounds::slow_s`]. The line names what its attempt log spent the time on ([`spent`])
//   and the command that clears it.
// - A branch that takes nothing of the work waiting for it: `develop` while `staging` stands ahead of it ([`stuck`]), by promotion's moves
//   alone, since each filing moves it too; or `origin/main` while `develop` does ([`MAIN`]), for [`Bounds::unmoved_s`]. The second is not asked while the switch `validation` is off.
// - The token pool split ([`SPLIT`]): the processes that take compiler tokens (`make`, `cargo`, `rustc`, `karo-gate*` but the
//   memory sampler) would use different counts of the pool ([`split`]), so that those counting more starve the others.
// - A stage whose usual time has grown over days ([`climb`]), which the median above cannot tell, since it grows with the runs.
//
// Each but the last and `develop`'s is said once and then hourly, and none of a tier that a lane hold holds (`super::find`). A slow run is a flag (`super::flag`): it
// stays open until it is answered, and one its change explains ([`Whole::one_off`]) is said once, as a one-off.

use std::collections::{BTreeMap, HashSet};

use serde_json::{json, Value};

use super::stall::{period, said};
use super::twice::Count;
use super::{flag, twice, Finding};

// GUESS knob (`LANE_WATCHDOG_SLOW_X`): how many times its tier's recent median a run may take before it is said. Three leaves
// room for a slow but sound run; the slow check it was set against ran over six times the usual 9 to 14 minutes.
// PROCESS: `COORDINATOR_KEPT_AWAKE.progress_judged`
pub const SLOW_X: f64 = 3.0;
pub const SLOW_KNOB: &str = "LANE_WATCHDOG_SLOW_X";
// GUESS knob (`LANE_WATCHDOG_SLOW_S`): the least time a run must take before it is said, whatever the median. Over 2026-12-22T19:24Z to
// 2026-12-25T01:55Z promotion's median fell to 1.4 to 6.5 minutes, since most of its checks compile little, and 48 of its runs passed three
// times it: 40 ended within 30 minutes, most of them green in 8 to 20, and nothing was to be done about them.
// PROCESS: `COORDINATOR_KEPT_AWAKE.progress_judged`
pub const SLOW_S: f64 = 30.0 * 60.0;
pub const SLOW_S_KNOB: &str = "LANE_WATCHDOG_SLOW_S";
// GUESS knob (`LANE_WATCHDOG_UNMOVED_S`): how long `origin/main` may stand unmoved with work queued for it; `develop` has
// bounds of its own ([`stuck`]).
// PROCESS: `COORDINATOR_KEPT_AWAKE.progress_judged`
pub const UNMOVED_S: f64 = 60.0 * 60.0;
pub const UNMOVED_KNOB: &str = "LANE_WATCHDOG_UNMOVED_S";
// GUESS: a tier's median is taken over its last `MEDIAN_N` green runs; with fewer than `MEDIAN_MIN` there is no median and no
// finding.
// PROCESS: `COORDINATOR_KEPT_AWAKE.progress_judged`
pub const MEDIAN_N: usize = 10;
// PROCESS: `COORDINATOR_KEPT_AWAKE.progress_judged`
pub const MEDIAN_MIN: usize = 3;
// The variable of the token count (`TOKENS` in `rust/gate/crates/rustc/src/rustc/slot/pool.rs`).
pub const TOKENS_VAR: &str = "KARO_BUILD_TOKENS";

// The findings' kinds in the watchdog's log.
pub const SLOW: &str = "slow-run";
pub const DEVELOP: &str = "develop-unmoved";
pub const MAIN: &str = "main-unmoved";
pub const SPLIT: &str = "token-split";

// The bounds, each its knob's value or its default. `again_s` is the stalls' period (`super::stall::Bounds`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub slow_x: f64,
    pub slow_s: f64,
    pub unmoved_s: f64,
    // How long `develop` may stand before a helper is asked, and how long after that before the session is woken ([`stuck`]).
    pub develop_s: f64,
    pub stuck_s: f64,
    pub again_s: f64,
    // The seconds of second compiles that flag a run ([`super::twice`]).
    pub twice_s: f64,
}

impl Bounds {
    // The bounds from `env`, the period `again_s`, a knob that is no number the error.
    //
    // # Errors
    // A knob that is no number.
    pub fn of(env: &dyn Fn(&str) -> Option<String>, again_s: f64) -> Result<Self, String> {
        Ok(Self {
            slow_x: crate::locks::knob(env, SLOW_KNOB, SLOW_X)?,
            slow_s: crate::locks::knob(env, SLOW_S_KNOB, SLOW_S)?,
            unmoved_s: crate::locks::knob(env, UNMOVED_KNOB, UNMOVED_S)?,
            develop_s: crate::locks::knob(env, stuck::DEVELOP_KNOB, stuck::DEVELOP_S)?,
            stuck_s: crate::locks::knob(env, stuck::STUCK_KNOB, stuck::STUCK_S)?,
            again_s,
            twice_s: crate::locks::knob(env, twice::TWICE_KNOB, twice::TWICE_S)?,
        })
    }
}

// A tier as its lines in the lane's log show it: the events that start and end its runs, and the field that names a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tier {
    pub name: &'static str,
    pub start: &'static str,
    pub end: &'static str,
    pub id: &'static str,
    pub check: bool,
    // The tree its checks run in, by its role (`karo_text::layout`), as the build slots' log names it.
    pub tree: &'static str,
}

// Promotion: the correctness tier's snapshots.
pub const CHECK: Tier = Tier {
    name: "promotion's check",
    start: "snapshot",
    end: "run",
    id: "id",
    check: true,
    tree: "check",
};
// Validation: the lane's batches.
pub const LAND: Tier = Tier {
    name: "validation's batch",
    start: "batch",
    end: "landed",
    id: "batch",
    check: false,
    tree: "land",
};

impl Tier {
    // Whether `l` is a line of this tier.
    fn holds(&self, l: &Value) -> bool {
        (l["tier"] == "check") == self.check
    }
}

// The run of `tier` that stands at the end of `lines`: its id and its start in seconds. None where its last start has ended, or
// where a batch awaits its fix-up (a `fixup` line since its last `run`), which has a bound of its own (`FIXUP_STALL_S` in
// `wake.rs`).
#[must_use]
pub fn running(lines: &[Value], tier: &Tier) -> Option<(String, f64)> {
    let mut run: Option<(String, f64)> = None;
    let mut fixing = false;
    for l in lines.iter().filter(|l| tier.holds(l)) {
        let id = l[tier.id].as_str();
        let ours = run.as_ref().is_some_and(|(r, _)| Some(r.as_str()) == id);
        if l["event"] == tier.start {
            run = id
                .zip(l["utc"].as_str().and_then(karo_os::iso::parse))
                .map(|(i, at)| (i.to_owned(), at));
            fixing = false;
        } else if ours && l["event"] == tier.end {
            run = None;
        } else if ours && l["event"] == "fixup" {
            fixing = true;
        } else if ours && l["event"] == "run" {
            fixing = false;
        }
    }
    run.filter(|_| !fixing)
}

// The median minutes of `tier`'s last [`MEDIAN_N`] green runs in `lines`, and how many they were; none under [`MEDIAN_MIN`]. Only
// each run's first end counts, and only a green one ([`green`]). Red runs and the re-runs of their bisection take several times
// as long, so with them in the median a stuck check would pass for an ordinary one.
#[must_use]
pub fn median(lines: &[Value], tier: &Tier) -> Option<(f64, usize)> {
    let mut m: Vec<f64> = firsts(lines, tier)
        .iter()
        .filter_map(|l| l["minutes"].as_f64())
        .collect();
    m.drain(..m.len().saturating_sub(MEDIAN_N));
    if m.len() < MEDIAN_MIN {
        return None;
    }
    let n = m.len();
    Some((mid(m), n))
}

// The first ends of `tier`'s runs in `lines` that are green ([`green`]), in order.
fn firsts<'a>(lines: &'a [Value], tier: &Tier) -> Vec<&'a Value> {
    let mut ended: HashSet<&str> = HashSet::new();
    lines
        .iter()
        .filter(|l| tier.holds(l) && l["event"] == tier.end)
        .filter(|l| ended.insert(l[tier.id].as_str().unwrap_or("")))
        .filter(|l| green(l))
        .collect()
}

// The median of `m`, which holds one figure at least.
fn mid(mut m: Vec<f64>) -> f64 {
    m.sort_by(f64::total_cmp);
    let n = m.len();
    if n % 2 == 1 {
        m[n / 2]
    } else {
        f64::midpoint(m[n / 2 - 1], m[n / 2])
    }
}

// Whether a run's end `l` says that it ran green: its `code` is 0 and its `red` empty (promotion), or its `landed` list is not
// empty (validation).
#[must_use]
pub fn green(l: &Value) -> bool {
    let code = l["code"].as_i64().is_none_or(|c| c == 0);
    let red = l["red"].as_array().is_some_and(|r| !r.is_empty());
    let landed = l["landed"].as_array().is_none_or(|v| !v.is_empty());
    code && !red && landed
}

// What a run spent its time on, as its attempt log shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Spent {
    // The compiler-token waits the log tells of, and their seconds at least: each wait's last `N s so far`.
    pub waits: usize,
    pub waited_s: u64,
    // The test runs it finished (`test result:` lines).
    pub tests: usize,
    // The crates its checks picked and of how many, by the last line that says so (`changed.rs` of the `rustc` crate); none where
    // no line does.
    pub picked: Option<(usize, usize)>,
    // Its first red line (a `FAILED`, a panic, an `error`), if any.
    pub red: Option<String>,
    // Its last line, cut to 160 characters.
    pub last: String,
}

// What marks the line of a token wait (`slot/pool.rs` of the `rustc` crate).
const WAITING: &str = "waiting on a compiler token, ";

// The words that follow a pick's figures in its line (`changed.rs` of the `rustc` crate).
const PICKED: &str = " crate(s) whose own files changed";

// The crates picked and of how many, where the log's line `l` tells of a pick, as `rust-checks: test RUST_OWN=develop: 76 of 76
// crate(s) whose own files changed since its merge base - ...` does.
fn pick(l: &str) -> Option<(usize, usize)> {
    let (n, of) = l.split_once(PICKED)?.0.rsplit_once(" of ")?;
    Some((n.rsplit(' ').next()?.parse().ok()?, of.parse().ok()?))
}

// What the attempt log `text` spent its time on. A wait's line gives its seconds so far, so a figure that falls back is a new
// wait.
#[must_use]
pub fn spent(text: &str) -> Spent {
    let mut s = Spent::default();
    let mut this: u64 = 0;
    for l in text.lines() {
        if let Some(rest) = l.split(WAITING).nth(1) {
            let secs: u64 = rest
                .split(' ')
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            if secs <= this || s.waits == 0 {
                s.waits += 1;
                s.waited_s += secs;
            } else {
                s.waited_s += secs - this;
            }
            this = secs;
        } else if l.starts_with("test result:") {
            s.tests += 1;
        } else if let Some(p) = pick(l) {
            s.picked = Some(p);
        }
        let red =
            l.contains("FAILED") || l.contains("panicked") || l.trim_start().starts_with("error");
        if red && s.red.is_none() {
            s.red = Some(l.trim().chars().take(160).collect());
        }
    }
    s.last = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
        .chars()
        .take(160)
        .collect();
    s
}

// What to do about the slow run whose log `s` shows: `elapsed_s` is its time so far and `log` its path. Its red comes first; then
// the tokens, where it waited on them and finished no test or waited half its time; and else the lane's state.
fn clears(s: &Spent, elapsed_s: f64, log: &str) -> String {
    #[expect(clippy::cast_precision_loss, reason = "seconds in a day")]
    let waited = s.waited_s as f64;
    if let Some(r) = &s.red {
        format!("it holds a red ({r}): make lane shows its state")
    } else if s.waits > 0 && (s.tests == 0 || waited * 2.0 >= elapsed_s) {
        "its time went to compiler-token waits: make slot-tell names who held the tokens, and fewer builders free them \
         (make builders-set N=<fewer> REASON=\"<why>\")"
            .to_owned()
    } else {
        format!("make lane shows its state; tail {log} shows it working")
    }
}

// How wide the run is, for its line: the crates its checks picked and of how many, and how many the build slots' log shows built
// for it so far (`built`). A check that picked every crate is slow for that reason, which the reader cannot tell from its time
// alone.
fn width(picked: Option<(usize, usize)>, built: Option<usize>) -> String {
    let built = built.map(|b| format!("{b} built so far by the build slots' log"));
    let picked = picked.map(|(n, of)| format!("its check picked {n} of {of} crate(s)"));
    let said: Vec<String> = [picked, built].into_iter().flatten().collect();
    if said.is_empty() {
        return "no crate picked or built yet".to_owned();
    }
    said.join(", ")
}

// What the line of a slow run is read from, each handed in so that a test can drive it.
pub struct Reads<'a> {
    // A run's attempt log, its path and text, by the run's id.
    pub attempt: &'a dyn Fn(&str) -> Option<(String, String)>,
    // The crates the build slots' log shows built in the tier's tree since a time; none where it has no such log.
    pub built: &'a dyn Fn(&Tier, f64) -> Option<usize>,
    // What the run of a tier with an id, begun at a time, compiled; none where the event logs hold no build of it.
    pub whole: &'a dyn Fn(&Tier, &str, f64) -> Option<Whole>,
}

// GUESS: how many times what one compile of each crate should take a run's compiling may take and still be a one-off.
// PROCESS: `COORDINATOR_KEPT_AWAKE.compiled_twice_said`
const ONE_OFF_X: f64 = 2.0;

// What a run compiled so far, beside what one compile of each crate should take.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Whole {
    pub count: Count,
    // The minutes that one compile of each crate should take; none with nothing to compare with.
    pub should: Option<f64>,
    // What the change reaches, in words.
    pub change: Option<String>,
}

impl Whole {
    // Whether the run is slow because its change is large and for no other reason: nothing compiled twice, no red, less than half its
    // time spent waiting, at least half spent compiling, and that no more than [`ONE_OFF_X`] times what it should take.
    #[must_use]
    pub fn one_off(&self, s: &Spent, elapsed_s: f64) -> bool {
        #[expect(clippy::cast_precision_loss, reason = "seconds in a day")]
        let waited = s.waited_s as f64;
        let took = self.count.first_s;
        self.count.again == 0
            && s.red.is_none()
            && waited * 2.0 < elapsed_s
            && took * 2.0 >= elapsed_s
            && self.should.is_some_and(|m| took <= ONE_OFF_X * m * 60.0)
    }

    // What the line of a slow run says of it.
    fn said(&self, one_off: bool) -> String {
        let c = &self.count;
        let twice = if c.again == 0 {
            "no crate compiled twice".to_owned()
        } else {
            let (n, m) = (c.again, c.again_s / 60.0);
            format!("{n} crate(s) compiled twice, {m:.1} minutes: {}", c.named())
        };
        let should = self.should.map_or_else(String::new, |m| {
            format!(", where one compile of each should take {m:.1}")
        });
        let change = self
            .change
            .as_deref()
            .unwrap_or("what changed is not known");
        let one = if one_off {
            " - a one-off, by its change"
        } else {
            ""
        };
        format!(
            "{twice}; {} crate(s) compiled once in {:.1} minutes{should}; {change}{one}",
            c.crates,
            c.first_s / 60.0
        )
    }
}

// The finding of `tier`'s run standing in `lines` at `now`, where it is past `b.slow_x` times the median and `b.slow_s`, and not said
// this period by `log`.
#[must_use]
pub fn slow(
    (lines, log): (&[Value], &[Value]),
    tier: &Tier,
    now: f64,
    b: &Bounds,
    reads: &Reads,
) -> Option<Finding> {
    let (id, since) = running(lines, tier)?;
    let (med, n) = median(lines, tier)?;
    let k = format!(
        "{id}#{}",
        period(since, now, (b.slow_x * med * 60.0).max(b.slow_s), b.again_s)?
    );
    if said(log, SLOW, &k) || !flag::may(log, &id, now, b.again_s, false) {
        return None;
    }
    let (path, text) =
        (reads.attempt)(&id).unwrap_or_else(|| ("(no attempt log)".to_owned(), String::new()));
    let s = spent(&text);
    let whole = (reads.whole)(tier, &id, since).unwrap_or_default();
    let one_off = whole.one_off(&s, now - since);
    if !flag::may(log, &id, now, b.again_s, one_off) {
        return None;
    }
    let line = format!(
        "watchdog: {} {id} has run {:.0} minutes, past {}x the median {med:.1} minutes of its last {n} runs - {} - its log {path}: {} \
         compiler-token wait(s), {} s at least; {} test run(s) finished; {}; its last line: {} - {} - {} - {}",
        tier.name,
        ((now - since) / 60.0).floor(),
        b.slow_x,
        width(s.picked, (reads.built)(tier, since)),
        s.waits,
        s.waited_s,
        s.tests,
        s.red.as_deref().map_or_else(|| "no red".to_owned(), |r| format!("red: {r}")),
        s.last,
        whole.said(one_off),
        clears(&s, now - since, &path),
        flag::ask(&id)
    );
    Some(Finding {
        kind: SLOW,
        line,
        evidence: json!({"key": k, "since": super::stamp(since), "run": id, "check": tier.check, "median": med, "waited_s": s.waited_s,
            "tests": s.tests, "picked": s.picked, "flag": id, "one_off": one_off, "twice": whole.count.again,
            "twice_s": whole.count.again_s}),
    })
}

// A branch the lane moves: its name, since when (seconds) it has taken nothing of the work waiting for it, the branch it takes that from, and how many commits that one
// stands ahead of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    pub kind: &'static str,
    pub name: &'static str,
    pub over: &'static str,
    pub moved: Option<f64>,
    pub behind: usize,
}

// The finding of `br` unmoved past `b.unmoved_s` at `now` with commits waiting for it, not said this period by `log`.
#[must_use]
pub fn unmoved(br: &Branch, log: &[Value], now: f64, b: &Bounds) -> Option<Finding> {
    let since = br.moved.filter(|_| br.behind > 0)?;
    let k = format!(
        "{}#{}",
        super::stamp(since),
        period(since, now, b.unmoved_s, b.again_s)?
    );
    if said(log, br.kind, &k) {
        return None;
    }
    let line = format!(
        "watchdog: {} has taken no waiting work for {:.0} minutes (since {}) while {} stands {} commit(s) ahead of it; \
         make lane shows what runs toward it and why",
        br.name,
        ((now - since) / 60.0).floor(),
        super::stamp(since),
        br.over,
        br.behind
    );
    Some(Finding {
        kind: br.kind,
        line,
        evidence: json!({"key": k, "since": super::stamp(since), "behind": br.behind}),
    })
}

// A process that takes compiler tokens: its pid, its name and the count its `KARO_BUILD_TOKENS` sets, none where it is unset or no
// number, which the pool reads as its default (`slot/pool.rs` of the `rustc` crate).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taker {
    pub pid: u32,
    pub comm: String,
    pub tokens: Option<usize>,
}

// The counts `takers` would use of the pool, whose default is `pool`, each with its takers, in order; none where they agree. A
// taker that sets the default's own number agrees with one that sets nothing.
#[must_use]
pub fn split(takers: &[Taker], pool: usize) -> Option<BTreeMap<usize, Vec<&Taker>>> {
    let mut by: BTreeMap<usize, Vec<&Taker>> = BTreeMap::new();
    for t in takers {
        by.entry(t.tokens.unwrap_or(pool)).or_default().push(t);
    }
    (by.len() > 1).then_some(by)
}

// The finding of the pool, its default `pool`, split among `takers` at `now`, not said this period by `log`. A split has no known start, so its key is
// the counts and the number of the period since the epoch.
#[must_use]
pub fn token_split(
    (takers, pool): (&[Taker], usize),
    log: &[Value],
    now: f64,
    b: &Bounds,
) -> Option<Finding> {
    let by = split(takers, pool)?;
    let said_as = |n: usize| {
        if n == pool {
            format!("{n} (the pool's default)")
        } else {
            format!("{TOKENS_VAR}={n}")
        }
    };
    let k = format!(
        "{}#{}",
        by.keys()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join("|"),
        period(0.0, now, 0.0, b.again_s).unwrap_or(0)
    );
    if said(log, SPLIT, &k) {
        return None;
    }
    let sides: Vec<String> = by
        .iter()
        .map(|(n, ts)| {
            let some: Vec<String> = ts
                .iter()
                .take(4)
                .map(|t| format!("{} {}", t.comm, t.pid))
                .collect();
            format!(
                "{}: {} process(es) ({})",
                said_as(*n),
                ts.len(),
                some.join(", ")
            )
        })
        .collect();
    let line = format!(
        "watchdog: the compiler-token pool is read at {} counts - {} - one machine has one pool (499 T83), so the side counting more \
         starves the other: start the side that sets {TOKENS_VAR} again with it unset (a runner: make lane-stop TIER=<lane|check>, \
         then make lane-start TIER=<lane|check>, which drops the variable: 502 T28)",
        by.len(),
        sides.join("; ")
    );
    Some(Finding {
        kind: SPLIT,
        line,
        evidence: json!({"key": k, "counts": by.iter().map(|(n, ts)| json!({"tokens": n, "pids": ts.iter().map(|t| t.pid).collect::<Vec<_>>()})).collect::<Vec<_>>()}),
    })
}

// What the progress checks read, gathered once a check.
#[derive(Debug, Clone, Default)]
pub struct Seen {
    // The lane's log.
    pub lines: Vec<Value>,
    pub develop: Option<Branch>,
    pub main: Option<Branch>,
    // The mends of a red promotion recorded and not yet proved by a batch, each as its owed line.
    pub mends: Vec<String>,
    pub takers: Vec<Taker>,
    // The compiler tokens a process that sets no count uses.
    pub pool: usize,
}

// Every progress finding of `seen` at `now` that `log` has not said this period, in the order of the module's comment. `reads`
// gives what a slow run's line needs.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.progress_judged`
pub fn found(seen: &Seen, log: &[Value], now: f64, b: &Bounds, reads: &Reads) -> Vec<Finding> {
    let mut out: Vec<Finding> = [CHECK, LAND]
        .iter()
        .filter_map(|t| slow((&seen.lines, log), t, now, b, reads))
        .collect();
    if let Some(br) = &seen.develop {
        out.extend(stuck::found(br, &seen.lines, log, now, b, &seen.mends));
    }
    out.extend(seen.main.iter().filter_map(|br| unmoved(br, log, now, b)));
    out.extend(token_split((&seen.takers, seen.pool), log, now, b));
    out.extend(climb::found(&seen.lines, log, now));
    out
}

// `found`, the findings that hold a run's time to that of earlier runs, each with the machine's load over the two: the run's own hours beside
// the day before it, and a climb's last day beside the week it is held against.
#[must_use]
pub fn with_load(common: &std::path::Path, mut found: Vec<Finding>, now: f64) -> Vec<Finding> {
    for f in &mut found {
        let since = f.evidence["since"].as_str().and_then(karo_os::iso::parse);
        let (before, last) = match (f.kind, since) {
            (SLOW, Some(at)) => ((at - climb::DAY_S, at), (at, now)),
            (climb::CLIMB, _) => climb::spans(now),
            _ => continue,
        };
        f.line += " - ";
        f.line += &karo_lane_facts::machine_load::beside(common, before, last);
    }
    found
}

pub mod climb;
pub mod live;
pub mod stuck;

#[cfg(test)]
mod tests;
