// THE WATCHDOG JUDGES PROGRESS, NOT LIVENESS (501 T34; the GM 2026-12-21: "I thought that we had some kind of watchdog in place to
// see whether or not things were stuck. So why didn't that catch this?"). On 2026-12-21 promotion's checks ran 88 and 73 minutes
// (check-3483, check-3484) against a 9 to 14 minute norm, then check-3485 sat 75 minutes with no test finished, its log only
// `waiting on a compiler token` (builders on a 12-token pool, the runners on 8); develop stood unmoved 14:00Z to 18:13Z. Every runner
// lived and logged, so no finding of [`super::stall`] or the wait's held. So the watch finds, besides:
//
// - A SLOW RUN ([`SLOW`]): promotion's check (a `snapshot` of the tier with no `run` of its id since) or validation's batch (a
//   `batch` line with no `landed` since, not awaiting its fix-up) running past [`Bounds::slow_x`] times the median of the tier's
//   last [`MEDIAN_N`] green first runs ([`median`]), named with what its attempt log spent the time on ([`spent`]: the compiler-token waits, the
//   test runs finished, a red, its last line) and the command that clears it;
// - A BRANCH UNMOVED ([`DEVELOP`], [`MAIN`]): `develop` unmoved [`Bounds::unmoved_s`] while `staging` stands ahead of it, or
//   `origin/main` while `develop` stands ahead of it (its reflog's last move; none under the switch `validation` off, 489 T08);
// - THE TOKEN POOL SPLIT ([`SPLIT`], 499 T83's one pool): the processes that take compiler tokens (`make`, `cargo`, `rustc`,
//   `l7r-gate*`) reading `L7R_BUILD_TOKENS` at different counts ([`split`]).
//
// A held tree with no builder is `super::orphan`'s finding (its report's STATE line named since 501 T34). Each is said once, then
// hourly, as `super::stall`'s are, and like them not under a recorded lane hold (`super::find`).

use serde_json::{json, Value};

use super::stall::{period, said};
use super::Finding;

// GUESS knob (`LANE_WATCHDOG_SLOW_X`, 501 T34): how many times its tier's recent median a run may take before it is said. Three, as
// the task line starts it: check-3483's 88 minutes was over six times the 9 to 14 minute norm, a slow but sound run well under three.
// PROCESS: GUESS
pub const SLOW_X: f64 = 3.0;
// The knob's variable.
pub const SLOW_KNOB: &str = "LANE_WATCHDOG_SLOW_X";
// GUESS knob (`LANE_WATCHDOG_UNMOVED_S`, 501 T34): how long `develop` or `origin/main` may stand unmoved with work queued for it. An
// hour: four of promotion's 9 to 14 minute checks.
// PROCESS: GUESS
pub const UNMOVED_S: f64 = 60.0 * 60.0;
// The knob's variable.
pub const UNMOVED_KNOB: &str = "LANE_WATCHDOG_UNMOVED_S";
// GUESS: the runs a tier's median is taken over, and the fewest it is taken from (fewer: no median, no finding).
// PROCESS: GUESS
pub const MEDIAN_N: usize = 10;
// PROCESS: GUESS
pub const MEDIAN_MIN: usize = 3;
// The token count's variable (`rustc`'s `slot/pool.rs` `TOKENS`).
pub const TOKENS_VAR: &str = "L7R_BUILD_TOKENS";

// The findings' kinds, in the watchdog's log.
pub const SLOW: &str = "slow-run";
pub const DEVELOP: &str = "develop-unmoved";
pub const MAIN: &str = "main-unmoved";
pub const SPLIT: &str = "token-split";

// The bounds, each its knob's or its default; `again_s` the stalls' period (`super::stall::Bounds`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub slow_x: f64,
    pub unmoved_s: f64,
    pub again_s: f64,
}

impl Bounds {
    // The bounds from `env`, the period `again_s`, a knob that is no number the error.
    //
    // # Errors
    // A knob that is no number.
    pub fn of(env: &dyn Fn(&str) -> Option<String>, again_s: f64) -> Result<Self, String> {
        Ok(Self {
            slow_x: crate::locks::knob(env, SLOW_KNOB, SLOW_X)?,
            unmoved_s: crate::locks::knob(env, UNMOVED_KNOB, UNMOVED_S)?,
            again_s,
        })
    }
}

// A runner's tier as its lines in the lane's log show it: its runs' start and end events and the field naming a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tier {
    pub name: &'static str,
    pub start: &'static str,
    pub end: &'static str,
    pub id: &'static str,
    pub check: bool,
    // The tree its checks run in, by its role (`l7r_base::layout`), as the build slots' log names it.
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

// The run of `tier` standing at the end of `lines`: its id and start (seconds); none where its last start has ended, or where a
// batch awaits its fix-up (a `fixup` line since its last `run`, `super::super::wake`'s `FIXUP_STALL_S` its bound).
#[must_use]
pub fn running(lines: &[Value], tier: &Tier) -> Option<(String, f64)> {
    let mut run: Option<(String, f64)> = None;
    let mut fixing = false;
    for l in lines.iter().filter(|l| tier.holds(l)) {
        let id = l[tier.id].as_str();
        let ours = run.as_ref().is_some_and(|(r, _)| Some(r.as_str()) == id);
        if l["event"] == tier.start {
            run = id
                .zip(l["utc"].as_str().and_then(l7r_base::iso::parse))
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

// The median minutes of `tier`'s last [`MEDIAN_N`] green runs in `lines` - each run's first end, its `minutes`, kept where it ran
// green ([`green`]) - and how many; none under [`MEDIAN_MIN`]. WHY green and first: on 2026-12-21 the last ten ends of promotion
// (red runs and their bisection's re-runs among them) had a median of 38 minutes by check-3485, so three times it (115) would have
// said nothing of its 75; its green first runs' median was 5 to 9 minutes, the norm the GM named.
#[must_use]
pub fn median(lines: &[Value], tier: &Tier) -> Option<(f64, usize)> {
    let mut ended: Vec<&str> = Vec::new();
    let mut m: Vec<f64> = Vec::new();
    for l in lines
        .iter()
        .filter(|l| tier.holds(l) && l["event"] == tier.end)
    {
        let id = l[tier.id].as_str().unwrap_or("");
        if ended.contains(&id) {
            continue;
        }
        ended.push(id);
        m.extend(l["minutes"].as_f64().filter(|_| green(l)));
    }
    m.drain(..m.len().saturating_sub(MEDIAN_N));
    if m.len() < MEDIAN_MIN {
        return None;
    }
    m.sort_by(f64::total_cmp);
    let n = m.len();
    let mid = if n % 2 == 1 {
        m[n / 2]
    } else {
        f64::midpoint(m[n / 2 - 1], m[n / 2])
    };
    Some((mid, n))
}

// Whether a run's end `l` says it ran green: its `code` 0 and no `red` (promotion), or a `landed` list not empty (validation).
#[must_use]
pub fn green(l: &Value) -> bool {
    let code = l["code"].as_i64().is_none_or(|c| c == 0);
    let red = l["red"].as_array().is_some_and(|r| !r.is_empty());
    let landed = l["landed"].as_array().is_none_or(|v| !v.is_empty());
    code && !red && landed
}

// What a run's attempt log spent its time on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Spent {
    // The compiler-token waits it said, and their seconds at least (each wait's last `N s so far`).
    pub waits: usize,
    pub waited_s: u64,
    // The test runs it finished (`test result:` lines).
    pub tests: usize,
    // The crates its checks picked and of how many (`rustc`'s `changed.rs`, the line of its last such pick); none where no line says.
    pub picked: Option<(usize, usize)>,
    // Its first red line (a `FAILED`, a panic, an `error`), if any.
    pub red: Option<String>,
    // Its last line, cut to 160 characters.
    pub last: String,
}

// The marker of a token wait's line (`rustc`'s `slot/pool.rs`, 477 T700).
const WAITING: &str = "waiting on a compiler token, ";

// The words after a pick's figures in its line (`rustc`'s `changed.rs`).
const PICKED: &str = " crate(s) whose own files changed";

// The crates picked and of how many, where the log's line `l` says a pick: `rust-checks: test RUST_OWN=develop: 76 of 76 crate(s)
// whose own files changed since its merge base - ...`.
fn pick(l: &str) -> Option<(usize, usize)> {
    let (n, of) = l.split_once(PICKED)?.0.rsplit_once(" of ")?;
    Some((n.rsplit(' ').next()?.parse().ok()?, of.parse().ok()?))
}

// What the attempt log `text` spent its time on: a wait's seconds fall back to a new wait.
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

// The command that clears a run whose log `s` shows, `elapsed_s` its time so far and `log` its path: its red first; then the
// tokens, where it waited on them and finished no test (check-3485: 11 waits logged, none finished) or waited half its time; else
// the lane's state.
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

// How wide the run was, for its line: the crates its checks picked and of how many, and how many the build slots' log shows built for
// it so far (`built`). WHY (502 T36): check-3583 ran past 100 minutes having picked 76 of 76, which its line did not say.
fn width(picked: Option<(usize, usize)>, built: Option<usize>) -> String {
    let built = built.map(|b| format!("{b} built so far by the build slots' log"));
    let picked = picked.map(|(n, of)| format!("its check picked {n} of {of} crate(s)"));
    let said: Vec<String> = [picked, built].into_iter().flatten().collect();
    if said.is_empty() {
        return "no crate picked or built yet".to_owned();
    }
    said.join(", ")
}

// What a slow run's line reads of it, each a seam a test drives.
pub struct Reads<'a> {
    // The run's attempt log (its path and text) by its id.
    pub attempt: &'a dyn Fn(&str) -> Option<(String, String)>,
    // The crates the build slots' log shows built in the tier's tree since a time; none where it has no such log.
    pub built: &'a dyn Fn(&Tier, f64) -> Option<usize>,
}

// The slow run of `tier` in `lines` at `now`, past `b.slow_x` times its median and not said this period by `log`, read through
// `reads`.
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
        period(since, now, b.slow_x * med * 60.0, b.again_s)?
    );
    if said(log, SLOW, &k) {
        return None;
    }
    let (path, text) =
        (reads.attempt)(&id).unwrap_or_else(|| ("(no attempt log)".to_owned(), String::new()));
    let s = spent(&text);
    let line = format!(
        "watchdog: {} {id} has run {:.0} minutes, past {}x the median {med:.1} minutes of its last {n} runs - {} - its log {path}: {} \
         compiler-token wait(s), {} s at least; {} test run(s) finished; {}; its last line: {} - {}",
        tier.name,
        ((now - since) / 60.0).floor(),
        b.slow_x,
        width(s.picked, (reads.built)(tier, since)),
        s.waits,
        s.waited_s,
        s.tests,
        s.red.as_deref().map_or_else(|| "no red".to_owned(), |r| format!("red: {r}")),
        s.last,
        clears(&s, now - since, &path)
    );
    Some(Finding {
        kind: SLOW,
        line,
        evidence: json!({"key": k, "since": super::stamp(since), "run": id, "median": med, "waited_s": s.waited_s,
            "tests": s.tests, "picked": s.picked}),
    })
}

// A branch the lane moves: its name, its last move (seconds), what it waits on and how many commits that stands ahead of it.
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
        "watchdog: {} has not moved for {:.0} minutes (since {}) while {} stands {} commit(s) ahead of it - nothing reaches it; \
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

// A process that takes compiler tokens: its pid, its name and its `L7R_BUILD_TOKENS` (none: unset, the pool's default).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taker {
    pub pid: u32,
    pub comm: String,
    pub tokens: Option<String>,
}

// The counts `takers` read the pool at, each with its takers, in order; none where they agree.
#[must_use]
pub fn split(takers: &[Taker]) -> Option<Vec<(Option<String>, Vec<&Taker>)>> {
    let mut by: Vec<(Option<String>, Vec<&Taker>)> = Vec::new();
    for t in takers {
        match by.iter_mut().find(|(v, _)| *v == t.tokens) {
            Some((_, ts)) => ts.push(t),
            None => by.push((t.tokens.clone(), vec![t])),
        }
    }
    by.sort_by(|a, b| a.0.cmp(&b.0));
    (by.len() > 1).then_some(by)
}

// The finding of the pool split among `takers` at `now`, not said this period by `log` (keyed by the counts and the period's count).
#[must_use]
pub fn token_split(takers: &[Taker], log: &[Value], now: f64, b: &Bounds) -> Option<Finding> {
    let by = split(takers)?;
    let said_as = |v: &Option<String>| {
        v.as_deref().map_or_else(
            || "unset (the pool's default)".to_owned(),
            |n| format!("{TOKENS_VAR}={n}"),
        )
    };
    let k = format!(
        "{}#{}",
        by.iter()
            .map(|(v, _)| said_as(v))
            .collect::<Vec<_>>()
            .join("|"),
        period(0.0, now, 0.0, b.again_s).unwrap_or(0)
    );
    if said(log, SPLIT, &k) {
        return None;
    }
    let sides: Vec<String> = by
        .iter()
        .map(|(v, ts)| {
            let some: Vec<String> = ts
                .iter()
                .take(4)
                .map(|t| format!("{} {}", t.comm, t.pid))
                .collect();
            format!(
                "{}: {} process(es) ({})",
                said_as(v),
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
        evidence: json!({"key": k, "counts": by.iter().map(|(v, ts)| json!({"tokens": v, "pids": ts.iter().map(|t| t.pid).collect::<Vec<_>>()})).collect::<Vec<_>>()}),
    })
}

// What the progress checks read, once a check.
#[derive(Debug, Clone, Default)]
pub struct Seen {
    // The lane's log.
    pub lines: Vec<Value>,
    pub develop: Option<Branch>,
    pub main: Option<Branch>,
    pub takers: Vec<Taker>,
}

// Every progress finding of `seen` at `now`, not said this period by `log`, in the module doc's order; `reads` a run's.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn found(seen: &Seen, log: &[Value], now: f64, b: &Bounds, reads: &Reads) -> Vec<Finding> {
    let mut out: Vec<Finding> = [CHECK, LAND]
        .iter()
        .filter_map(|t| slow((&seen.lines, log), t, now, b, reads))
        .collect();
    for br in [&seen.develop, &seen.main].into_iter().flatten() {
        out.extend(unmoved(br, log, now, b));
    }
    out.extend(token_split(&seen.takers, log, now, b));
    out
}

pub mod live;

#[cfg(test)]
mod tests;
