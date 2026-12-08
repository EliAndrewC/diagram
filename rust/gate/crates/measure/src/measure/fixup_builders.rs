//! A LANE FIX-UP BUILDER'S MINUTES, BY MAKE TARGET (468 T264): `l7r-gate measure fixup-builders --common <git common dir>
//! [--projects <dir>] [--since ISO] [--until ISO]`, behind `make fixup-builders`.
//!
//! WHY: 468 T252 (`docs/records/measurements/2026-12-06/468-t252-partial-rerun/builder-split.txt`) read r273's 81.6 minutes and r270's 18.0
//! by hand from each builder's transcript and `Phase` lines to find that the fix-up builder, not the partial re-run, bounds a batch
//! with a fix-up. One command reads every fix-up builder of a window by the same method:
//!
//! - A FIX-UP BUILDER is a `move` `dispatch` line of `l7r-lane/lane.jsonl` in the window whose repair a `fixup` line names: its pid,
//!   tree and dispatch time from that line; its BRIEFED time the last `brief` line of `builder-pool.log` for the repair at or before
//!   the dispatch; its FIXED time the batch's first `fixed` line with code 0 after it. A fix-up the session briefed by hand has no
//!   such line and is not read.
//! - ITS TRANSCRIPT and its runs (`transcript.rs`): the `*.jsonl` of the tree's project directory first stamped within 5 minutes after
//!   the dispatch; each Bash call that runs a make target, from its call to its result or, where it went to the background (at its
//!   timeout or by `run_in_background`), to its task notification, whose status says whether it was KILLED; a call a hook blocked ran
//!   nothing and is counted apart.
//! - ITS STEPS from the `Phase` lines of `l7r-events/*.jsonl` with its session id: `lint --fix` (whole and by crate), wait (slot-wait,
//!   tool-build), build, test, cover-build, cover-run.
//! - THE MODEL'S REST is dispatch to fixed less the union of the runs' spans.
//! - A run REPEATS an earlier one of its builder with the same targets and `CRATE=` set (`= <its number>`); those after a kill are
//!   counted apart.
//! - EACH CRATE A RUN LINT-FIXED marked FIRST, CHANGED or UNCHANGED since the builder's last clean `lint --fix` of it, from the
//!   transcript's edits (`edits.rs`, 468 T266): the UNCHANGED minutes are what 468 T262's skip of a crate whose strict lint stands
//!   green saves, those `(dep edited)` the part a crate it builds on may cost it. Its crate graph is read from `--root`'s manifests.

pub mod edits;
pub mod transcript;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::record::args::{parse, Spec};
use l7r_shared::checks::arbiter::epoch_iso;
use serde_json::Value;

use super::reply;
use crate::Reply;
use edits::Was;
use transcript::{lines, union, Phase, Run, Steps};

const USAGE: &str =
    "usage: l7r-gate measure fixup-builders --common <git common dir> [--projects <dir>] [--root <dir>] [--since ISO] [--until ISO]\n";

/// The window's length when no `--since` is given: a day before its end.
const DAY_S: f64 = 86_400.0;

/// One fix-up builder, as the lane's log and the pool's log tell it.
#[derive(Debug, Clone, PartialEq)]
pub struct Builder {
    pub repair: String,
    pub batch: String,
    pub tree: String,
    pub pid: String,
    pub dispatched: f64,
    pub briefed: Option<f64>,
    pub fixed: Option<f64>,
}

/// A line's `utc` as epoch seconds.
fn utc(v: &Value) -> f64 {
    epoch_iso(v["utc"].as_str().unwrap_or_default())
}

/// The fix-up builders dispatched in `window`, in order, from the lane's log and the pool's.
#[must_use]
pub fn builders(lane: &[Value], pool: &[Value], window: (f64, f64)) -> Vec<Builder> {
    let fixups: Vec<&str> = lane
        .iter()
        .filter(|e| e["event"] == "fixup")
        .filter_map(|e| e["repair"].as_str())
        .collect();
    let mut out = Vec::new();
    for e in lane {
        let repair = e["repair"].as_str().unwrap_or_default();
        let t = utc(e);
        if e["event"] != "move"
            || e["move"] != "dispatch"
            || !fixups.contains(&repair)
            || t < window.0
            || t >= window.1
        {
            continue;
        }
        let batch = e["batch"].as_str().unwrap_or_default();
        let fixed = lane
            .iter()
            .find(|x| x["event"] == "fixed" && x["batch"] == batch && x["code"] == 0 && utc(x) >= t)
            .map(utc);
        let briefed = pool
            .iter()
            .filter(|x| x["event"] == "brief" && x["repair"] == repair && utc(x) <= t)
            .map(utc)
            .next_back();
        out.push(Builder {
            repair: repair.to_owned(),
            batch: batch.to_owned(),
            tree: e["builder"].as_str().unwrap_or_default().to_owned(),
            pid: e["pid"].to_string(),
            dispatched: t,
            briefed,
            fixed,
        });
    }
    out
}

/// An epoch second as `HH:MM:SS`.
pub(super) fn clock(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds of the window, after 1970"
    )]
    let (.., h, m, s) = l7r_shared::log::civil(t.max(0.0).round() as u64);
    format!("{h:02}:{m:02}:{s:02}")
}

/// An epoch second as `YYYY-MM-DDTHH:MM:SSZ`.
pub(super) fn stamp(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds of the window, after 1970"
    )]
    let (y, mo, d, ..) = l7r_shared::log::civil(t.max(0.0) as u64);
    format!("{y:04}-{mo:02}-{d:02}T{}Z", clock(t.trunc()))
}

/// Seconds as minutes to one place.
pub(super) fn min(s: f64) -> String {
    format!("{:.1}", s / 60.0)
}

/// A crate lint's mark against its last clean lint, as text.
fn was_text(w: &Was) -> String {
    match w {
        Was::First => "first".to_owned(),
        Was::Changed => "changed".to_owned(),
        Was::Unchanged { at, dep: false } => format!("UNCHANGED since {at}"),
        Was::Unchanged { at, dep: true } => format!("UNCHANGED since {at} (dep edited)"),
    }
}

/// A run's steps as text: `lint --fix 9.5 (land 4.3 first, measure 5.2 UNCHANGED since 2), build 6.3, ...` in minutes, or `-`.
fn steps_text(s: &Steps, marks: &[Was]) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some((whole, by)) = &s.lint {
        let each: Vec<String> = by
            .iter()
            .zip(marks)
            .map(|(l, w)| {
                let kept = if l.kept { " kept" } else { "" };
                format!("{} {}{kept} {}", short(&l.krate), min(l.secs), was_text(w))
            })
            .collect();
        parts.push(format!("lint --fix {} ({})", min(*whole), each.join(", ")));
    }
    parts.extend(s.parts.iter().map(|(n, v)| format!("{n} {}", min(*v))));
    if parts.is_empty() {
        "-".to_owned()
    } else {
        parts.join(", ")
    }
}

/// A crate's directory by its last part.
fn short(dir: &str) -> &str {
    dir.rsplit('/').next().unwrap_or(dir)
}

/// What the window's builders fixed with their transcript read add up to - their count, seconds by target, the rest, the whole, kills,
/// repeats and repeats after a kill, and the crate lints by their mark. An unfinished builder's runs are left out (468 T273): its
/// dispatch to fixed and its rest are unknown, so a share read off the window line would mix two groups of builders.
#[derive(Default)]
struct Sums {
    read: usize,
    by: BTreeMap<String, (f64, usize)>,
    rest: f64,
    whole: f64,
    killed: usize,
    repeated: usize,
    after_kill: usize,
    lints: Marked,
}

/// Crate lints by their mark, each a count and its seconds: first, changed, unchanged, and unchanged with a dependency edited.
#[derive(Default, Clone, Copy)]
struct Marked {
    first: (usize, f64),
    changed: (usize, f64),
    same: (usize, f64),
    dep: (usize, f64),
}

impl Marked {
    fn add(&mut self, w: &Was, secs: f64) {
        let put = |slot: &mut (usize, f64)| {
            slot.0 += 1;
            slot.1 += secs;
        };
        match w {
            Was::First => put(&mut self.first),
            Was::Changed => put(&mut self.changed),
            Was::Unchanged { dep, .. } => {
                put(&mut self.same);
                if *dep {
                    put(&mut self.dep);
                }
            }
        }
    }

    fn merge(&mut self, o: Self) {
        for (a, b) in [
            (&mut self.first, o.first),
            (&mut self.changed, o.changed),
            (&mut self.same, o.same),
            (&mut self.dep, o.dep),
        ] {
            a.0 += b.0;
            a.1 += b.1;
        }
    }

    fn text(&self) -> String {
        let n = |(c, s): (usize, f64)| format!("{c} ({} min)", min(s));
        format!(
            "first {}, changed {}, UNCHANGED {}, {} of them with a crate it builds on edited",
            n(self.first),
            n(self.changed),
            n(self.same),
            n(self.dep)
        )
    }
}

/// The rows of one builder, its runs read from `rows` (its transcript's lines) and `phases` (its `Phase` lines), its crate graph
/// from `root`.
fn rows(
    out: &mut String,
    b: &Builder,
    found: Option<(&Path, Vec<Value>)>,
    phases: &[Phase],
    sums: &mut Sums,
    root: &Path,
) {
    let whole = b.fixed.map(|f| f - b.dispatched);
    let _ = writeln!(
        out,
        "{}  batch {}  tree {}  pid {}",
        b.repair, b.batch, b.tree, b.pid
    );
    let _ = writeln!(
        out,
        "  briefed {}, dispatched {}, fixed {}: {} min",
        b.briefed.map_or_else(|| "-".to_owned(), clock),
        clock(b.dispatched),
        b.fixed.map_or_else(|| "-".to_owned(), clock),
        whole.map_or_else(|| "-".to_owned(), min)
    );
    let Some((path, lines)) = found else {
        out.push_str("  transcript: none found in the tree's project directory\n");
        return;
    };
    let _ = writeln!(out, "  transcript {}", path.display());
    let (runs, blocked) = transcript::runs(&lines);
    let steps: Vec<Steps> = runs.iter().map(|r| transcript::steps(r, phases)).collect();
    let linted: Vec<&[transcript::Lint]> = steps
        .iter()
        .map(|s| s.lint.as_ref().map_or(&[][..], |(_, by)| by.as_slice()))
        .collect();
    let marks = edits::judge(&linted, &edits::edits(&lines, &b.tree), &|k| {
        edits::deps(root, k)
    });
    let mut marked = Marked::default();
    for (run, ws) in linted.iter().zip(&marks) {
        for (l, w) in run.iter().zip(ws) {
            marked.add(w, l.secs);
        }
    }
    let _ = writeln!(out, "  run  target  crates  start-end  s  how  steps (min)");
    let Tally {
        by,
        killed,
        repeated,
        after_kill,
    } = run_rows(out, &runs, &steps, &marks);
    let each: Vec<String> = by
        .iter()
        .map(|(t, (s, n))| format!("{t} {} ({n})", min(*s)))
        .collect();
    let _ = writeln!(
        out,
        "  by target, min (runs): {}",
        if each.is_empty() {
            "-".to_owned()
        } else {
            each.join(", ")
        }
    );
    let rest = whole.map(|w| w - in_makes(&runs, b));
    let _ = writeln!(
        out,
        "  the model's rest: {} min of {} (dispatch to fixed less the runs' union)",
        rest.map_or_else(|| "-".to_owned(), min),
        whole.map_or_else(|| "-".to_owned(), min)
    );
    let named: Vec<String> = killed.iter().map(ToString::to_string).collect();
    let _ = writeln!(
        out,
        "  killed {}{}, again {repeated} (an earlier run's targets and crates), {after_kill} of them after a kill, blocked by a hook {blocked}",
        killed.len(),
        if named.is_empty() { String::new() } else { format!(" ({})", named.join(", ")) }
    );
    let _ = writeln!(
        out,
        "  lint --fix by crate, against its last clean lint --fix: {}",
        marked.text()
    );
    let (Some(w), Some(r)) = (whole, rest) else {
        return;
    };
    sums.read += 1;
    sums.whole += w;
    sums.rest += r;
    sums.lints.merge(marked);
    for (t, (s, n)) in by {
        let slot = sums.by.entry(t).or_default();
        slot.0 += s;
        slot.1 += n;
    }
    sums.killed += killed.len();
    sums.repeated += repeated;
    sums.after_kill += after_kill;
}

/// What a builder's runs add up to: minutes and runs by target, the runs killed, the runs again and those after a kill.
#[derive(Default)]
struct Tally {
    by: BTreeMap<String, (f64, usize)>,
    killed: Vec<usize>,
    repeated: usize,
    after_kill: usize,
}

/// One row a run of `runs`, with its steps and marks, written to `out`; what they add up to.
fn run_rows(out: &mut String, runs: &[Run], steps: &[Steps], marks: &[Vec<Was>]) -> Tally {
    let mut t = Tally::default();
    for (i, r) in runs.iter().enumerate() {
        let again = runs[..i]
            .iter()
            .rposition(|p| p.targets == r.targets && p.crates == r.crates);
        let secs = r.end.map(|e| e - r.start);
        let crates: Vec<&str> = r.crates.iter().map(|c| short(c)).collect();
        let _ = writeln!(
            out,
            "  {}{}  {}  {}  {}-{}  {}  {}  {}",
            i + 1,
            again.map_or_else(String::new, |a| format!(" (= {})", a + 1)),
            r.targets,
            if crates.is_empty() {
                "-".to_owned()
            } else {
                crates.join(",")
            },
            clock(r.start),
            r.end.map_or_else(|| "?".to_owned(), clock),
            secs.map_or_else(|| "-".to_owned(), |s| format!("{s:.0}")),
            r.how,
            steps_text(&steps[i], &marks[i])
        );
        let slot = t.by.entry(r.targets.clone()).or_default();
        slot.0 += secs.unwrap_or(0.0);
        slot.1 += 1;
        if r.killed {
            t.killed.push(i + 1);
        }
        if let Some(a) = again {
            t.repeated += 1;
            t.after_kill += usize::from(runs[a].killed);
        }
    }
    t
}

/// The union of the runs' spans inside dispatch to fixed.
fn in_makes(runs: &[Run], b: &Builder) -> f64 {
    let stop = b.fixed.unwrap_or(f64::MAX);
    union(
        runs.iter()
            .filter_map(|r| r.end.map(|e| (r.start.max(b.dispatched), e.min(stop))))
            .filter(|(a, e)| e > a)
            .collect(),
    )
}

/// The report over the git common directory `common` and the transcripts under `projects` in `window`, the crate graph read from the
/// tree at `root`.
#[must_use]
pub fn report(common: &Path, projects: &Path, root: &Path, window: (f64, f64)) -> String {
    let read = |p: PathBuf| lines(&std::fs::read_to_string(p).unwrap_or_default());
    let found = builders(
        &read(common.join("l7r-lane/lane.jsonl")),
        &read(common.join("builder-pool.log")),
        window,
    );
    let mut out = format!(
        "fix-up builders {}..{} (a lane dispatch of a fix-up repair in the window; 468 T252's method): {}\n",
        stamp(window.0),
        stamp(window.1),
        found.len()
    );
    let transcripts: Vec<Option<(PathBuf, Vec<Value>)>> = found
        .iter()
        .map(|b| transcript::find(projects, &b.tree, b.dispatched).map(|p| (p.clone(), read(p))))
        .collect();
    let sids: Vec<String> = transcripts
        .iter()
        .flatten()
        .filter_map(|(_, l)| {
            l.iter()
                .find_map(|v| v["sessionId"].as_str())
                .map(str::to_owned)
        })
        .collect();
    let phases = transcript::phases(&common.join("l7r-events"), &sids, window.0);
    let mut sums = Sums::default();
    for (b, t) in found.iter().zip(transcripts) {
        let sid = t
            .as_ref()
            .and_then(|(_, l)| l.iter().find_map(|v| v["sessionId"].as_str()))
            .unwrap_or_default()
            .to_owned();
        let own = phases.get(&sid).map_or(&[][..], Vec::as_slice);
        rows(
            &mut out,
            b,
            t.as_ref().map(|(p, l)| (p.as_path(), l.clone())),
            own,
            &mut sums,
            root,
        );
    }
    let each: Vec<String> = sums
        .by
        .iter()
        .map(|(t, (s, n))| format!("{t} {} ({n})", min(*s)))
        .collect();
    let _ = writeln!(
        out,
        "window, over {} builder{} fixed with their transcript read ({} left out): {} min dispatch to fixed; \
         by target, min (runs): {}; the model's rest {} min; killed {}, again {} ({} after a kill)",
        sums.read,
        if sums.read == 1 { "" } else { "s" },
        found.len() - sums.read,
        min(sums.whole),
        if each.is_empty() { "-".to_owned() } else { each.join(", ") },
        min(sums.rest),
        sums.killed,
        sums.repeated,
        sums.after_kill
    );
    let _ = writeln!(
        out,
        "window lint --fix by crate, over the same builders, against its builder's last clean lint --fix: {}",
        sums.lints.text()
    );
    out
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}l7r-gate measure fixup-builders: error: {why}\n"),
        2,
    )
}

/// `l7r-gate measure fixup-builders --common <dir> [--projects <dir>] [--root <dir>] [--since ISO] [--until ISO]`, `root` the tree
/// whose manifests give the crate graph when `--root` is not given, `home` the directory whose `.claude/projects` is read when
/// `--projects` is not given and `now` the window's end when `--until` is not.
#[must_use]
pub fn cli(args: &[String], root: &Path, home: &Path, now: f64) -> Reply {
    let p = match parse(
        args,
        &[
            Spec::value("--common"),
            Spec::value("--projects"),
            Spec::value("--root"),
            Spec::value("--since"),
            Spec::value("--until"),
        ],
    ) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let at = |name: &str| (!p.text(name, "").is_empty()).then(|| epoch_iso(p.text(name, "")));
    let until = at("--until").unwrap_or(now);
    let since = at("--since").unwrap_or(until - DAY_S);
    if since <= 0.0 || until <= since {
        return usage("--since and --until take ISO UTC stamps, --since the earlier");
    }
    let common = PathBuf::from(p.text("--common", ""));
    if !common.join("l7r-lane/lane.jsonl").is_file() {
        return usage(&format!(
            "--common {}: no l7r-lane/lane.jsonl there",
            common.display()
        ));
    }
    let projects = match p.text("--projects", "") {
        "" => home.join(".claude/projects"),
        d => PathBuf::from(d),
    };
    let root = match p.text("--root", "") {
        "" => root.to_path_buf(),
        d => PathBuf::from(d),
    };
    reply(
        report(&common, &projects, &root, (since, until)),
        String::new(),
        0,
    )
}

#[cfg(test)]
mod tests;
