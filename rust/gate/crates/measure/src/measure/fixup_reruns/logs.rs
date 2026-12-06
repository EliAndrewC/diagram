//! What `measure fixup-reruns` reads of one attempt's log (468 T251, 468 T223's method): the hooks-test lines - the suites kept
//! across a fix-up, the green and unchanged counts, the `ran` line's shards and the red suites - the rust-checks lines a check at a
//! time, and the cover step's seconds. A log's terminal color codes are taken out first: the gate's headings carry them.

use std::collections::BTreeSet;

/// A log's text with its terminal color codes (`ESC [ ... <letter>`) taken out.
#[must_use]
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // the code runs to its first letter, which ends it
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Shards summed: how many, their seconds added up (a load measure - the shards run side by side) and the longest one's.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Spent {
    pub shards: usize,
    pub seconds: f64,
    pub longest: f64,
}

impl Spent {
    /// The shards given, summed.
    pub fn of<'a>(seconds: impl IntoIterator<Item = &'a f64>) -> Self {
        seconds.into_iter().fold(Self::default(), |s, &t| Self {
            shards: s.shards + 1,
            seconds: s.seconds + t,
            longest: s.longest.max(t),
        })
    }
}

/// The `hooks-test: ran` line's shards, each name (`<suite>` or `<suite>.<n>`) with its seconds.
#[must_use]
pub fn shards(log: &str) -> Vec<(String, f64)> {
    log.lines()
        .filter_map(|l| l.strip_prefix("hooks-test: ran "))
        .flat_map(|r| r.split(", "))
        .filter_map(|e| {
            let (name, secs) = e.trim().rsplit_once(' ')?;
            Some((name.to_owned(), secs.strip_suffix('s')?.parse().ok()?))
        })
        .collect()
}

/// The suite a shard belongs to: `l7r-gate.sh.3` is `l7r-gate.sh`'s third shard, `entry-gate.sh` a suite run whole.
#[must_use]
pub fn suite_of(shard: &str) -> &str {
    match shard.rsplit_once('.') {
        Some((suite, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => suite,
        _ => shard,
    }
}

/// The shards of `ran` whose suite is one of `suites`, summed: the kept suites priced at the red attempt.
#[must_use]
pub fn priced(ran: &[(String, f64)], suites: &BTreeSet<String>) -> Spent {
    Spent::of(
        ran.iter()
            .filter(|(name, _)| suites.contains(suite_of(name)))
            .map(|(_, s)| s),
    )
}

/// One attempt's hooks-test lines.
#[derive(Debug, Default)]
pub struct Hooks {
    /// The suites kept across a fix-up, not run (`hooks-test: <suite> kept across fix-up ...`).
    pub kept: BTreeSet<String>,
    /// The summary's green and unchanged counts, None where the run printed none (a red run stops before it).
    pub counts: Option<(usize, usize)>,
    /// The red suites (`hooks-test FAILED: <suite> ...`).
    pub failed: BTreeSet<String>,
    /// The `ran` line's shards, summed.
    pub ran: Spent,
}

impl Hooks {
    /// The suites run: the green ones and the red.
    #[must_use]
    pub fn run(&self) -> Option<usize> {
        self.counts.map(|(green, _)| green + self.failed.len())
    }
}

/// The hooks-test lines of `log` (already [`plain`]).
#[must_use]
pub fn hooks(log: &str) -> Hooks {
    let mut out = Hooks {
        ran: Spent::of(shards(log).iter().map(|(_, s)| s)),
        ..Hooks::default()
    };
    for line in log.lines() {
        if let Some(rest) = line.strip_prefix("hooks-test FAILED: ") {
            out.failed
                .extend(rest.split_whitespace().map(str::to_owned));
        } else if let Some(rest) = line.strip_prefix("hooks-test: ") {
            if let Some((suite, _)) = rest.split_once(" kept across fix-up ") {
                out.kept.insert(suite.to_owned());
            } else if let Some((green, after)) = rest.split_once(" guard suites green, ") {
                let unchanged = after.split(' ').next().and_then(|n| n.parse().ok());
                out.counts = green.parse().ok().zip(unchanged);
            }
        }
    }
    out
}

/// One crate check's lines in an attempt (`format`, `lint`, `cover`, ...).
#[derive(Debug, Default)]
pub struct Check {
    pub name: String,
    /// The crates it named as run: `<check> on <crate>:`, `<check> report <crate>`, `<check> FAILED on <crate>`.
    pub named: BTreeSet<String>,
    /// The largest `<check> clean on <N> crate(s)`: every crate it stood green over, the unchanged and kept among them.
    pub clean: usize,
    pub unchanged: BTreeSet<String>,
    pub kept: BTreeSet<String>,
    pub failed: BTreeSet<String>,
}

impl Check {
    /// The crates it ran: those it stood clean over less those that stood unchanged or kept, or those it named as run, whichever is
    /// more (a red check prints no clean line).
    #[must_use]
    pub fn run(&self) -> usize {
        let stood = self.unchanged.union(&self.kept).count();
        self.clean.saturating_sub(stood).max(self.named.len())
    }
}

/// The text up to `end`, or all of it.
fn upto<'a>(text: &'a str, end: &str) -> &'a str {
    text.split_once(end).map_or(text, |(head, _)| head)
}

/// The rust-checks lines of `log` (already [`plain`]), a check each, in the order each first appears.
#[must_use]
pub fn checks(log: &str) -> Vec<Check> {
    let mut out: Vec<Check> = Vec::new();
    for line in log.lines() {
        let Some((name, tail)) = line
            .strip_prefix("rust-checks: ")
            .and_then(|r| r.split_once(' '))
        else {
            continue;
        };
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') {
            continue;
        }
        let Some(said) = said(tail) else {
            continue;
        };
        let check = entry(&mut out, name);
        let set = match said {
            Said::Unchanged(c) => (&mut check.unchanged, c),
            Said::Kept(c) => (&mut check.kept, c),
            Said::Named(c) => (&mut check.named, c),
            // a red crate is a crate run too
            Said::Failed(c) => {
                check.named.insert(c.clone());
                (&mut check.failed, c)
            }
            Said::Clean(n) => {
                check.clean = check.clean.max(n);
                continue;
            }
        };
        set.0.insert(set.1);
    }
    out
}

/// What one rust-checks line says of a check, past its name.
enum Said {
    Unchanged(String),
    Kept(String),
    Named(String),
    Failed(String),
    Clean(usize),
}

/// The line's tail (past `rust-checks: <check> `) read, None where it says none of these.
fn said(tail: &str) -> Option<Said> {
    let crate_of = |r: &str, end: &str| upto(r, end).to_owned();
    if let Some(r) = tail.strip_prefix("unchanged on ") {
        Some(Said::Unchanged(crate_of(r, " - ")))
    } else if let Some(r) = tail.strip_prefix("kept across fix-up ") {
        Some(Said::Kept(crate_of(r.split_once(" on ")?.1, " - ")))
    } else if let Some(r) = tail.strip_prefix("FAILED on ") {
        Some(Said::Failed(crate_of(r.trim(), " ")))
    } else if let Some(r) = tail.strip_prefix("on ").filter(|r| r.starts_with("rust/")) {
        Some(Said::Named(crate_of(r, ":")))
    } else if let Some(r) = tail.strip_prefix("report ") {
        Some(Said::Named(crate_of(r, " ")))
    } else {
        let n = tail.strip_prefix("clean on ")?.strip_suffix(" crate(s)")?;
        Some(Said::Clean(n.parse().ok()?))
    }
}

/// The check named `name` in `out`, added at the end where it is not there yet.
fn entry<'a>(out: &'a mut Vec<Check>, name: &str) -> &'a mut Check {
    let at = out.iter().position(|c| c.name == name).unwrap_or_else(|| {
        out.push(Check {
            name: name.to_owned(),
            ..Check::default()
        });
        out.len() - 1
    });
    &mut out[at]
}

/// The cover step's seconds: its builds added up, its tests and reports, and the step whole.
#[derive(Debug, Default, PartialEq)]
pub struct Cover {
    pub build: Option<f64>,
    pub tests: Option<f64>,
    pub whole: Option<f64>,
}

/// The seconds a line ends with (`... 139.3 s`).
fn secs_at_end(line: &str) -> Option<f64> {
    line.strip_suffix(" s")?.rsplit(' ').next()?.parse().ok()
}

/// The cover step's seconds in `log` (already [`plain`]).
#[must_use]
pub fn cover(log: &str) -> Cover {
    let mut out = Cover::default();
    for line in log.lines().map(str::trim_end) {
        if line.starts_with("rust-checks: cover build of ") {
            if let Some(s) = secs_at_end(line) {
                out.build = Some(out.build.unwrap_or(0.0) + s);
            }
        } else if line.starts_with("rust-checks: cover tests and reports of ") {
            out.tests = secs_at_end(line).or(out.tests);
        } else if line.starts_with("== static: rust cover == ") {
            out.whole = secs_at_end(line).or(out.whole);
        }
    }
    out
}

#[cfg(test)]
mod tests;
