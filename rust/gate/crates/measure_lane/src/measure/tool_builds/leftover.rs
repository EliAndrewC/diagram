// Why each build of row D or E's "only a crate it builds on edited" found no kept build (497 T17's reading, by hand then): the kept
// builds are the tools' build log's (`~/.cache/l7r-tools/build.log`) - each commit said `is the tools' build` (develop's) or `is kept
// for the trees that stand there` (staging's: `tools_beside` reads every `good.*` directory) - and a kept build HOLDS a build's HEAD
// where its commit's entries of the command's paths equal HEAD's, as `tools_beside`'s `git diff --quiet <kept> HEAD -- <paths>`
// asks. The paths are the command's own crates, every crate they build on by `path` (their manifests read from the tree measured
// from), for row D the dispatch (`rust/gate/src`), and the workspace's files.
//
// The class: the tree's reflog gives no HEAD; no kept build ever held HEAD's paths; one that did began before this build and was among
// the newest `KEEP` begun by then, so it stood (unexplained); every one begun before was older than those, so `tools_prune` had
// removed it (a build a live tree pins is kept besides: the log does not say which, so this is an upper bound on the pruned); or
// every one began building after this build began (the log stamps a build's start alone: its finish is later still).
//
// THE LAUNCHER'S OWN REASON (499 T84): a build whose Phase line says why no kept build ran (`kept_why`, `tool-source.sh`'s
// `tools_beside`) is tabled under its class and that reason, so a class the log cannot explain (a kept build stood) is split by the ask
// that failed: the tree's own paths edited, none of the kept builds standing holding HEAD's, the tree on no task branch or off develop.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use l7r_check_rounds::checks::arbiter::epoch_iso;

use super::classify::{own, Row};
use crate::measure::fixup_builders::edits::deps;

pub const NO_HEAD: &str = "the tree's reflog gives no HEAD";
pub const NEVER: &str = "no kept build ever held HEAD's tool sources";
pub const LATER: &str = "HEAD's kept build began after the build began";
pub const STOOD: &str = "a kept build of HEAD stood (unexplained)";
pub const PRUNED: &str = "HEAD's kept build pruned before the build began";

// The kept builds `tools_prune` leaves standing, its `L7R_TOOLS_KEEP` default (a GUESS knob there, 461 T213).
// PROCESS: NONE (read from the launcher, which decides it)
const KEEP: usize = 8;

// The workspace's files, a path of every command.
const WORKSPACE: [&str; 3] = [".cargo/config.toml", "rust/Cargo.lock", "rust/Cargo.toml"];
const PREFIX: &str = "l7r-tools: ";

// The entries of a commit's paths, as git lists them.
pub trait Trees {
    // `paths`' entries at `sha` in one text, none where git knows no such commit.
    fn entries(&self, sha: &str, paths: &[String]) -> Option<String>;
}

// A kept build: its commit as the log names it and when its build began (none where the log holds no start).
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub sha: String,
    pub begun: Option<f64>,
}

// The commit a log line names after `<branch>'s `.
fn sha_of(line: &str) -> Option<&str> {
    line.split_once("'s ")?.1.split(' ').next()
}

// The kept builds of the log, each once, in the order first kept, each with its first build's start.
#[must_use]
pub fn kept(log: &str) -> Vec<Kept> {
    let (mut begun, mut out, mut seen) = (HashMap::new(), Vec::new(), BTreeSet::new());
    for line in log.lines().filter_map(|l| l.strip_prefix(PREFIX)) {
        let Some(sha) = sha_of(line) else {
            continue;
        };
        if line.starts_with("building ") {
            let stamp = line
                .split_once(" (")
                .and_then(|(_, r)| r.split_once(')'))
                .map(|(s, _)| s);
            if let Some(t) = stamp.map(epoch_iso).filter(|t| *t > 0.0) {
                begun.entry(sha.to_owned()).or_insert(t);
            }
        } else if (line.ends_with(" is the tools' build")
            || line.ends_with(" is kept for the trees that stand there"))
            && seen.insert(sha.to_owned())
        {
            out.push(Kept {
                sha: sha.to_owned(),
                begun: begun.get(sha).copied(),
            });
        }
    }
    out
}

// The paths a row's command is judged over, from the manifests under `root`.
#[must_use]
pub fn paths(root: &Path, row: &Row) -> Vec<String> {
    let mut out: BTreeSet<String> = WORKSPACE.iter().map(|p| (*p).to_owned()).collect();
    for c in own(&row.build) {
        let dir = format!("rust/gate/crates/{c}");
        out.extend(deps(root, &dir));
        out.insert(dir);
    }
    if row.kind == 'D' {
        out.insert("rust/gate/src".to_owned());
    }
    out.into_iter().collect()
}

// A row's class, and for `LATER` the seconds from the build's start to the earliest kept build of its HEAD.
#[must_use]
pub fn why(
    row: &Row,
    kept: &[Kept],
    paths: &[String],
    trees: &dyn Trees,
) -> (&'static str, Option<f64>) {
    let Some(want) = row.head.as_deref().and_then(|h| trees.entries(h, paths)) else {
        return (NO_HEAD, None);
    };
    let a = row.build.a;
    let start = |k: &Kept| k.begun.unwrap_or(f64::NEG_INFINITY);
    let held: Vec<f64> = kept
        .iter()
        .filter(|k| trees.entries(&k.sha, paths).as_ref() == Some(&want))
        .map(start)
        .collect();
    // how many kept builds began after `t` and by the build's start: `KEEP` or more, and one begun at `t` was pruned by then
    let newer = |t: f64| {
        kept.iter()
            .filter(|k| t < start(k) && start(k) <= a)
            .count()
    };
    if held.is_empty() {
        (NEVER, None)
    } else if held.iter().any(|t| *t <= a && newer(*t) < KEEP) {
        (STOOD, None)
    } else if held.iter().any(|t| *t <= a) {
        (PRUNED, None)
    } else {
        let first = held.iter().fold(f64::INFINITY, |m, t| m.min(*t));
        (LATER, Some(first - a))
    }
}

// The leftover rows by class: D's and E's builds, seconds building and waiting, and `LATER`'s span of lateness.
#[must_use]
pub fn table(classed: &[(&Row, &'static str, Option<f64>)]) -> String {
    let mut tab: BTreeMap<String, [(usize, f64, f64); 2]> = BTreeMap::new();
    let mut late: Vec<f64> = Vec::new();
    for (r, why, after) in classed {
        let key = match r.build.kept_why.as_str() {
            "" => (*why).to_owned(),
            said => format!("{why} - the launcher: {said}"),
        };
        let t = &mut tab.entry(key).or_default()[usize::from(r.kind == 'E')];
        t.0 += 1;
        t.1 += r.build.secs();
        t.2 += r.build.wait;
        late.extend(after);
    }
    let mut out = format!(
        "{:<48} {:>4} {:>6} {:>6} {:>4} {:>6} {:>6}\n",
        "why", "D", "D s", "D wait", "E", "E s", "E wait"
    );
    for (why, [d, e]) in tab {
        let _ = writeln!(
            out,
            "{why:<48} {:>4} {:>6.0} {:>6.0} {:>4} {:>6.0} {:>6.0}",
            d.0, d.1, d.2, e.0, e.1, e.2
        );
    }
    if !late.is_empty() {
        let (lo, hi) = late
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), t| {
                (a.min(*t), b.max(*t))
            });
        let _ = writeln!(
            out,
            "HEAD's kept build began {lo:.0} to {hi:.0} s after the build began"
        );
    }
    out
}
