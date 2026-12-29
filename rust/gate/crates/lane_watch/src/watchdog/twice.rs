// What a run compiled twice: a promotion check, a batch or a builder's check that built a crate it had already built, with nothing changed
// between. A run's time alone cannot tell this from a large change, so the watch counts it.
//
// WHY: on 2026-12-25 the session was woken twice on check-4027 by its time, and put that down to a base library's change without looking.
// Most of its 39 minutes were crates compiled a second time, since one crate had turned on a feature of a shared library that the others
// had not.
//
// A run is the event log's `Phase` rows of one tree with one `run`, the pid of the outermost make. No source is edited inside one run. A
// `build`, `check` or `cover-build` row that compiled something is a second compile where an earlier green row of the same step had built
// every crate it names ([`count`]). A row is written at its build's end, so a build still going is not counted yet.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use super::Finding;

// GUESS knob (`LANE_WATCHDOG_TWICE_S`): the seconds of second compiles in one run that wake the session. On the promotion checks of
// 2026-12-25 the four with one cause passed it by minute 16, and the two ordinary ones beside them compiled nothing twice.
// PROCESS: `COORDINATOR_KEPT_AWAKE.compiled_twice_said`
pub const TWICE_S: f64 = 5.0 * 60.0;
pub const TWICE_KNOB: &str = "LANE_WATCHDOG_TWICE_S";
// GUESS: how long after a run's last second compile it is still said, for a session that was at work while the run went on. Older ones are
// history, which `make slow-run RUN=` still reads.
// PROCESS: `COORDINATOR_KEPT_AWAKE.compiled_twice_said`
pub const FRESH_S: f64 = 60.0 * 60.0;

// The finding's kind in the watchdog's log.
pub const KIND: &str = "compiled-twice";
// The steps whose rows are compiles of crates they name.
const STEPS: [&str; 3] = ["build", "check", "cover-build"];
// PROCESS: NONE - the builds one line names before it counts the rest
const SHOWN: usize = 3;

// One compile, as its row gives it.
#[derive(Debug, Clone, PartialEq)]
pub struct Build {
    pub clone: String,
    pub run: u64,
    pub make: String,
    pub step: String,
    pub from: f64,
    pub to: f64,
    pub green: bool,
    pub crates: Vec<String>,
    // The crates cargo built afresh; none where the row does not say, as a red one.
    pub compiled: usize,
}

impl Build {
    // The compile the row `v` tells of; none for any other row, or one with no `run`.
    #[must_use]
    pub fn of(v: &Value) -> Option<Self> {
        let text = |k: &str| v[k].as_str().map(str::to_owned);
        let step = text("step").filter(|s| v["ev"] == "Phase" && STEPS.contains(&s.as_str()))?;
        let crates = v["crates"].as_array()?.iter();
        Some(Self {
            clone: text("clone")?,
            run: v["run"].as_u64()?,
            make: text("make").unwrap_or_default(),
            step,
            from: karo_os::iso::parse(v["t0"].as_str()?)?,
            to: karo_os::iso::parse(v["t1"].as_str()?)?,
            green: v["code"] == 0,
            crates: crates
                .filter_map(|c| c.as_str().map(str::to_owned))
                .collect(),
            compiled: usize::try_from(v["compiled"].as_u64().unwrap_or(0)).unwrap_or(0),
        })
    }

    fn seconds(&self) -> f64 {
        (self.to - self.from).max(0.0)
    }
}

// What one run compiled: the crates and seconds of its first compiles, and those of its second ones with the builds that made them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Count {
    pub crates: usize,
    pub first_s: f64,
    pub again: usize,
    pub again_s: f64,
    // Each second compile: what it built, the crates it compiled, its seconds.
    pub builds: Vec<(String, usize, f64)>,
    // When the last second compile ended, and when the second ones passed a bound ([`Count::passed`]).
    pub last: f64,
    pub(super) ends: Vec<(f64, f64)>,
}

impl Count {
    // When the seconds of second compiles reached `bound`; none where they did not.
    #[must_use]
    pub fn passed(&self, bound: f64) -> Option<f64> {
        self.ends.iter().find(|(_, s)| *s >= bound).map(|(t, _)| *t)
    }

    // The builds that took longest, for a line: at most [`SHOWN`], the rest counted.
    #[must_use]
    pub fn named(&self) -> String {
        let mut by: Vec<&(String, usize, f64)> = self.builds.iter().collect();
        by.sort_by(|a, b| b.2.total_cmp(&a.2));
        let mut said: Vec<String> = by
            .iter()
            .take(SHOWN)
            .map(|(name, n, s)| format!("{name} ({n} crate(s), {:.1} min)", s / 60.0))
            .collect();
        if by.len() > SHOWN {
            said.push(format!("{} more build(s)", by.len() - SHOWN));
        }
        said.join(", ")
    }
}

// The count over one run's `builds`, in any order.
#[must_use]
pub fn count<'a>(builds: impl IntoIterator<Item = &'a Build>) -> Count {
    let mut builds: Vec<&Build> = builds.into_iter().collect();
    builds.sort_by(|a, b| a.to.total_cmp(&b.to));
    let mut done: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut c = Count::default();
    for b in builds {
        let keys = || b.crates.iter().map(|k| (b.step.as_str(), k.as_str()));
        if b.compiled > 0 && !b.crates.is_empty() && keys().all(|k| done.contains(&k)) {
            c.again += b.compiled;
            c.again_s += b.seconds();
            c.last = b.to;
            c.ends.push((b.to, c.again_s));
            let name = match b.crates.as_slice() {
                [one] => one.clone(),
                many => format!("{} crates together", many.len()),
            };
            c.builds.push((name, b.compiled, b.seconds()));
        } else {
            c.crates += b.compiled;
            c.first_s += b.seconds();
        }
        if b.green {
            done.extend(keys());
        }
    }
    c
}

// The builds of each run, by its tree and pid.
#[must_use]
pub fn runs(builds: &[Build]) -> BTreeMap<(&str, u64), Vec<&Build>> {
    let mut by: BTreeMap<(&str, u64), Vec<&Build>> = BTreeMap::new();
    for b in builds {
        by.entry((&b.clone, b.run)).or_default().push(b);
    }
    by
}

// The seconds one crate's compile usually takes: over the first compiles of every run in `builds` but `of`, their seconds by their crates.
// None where there is no other run.
#[must_use]
pub fn usual(builds: &[Build], of: (&str, u64)) -> Option<f64> {
    let (n, s) = runs(builds)
        .into_iter()
        .filter(|(k, _)| *k != of)
        .map(|(_, b)| count(b))
        .fold((0, 0.0), |(n, s), c| (n + c.crates, s + c.first_s));
    #[expect(clippy::cast_precision_loss, reason = "a day's crates")]
    let each = s / n as f64;
    (n > 0).then_some(each)
}

// The libraries that a run's output `text` says were built twice, with the features that differ: what its `BUILT TWICE:` lines
// (`kept/twice.rs` of the `rustc` crate) name between these words. None where it has no such line.
const LINE: &str = "BUILT TWICE: ";
const AFTER: &str = "after the joined build: ";
const ENDS: [&str; 2] = [", and what is built on it", ". No feature of them"];

#[must_use]
pub fn library(text: &str) -> Option<String> {
    let mut seen: Vec<&str> = Vec::new();
    for l in text.lines().filter(|l| l.contains(LINE)) {
        let named = l.split_once(AFTER).map_or(l, |(_, rest)| rest);
        let end = ENDS.iter().find_map(|e| named.find(e));
        let named = &named[..end.unwrap_or(named.len())];
        if !seen.contains(&named) {
            seen.push(named);
        }
    }
    (!seen.is_empty()).then(|| seen.join("; "))
}

// What the line says of the library: its name and features, or that the output names none and where to look.
#[must_use]
pub fn said_library(library: Option<&str>) -> String {
    library.map_or_else(
        || {
            "its output has no BUILT TWICE line, so the library is not known: compare the features the crates ask of the libraries they \
             share (make static names a split feature set)"
                .to_owned()
        },
        |l| format!("the library built twice: {l}"),
    )
}

// A run as the lines call it: its name, and the tier it belongs to, where it is one of the lane's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub run: String,
    pub tier: Option<super::progress::Tier>,
}

// What [`found`] asks beside the rows, each handed in so that a test can drive it.
pub struct Reads<'a> {
    // The name of the run whose first build of a tree began at a time: `(clone, pid, start)`.
    pub name: &'a dyn Fn(&str, u64, f64) -> Named,
    // The output of the run in a tree, `(its name, clone, start)`.
    pub output: &'a dyn Fn(&Named, &str, f64) -> Option<String>,
}

// The finding of each run in `builds` whose second compiles had taken `bound` seconds by `now` and that `log` holds no flag of.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.compiled_twice_said`
pub fn found(builds: &[Build], log: &[Value], now: f64, bound: f64, reads: &Reads) -> Vec<Finding> {
    runs(builds)
        .into_iter()
        .filter_map(|((clone, pid), own)| {
            let c = count(own.iter().copied());
            c.passed(bound).filter(|_| now - c.last < FRESH_S)?;
            let start = own.iter().map(|b| b.from).fold(now, f64::min);
            let named = (reads.name)(clone, pid, start);
            if super::flag::known(log, &named.run) {
                return None;
            }
            let library = library(&(reads.output)(&named, clone, start).unwrap_or_default());
            let what = named
                .tier
                .map_or_else(|| format!("make {}", own[0].make), |t| t.name.to_owned());
            let line = format!(
                "watchdog: {what} {} has compiled {} crate(s) a second time with nothing changed between, {:.1} minutes so far - {} - {} - \
                 {}",
                named.run,
                c.again,
                c.again_s / 60.0,
                c.named(),
                said_library(library.as_deref()),
                super::flag::ask(&named.run)
            );
            Some(Finding {
                kind: KIND,
                line,
                evidence: json!({"flag": named.run, "tier": named.tier.map(|t| t.tree), "twice": c.again, "twice_s": c.again_s,
                    "library": library}),
            })
        })
        .collect()
}

pub mod live;

#[cfg(test)]
pub(super) mod tests;
