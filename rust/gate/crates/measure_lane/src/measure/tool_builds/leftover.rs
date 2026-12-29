// Why a build of the tools was not spared by a kept one, for each build of row D (a paperwork command's, of `karo-gate`) or row E
// (`karo-rust`) that `classify.rs` found to have an edit only in a crate it builds on. The tools keep the builds they make of
// `develop` and `staging`, and `tools_beside` in `scripts/hooks/lib/tool-source.sh` lets a tree run a kept one instead of compiling
// its own.
//
// The kept builds are read from the tools' build log (`~/.cache/l7r-tools/build.log`): each commit it says `is the tools' build`
// (develop's) or `is kept for the trees that stand there` (staging's). A kept build holds a tree's HEAD where the two commits have
// the same entries at the command's paths: its own crates, every crate they build on by `path`, the workspace's files and, for row
// D, the dispatch (`rust/gate/src`, `rust/gate/Cargo.toml`). `tools_beside` asks this first, with `git diff --quiet`. Failing that, it also takes a build of
// an earlier commit whose own crates are the same; the classes here do not count those.
//
// Each build falls in one class:
//
// - [`NO_HEAD`]: the tree's reflog does not give its HEAD, or git no longer has that commit.
// - [`NEVER`]: no kept build ever held HEAD's paths.
// - [`STOOD`]: one that did began before this build and was among the newest [`KEEP`] begun by then, so it was still
//   there and the log does not explain this build.
// - [`PRUNED`]: those begun before this build were all older than that, so `tools_prune` had removed them. This counts too many: a
//   build that a live tree stands on is kept longer, and the log does not say which those are.
// - [`LATER`]: every one began after this build did. The log stamps only a build's start, so it was finished later still.
//
// Where the launcher gave its own reason for running no kept build (`kept_why`, from `tools_beside`), the class is split by it. It
// tells apart the cases the log cannot explain, such as a tree whose own paths were edited or one off `develop`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use karo_check_rounds::checks::arbiter::epoch_iso;

use super::classify::{own, Row};
use crate::measure::fixup_builders::edits::deps;

pub const NO_HEAD: &str = "the tree's reflog gives no HEAD";
pub const NEVER: &str = "no kept build ever held HEAD's tool sources";
pub const LATER: &str = "HEAD's kept build began after the build began";
pub const STOOD: &str = "a kept build of HEAD stood (unexplained)";
pub const PRUNED: &str = "HEAD's kept build pruned before the build began";

// How many kept builds `tools_prune` leaves standing, the default of its `KARO_TOOLS_KEEP`.
// PROCESS: NONE (read from the launcher, which decides it)
const KEEP: usize = 8;

// The workspace's files, which are among every command's paths.
const WORKSPACE: [&str; 3] = [".cargo/config.toml", "rust/Cargo.lock", "rust/Cargo.toml"];
const PREFIX: &str = "l7r-tools: ";

// The entries of a commit's paths as git lists them, behind a trait so that a test needs no repository.
pub trait Trees {
    // The entries at `sha` of `paths`, in one text; none where git knows no such commit.
    fn entries(&self, sha: &str, paths: &[String]) -> Option<String>;
}

// A kept build: its commit as the log names it, and when its build began, none where the log holds no start.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub sha: String,
    pub begun: Option<f64>,
}

// The commit a log line names after `<branch>'s `.
fn sha_of(line: &str) -> Option<&str> {
    line.split_once("'s ")?.1.split(' ').next()
}

// The kept builds of the log, each once, in the order they were first kept, each with the start of its first build.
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

// The paths that decide whether a kept build could stand in for a row's command, from the manifests under `root`.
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
        out.insert("rust/gate/Cargo.toml".to_owned());
    }
    out.into_iter().collect()
}

// A row's class and, for [`LATER`], the seconds from the build's start to that of the earliest kept build of its HEAD.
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
    // how many kept builds began after `t` and by this build's start: at `KEEP` or more, one begun at `t` had been pruned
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

// The rows counted by class: for D and for E the builds, the seconds building and the seconds waiting, then how late [`LATER`]'s
// kept builds began.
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
