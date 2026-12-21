// STAGING'S CHANGES PER CORRECTNESS SNAPSHOT, BY KIND, AND THE TIER MINUTES EACH KIND COST (477 T620, promoting 477 T616's
// `docs/records/measurements/2026-12-16/477-t616-bookkeeping-commits/count.py`, itself a repeat of 477 T278's `t278-count.py`):
// `make check-changes`.
//
// The lane's log (`<git common dir>/l7r-lane/lane.jsonl`) writes, for the correctness tier (`tier` `check`), a `snapshot` line with
// its `changes` (the first-parent chain `develop`..the snapshot) and a `run` line for each check run, a bisection's prefix runs
// carrying `prefix`. Over a window (snapshots by their time; a re-check's further snapshot line under the same id skipped, as the
// script did) this says:
// - each change's KIND: a hand-in (a `done` line of the pool's log, `handed_in` true, names its commit), a merge (two parents), a
//   `refs.json` regeneration, a revert, or other (filings, syncs, close-out records, fix-up carries; a commit the repository no
//   longer holds is other, its subject `(not in the repository)`);
// - by kind, the changes (snapshot-weighted: a commit is counted in each snapshot it stands in) and the distinct commits, the
//   snapshots holding one and their whole-run minutes (an upper bound on what the kind cost), and the snapshots holding that kind
//   alone and their minutes (what it cost beyond doubt);
// - the snapshots holding no hand-in, split into those of `refs.json` and other changes alone (bookkeeping) and those holding a
//   merge or revert (code carried);
// - each bisection (a snapshot with prefix runs): its changes, hand-ins, prefix runs and minutes against the search's bound with
//   every change, ceil(log2 changes), and were the chain hand-ins alone, ceil(log2 hand-ins);
// - the whole-run minutes by the snapshot's change count, and the other kind's commonest subjects.
// A snapshot's runs are its id's whatever their time: a run past the window's end is still that snapshot's cost.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use l7r_check_rounds::checks::arbiter::epoch_iso;
use l7r_gate_core::cohort::truthy;
use l7r_gate_core::record::args::{parse, Spec};
use serde_json::Value;

use super::{median, reply};
use crate::Reply;

// The window when none is given: the three days before `--until` (477 T616 read three).
// PROCESS: NONE
const DEFAULT_SECS: f64 = 3.0 * 86_400.0;
// The other kind's subjects listed, and each cut to this many characters (`count.py`'s 25 and 70).
// PROCESS: NONE
const TOP: usize = 25;
// PROCESS: NONE
const SUBJECT_CHARS: usize = 70;
// The kinds, in the report's order.
const KINDS: [&str; 5] = ["hand-in", "merge", "refs.json", "revert", "other"];
// The change-count bands of the whole-run minutes (`count.py`'s).
// PROCESS: NONE
const BANDS: [(usize, usize); 5] = [(1, 1), (2, 3), (4, 7), (8, 15), (16, usize::MAX)];
const MISSING: &str = "(not in the repository)";

const USAGE: &str = "usage: l7r-gate measure check-changes --lane <lane.jsonl> --pool <builder-pool.log> --repo <git dir> [--since ISO] [--until ISO]\n";

// A commit's parent count and subject, as the repository holds it.
pub type Commit = (usize, String);

// Each named commit's parents and subject, read in one `git log` (a commit the repository lacks is left out).
#[must_use]
pub fn commits(repo: &Path, shas: &[&str]) -> HashMap<String, Commit> {
    let out = log(repo, shas).unwrap_or_default();
    String::from_utf8_lossy(&out)
        .lines()
        .filter_map(|l| {
            let mut f = l.splitn(3, '\0');
            let (sha, parents, subject) = (f.next()?, f.next()?, f.next()?);
            Some((
                sha.to_owned(),
                (parents.split_whitespace().count(), subject.to_owned()),
            ))
        })
        .collect()
}

// `git log`'s output over the named commits, fed on its standard input (git reads it whole before it writes).
fn log(repo: &Path, shas: &[&str]) -> Option<Vec<u8>> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "log",
            "--no-walk=unsorted",
            "--ignore-missing",
            "--stdin",
            "--format=%H%x00%P%x00%s",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut input = child.stdin.take()?;
    let _ = input.write_all(format!("{}\n", shas.join("\n")).as_bytes());
    drop(input);
    Some(child.wait_with_output().ok()?.stdout)
}

// A change's kind, and for the other kind its subject cut short.
fn kind<S: std::hash::BuildHasher>(
    sha: &str,
    handins: &HashSet<&str>,
    known: &HashMap<String, Commit, S>,
) -> (&'static str, String) {
    if handins.contains(sha) {
        return ("hand-in", String::new());
    }
    let Some((parents, subject)) = known.get(sha) else {
        return ("other", MISSING.to_owned());
    };
    if *parents > 1 {
        ("merge", String::new())
    } else if subject.contains("refs.json regenerated") {
        ("refs.json", String::new())
    } else if subject.starts_with("Revert") || subject.to_lowercase().contains(" revert") {
        ("revert", String::new())
    } else {
        (
            "other",
            subject
                .chars()
                .take(SUBJECT_CHARS)
                .collect::<String>()
                .trim_end()
                .to_owned(),
        )
    }
}

// One snapshot in the window: its id and time, its changes' kinds, and its whole-run and prefix-run minutes and prefix runs.
struct Snap {
    id: String,
    utc: String,
    kinds: Vec<&'static str>,
    whole: f64,
    prefix: f64,
    prefix_runs: usize,
}

impl Snap {
    fn count(&self, k: &str) -> usize {
        self.kinds.iter().filter(|x| **x == k).count()
    }
}

fn lines(text: &str) -> Vec<Value> {
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

fn ceil_log2(n: usize) -> u32 {
    if n > 1 {
        usize::BITS - (n - 1).leading_zeros()
    } else {
        0
    }
}

// A sum of minutes that is 0.0 when empty (an empty f64 `sum` is -0.0, printed so).
fn total(xs: impl IntoIterator<Item = f64>) -> f64 {
    xs.into_iter().fold(0.0, |a, b| a + b)
}

fn minutes(v: &Value) -> f64 {
    v["minutes"].as_f64().unwrap_or_default()
}

// The changes in the window's snapshots, distinct, in their first order: the commits whose parents and subjects are read.
#[must_use]
pub fn changes(lane: &str, window: (f64, f64)) -> Vec<String> {
    let mut seen = HashSet::new();
    in_window(&lines(lane), window)
        .iter()
        .flat_map(|s| s["changes"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| c.as_str().map(str::to_owned))
        .filter(|c| seen.insert(c.clone()))
        .collect()
}

// The correctness tier's snapshot lines in the window, the first of each id.
fn in_window(lane: &[Value], window: (f64, f64)) -> Vec<&Value> {
    let mut seen = HashSet::new();
    lane.iter()
        .filter(|e| e["tier"] == "check" && e["event"] == "snapshot")
        .filter(|e| {
            let t = epoch_iso(e["utc"].as_str().unwrap_or_default());
            window.0 <= t && t < window.1
        })
        .filter(|e| seen.insert(e["id"].as_str().unwrap_or_default().to_owned()))
        .collect()
}

#[expect(
    clippy::cast_precision_loss,
    reason = "counts of commits and snapshots, far below 2^52"
)]
fn ratio(n: usize, of: usize) -> f64 {
    n as f64 / of.max(1) as f64
}

// The report over the lane's log and the pool's log for the window, `known` each change's parents and subject.
#[must_use]
pub fn report<S: std::hash::BuildHasher>(
    lane: &str,
    pool: &str,
    known: &HashMap<String, Commit, S>,
    window: (f64, f64),
) -> String {
    let lane = lines(lane);
    let pool = lines(pool);
    let handins: HashSet<&str> = pool
        .iter()
        .filter(|p| p["event"] == "done" && truthy(&p["handed_in"]))
        .filter_map(|p| p["commit"].as_str())
        .collect();
    let mut runs: HashMap<&str, Vec<&Value>> = HashMap::new();
    for e in lane
        .iter()
        .filter(|e| e["tier"] == "check" && e["event"] == "run")
    {
        runs.entry(e["id"].as_str().unwrap_or_default())
            .or_default()
            .push(e);
    }
    let (mut others, mut unique) = (
        BTreeMap::<String, usize>::new(),
        BTreeMap::<&str, BTreeSet<&str>>::new(),
    );
    let mut snaps = Vec::new();
    for s in in_window(&lane, window) {
        let id = s["id"].as_str().unwrap_or_default();
        let mut kinds = Vec::new();
        for c in s["changes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            let (k, subject) = kind(c, &handins, known);
            unique.entry(k).or_default().insert(c);
            if k == "other" {
                *others.entry(subject).or_default() += 1;
            }
            kinds.push(k);
        }
        let rs = runs.get(id).map(Vec::as_slice).unwrap_or_default();
        let (pre, whole): (Vec<&&Value>, Vec<&&Value>) =
            rs.iter().partition(|r| r.get("prefix").is_some());
        snaps.push(Snap {
            id: id.to_owned(),
            utc: s["utc"].as_str().unwrap_or_default().to_owned(),
            kinds,
            whole: total(whole.iter().map(|r| minutes(r))),
            prefix: total(pre.iter().map(|r| minutes(r))),
            prefix_runs: pre.len(),
        });
    }
    let mut out = String::new();
    let _ = writeln!(
        out,
        "window {}..{} - distinct check snapshots {}",
        super::task_time::iso_of(window.0),
        super::task_time::iso_of(window.1),
        snaps.len()
    );
    let changed: usize = snaps.iter().map(|s| s.kinds.len()).sum();
    let handed: usize = snaps.iter().map(|s| s.count("hand-in")).sum();
    let distinct: usize = unique.values().map(BTreeSet::len).sum();
    let _ = writeln!(
        out,
        "changes {changed} (distinct {distinct}), hand-ins {handed}, changes per hand-in {:.2}",
        ratio(changed, handed)
    );
    kind_table(&mut out, &snaps, &unique);
    no_handin(&mut out, &snaps);
    let whole = total(snaps.iter().map(|s| s.whole));
    let prefix = total(snaps.iter().map(|s| s.prefix));
    let _ = writeln!(
        out,
        "whole-snapshot run minutes {whole:.1}; prefix (bisection) run minutes {prefix:.1}"
    );
    bisections(&mut out, &snaps);
    bands(&mut out, &snaps);
    let mut top: Vec<(&String, &usize)> = others.iter().collect();
    top.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    if !top.is_empty() {
        let _ = writeln!(out, "other subjects, top {TOP}:");
    }
    for (s, n) in top.into_iter().take(TOP) {
        let _ = writeln!(out, "  {n:4} {s}");
    }
    out
}

// By kind: the changes, the distinct commits, the snapshots holding one with their whole-run minutes, and those holding it alone.
fn kind_table(out: &mut String, snaps: &[Snap], unique: &BTreeMap<&str, BTreeSet<&str>>) {
    out.push_str("by kind: changes, distinct, snapshots holding one, their whole-run minutes, snapshots of it alone, their minutes\n");
    for k in KINDS {
        let holding: Vec<&Snap> = snaps.iter().filter(|s| s.count(k) > 0).collect();
        let alone: Vec<&&Snap> = holding
            .iter()
            .filter(|s| s.count(k) == s.kinds.len())
            .collect();
        let _ = writeln!(
            out,
            "  {k:9} {:6} {:6} {:6} {:8.1} {:6} {:8.1}",
            snaps.iter().map(|s| s.count(k)).sum::<usize>(),
            unique.get(k).map_or(0, BTreeSet::len),
            holding.len(),
            total(holding.iter().map(|s| s.whole)),
            alone.len(),
            total(alone.iter().map(|s| s.whole))
        );
    }
}

// The snapshots holding no hand-in: all, those of `refs.json` and other changes alone, and those holding a merge or revert.
fn no_handin(out: &mut String, snaps: &[Snap]) {
    let none: Vec<&Snap> = snaps.iter().filter(|s| s.count("hand-in") == 0).collect();
    let (code, books): (Vec<&Snap>, Vec<&Snap>) = none
        .iter()
        .partition(|s| s.count("merge") + s.count("revert") > 0);
    for (what, group) in [
        ("snapshots holding no hand-in", &none),
        ("  of them refs.json and other alone", &books),
        ("  of them holding a merge or revert", &code),
    ] {
        let mut m: Vec<f64> = group.iter().map(|s| s.whole).collect();
        let sum = total(m.iter().copied());
        let mid = if m.is_empty() { 0.0 } else { median(&mut m) };
        let _ = writeln!(
            out,
            "{what}: {}, {sum:.1} minutes, median {mid:.2}",
            group.len()
        );
    }
}

// Each bisection, and their sums.
fn bisections(out: &mut String, snaps: &[Snap]) {
    let bis: Vec<&Snap> = snaps.iter().filter(|s| s.prefix_runs > 0).collect();
    let _ = writeln!(
        out,
        "bisected snapshots {}, prefix runs {}, ceil(log2 changes) summed {}, ceil(log2 hand-ins) summed {}",
        bis.len(),
        bis.iter().map(|s| s.prefix_runs).sum::<usize>(),
        bis.iter().map(|s| ceil_log2(s.kinds.len())).sum::<u32>(),
        bis.iter().map(|s| ceil_log2(s.count("hand-in"))).sum::<u32>()
    );
    if bis.is_empty() {
        return;
    }
    out.push_str("  id utc changes hand-ins prefix-runs ceil(log2 changes) ceil(log2 hand-ins) prefix-minutes minutes/prefix\n");
    for s in bis {
        let _ = writeln!(
            out,
            "  {} {} {} {} {} {} {} {:.1} {:.1}",
            s.id,
            s.utc,
            s.kinds.len(),
            s.count("hand-in"),
            s.prefix_runs,
            ceil_log2(s.kinds.len()),
            ceil_log2(s.count("hand-in")),
            s.prefix,
            s.prefix / ratio(s.prefix_runs, 1)
        );
    }
}

// The whole-run minutes by the snapshot's change count.
fn bands(out: &mut String, snaps: &[Snap]) {
    for (lo, hi) in BANDS {
        let mut b: Vec<f64> = snaps
            .iter()
            .filter(|s| (lo..=hi).contains(&s.kinds.len()))
            .map(|s| s.whole)
            .collect();
        if b.is_empty() {
            continue;
        }
        let mean = total(b.iter().copied()) / ratio(b.len(), 1);
        let band = if hi == usize::MAX {
            format!("{lo}+")
        } else {
            format!("{lo}-{hi}")
        };
        let _ = writeln!(
            out,
            "snapshot changes {band}: {} snapshots, median whole-run minutes {:.1}, mean {mean:.1}",
            b.len(),
            median(&mut b)
        );
    }
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}l7r-gate measure check-changes: error: {why}\n"),
        2,
    )
}

// `l7r-gate measure check-changes --lane <path> --pool <path> --repo <git dir> [--since ISO] [--until ISO]`, `now` the window's
// end when `--until` is not given.
#[must_use]
pub fn cli(args: &[String], now: f64) -> Reply {
    let p = match parse(
        args,
        &[
            Spec::value("--lane"),
            Spec::value("--pool"),
            Spec::value("--repo"),
            Spec::value("--since"),
            Spec::value("--until"),
        ],
    ) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let at = |name: &str| (!p.text(name, "").is_empty()).then(|| epoch_iso(p.text(name, "")));
    let until = at("--until").unwrap_or(now);
    let since = at("--since").unwrap_or(until - DEFAULT_SECS);
    if since <= 0.0 || until <= since {
        return usage("--since and --until take ISO UTC stamps, --since the earlier");
    }
    let read = |name: &str| {
        let path = Path::new(p.text(name, ""));
        std::fs::read_to_string(path).map_err(|e| usage(&format!("{name} {}: {e}", path.display())))
    };
    let (lane, pool) = match (read("--lane"), read("--pool")) {
        (Ok(lane), Ok(pool)) => (lane, pool),
        (Err(e), _) | (_, Err(e)) => return e,
    };
    let shas = changes(&lane, (since, until));
    let shas: Vec<&str> = shas.iter().map(String::as_str).collect();
    let known = commits(Path::new(p.text("--repo", ".")), &shas);
    reply(
        report(&lane, &pool, &known, (since, until)),
        String::new(),
        0,
    )
}

#[cfg(test)]
mod tests;
