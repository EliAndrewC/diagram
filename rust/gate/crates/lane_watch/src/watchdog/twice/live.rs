// What the count of second compiles (`super`) reads: the event logs' rows, a run's name and its output, and the library whose change
// reaches the most crates.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead as _, BufReader, Seek as _, SeekFrom};
use std::path::Path;

use serde_json::Value;

use super::super::progress::{Tier, CHECK, LAND};
use super::{Build, Named};

// GUESS: how far back a check reads the rows. A run that lasts longer loses its first builds, so what it compiled again is counted short.
// PROCESS: NONE - a read's size
pub const BACK_S: f64 = 4.0 * 3600.0;
// How far back the usual time of a compile is taken from.
// PROCESS: NONE - a day's runs, to compare with
pub const DAY_S: f64 = 86_400.0;
// PROCESS: NONE - a read's step
const STEP: u64 = 1 << 20;

// The time of the first whole line of `f` after `at` that holds one (`"t"`, the end of what the row tells of).
fn first_time(f: &File, at: u64) -> Option<f64> {
    rows(f, at).ok()?.skip(1).find_map(|l| {
        let v = serde_json::from_slice::<Value>(&l).ok()?;
        karo_os::iso::parse(v["t"].as_str()?)
    })
}

// The lines of `f` from the byte `at` on, one held at a time.
fn rows(mut f: &File, at: u64) -> std::io::Result<impl Iterator<Item = Vec<u8>> + '_> {
    f.seek(SeekFrom::Start(at))?;
    Ok(BufReader::new(f).split(b'\n').map_while(Result::ok))
}

// The byte of `f` from which it holds its rows since `since`, found a step at a time from its end: the log of a long feature is over
// 100 MB, and four hours of the busiest are 30 (measured 2026-12-25, by its rows' times).
fn start(f: &File, since: f64) -> u64 {
    let mut at = f.metadata().map_or(0, |m| m.len());
    while at > 0 {
        at = at.saturating_sub(STEP);
        if at > 0 && first_time(f, at).is_some_and(|t| t < since) {
            break;
        }
    }
    at
}

// The compiles of the log `file` that ended since `since`.
fn of_log(file: &Path, since: f64) -> std::io::Result<Vec<Build>> {
    let f = File::open(file)?;
    let build = |l: Vec<u8>| {
        let l = std::str::from_utf8(&l).ok()?;
        let row = l.contains("\"Phase\"") && l.contains("\"compiled\"");
        let v = row.then(|| serde_json::from_str(l).ok()).flatten()?;
        Build::of(&v).filter(|b| b.to >= since)
    };
    let found = rows(&f, start(&f, since))?.filter_map(build).collect();
    Ok(found)
}

// The compiles that ended since `since`, from the logs of `events` written to since then. A log that cannot be read gives none.
#[must_use]
pub fn builds(events: &Path, since: f64) -> Vec<Build> {
    let fresh = |p: &Path| super::super::find::last_write(Some(p)).is_some_and(|t| t >= since);
    let all = std::fs::read_dir(events).into_iter().flatten().flatten();
    all.map(|d| d.path())
        .filter(|p| p.extension().is_some_and(|e| e == "jsonl") && fresh(p))
        .flat_map(|p| of_log(&p, since).unwrap_or_default())
        .collect()
}

// The name of the run in tree `clone` whose first build began at `start`: the lane's id where the tree is a tier's, by the last run of
// `lines` that had started by then; else the tree's name and the run's pid.
#[must_use]
pub fn name(common: &Path, lines: &[Value], (clone, pid): (&str, u64), start: f64) -> Named {
    let layout = karo_text::layout::Layout::from_common(common);
    let tier = [CHECK, LAND]
        .into_iter()
        .find(|t| layout.role_tree(t.tree) == Path::new(clone));
    let id = tier.and_then(|t| Some((t, begun(lines, &t, start)?)));
    let tree = Path::new(clone).file_name().unwrap_or_default();
    id.map_or_else(
        || Named {
            run: format!("{}-{pid}", tree.to_string_lossy()),
            tier,
        },
        |(t, run)| Named { run, tier: Some(t) },
    )
}

// The last run of `tier` in `lines` that had started by `at`.
fn begun(lines: &[Value], tier: &Tier, at: f64) -> Option<String> {
    let starts = lines.iter().filter(|l| l["event"] == tier.start);
    let by = starts.filter(|l| {
        l["utc"]
            .as_str()
            .and_then(karo_os::iso::parse)
            .is_some_and(|t| t <= at)
    });
    by.filter_map(|l| l[tier.id].as_str())
        .next_back()
        .map(str::to_owned)
}

// The output of a builder's run in tree `clone`, its first build begun at `start`: what `scripts/gates/last-run.sh` keeps in the tree's
// git directory, `live/<key>.<pid>.<epoch>/part` for two hours, and `<key>.log` once it has ended. The run is the last of `live/` begun by
// then, or the first log ended after it.
#[must_use]
pub fn kept_output(clone: &Path, start: f64) -> Option<String> {
    let dir = crate::git::git(clone, &["rev-parse", "--absolute-git-dir"])?;
    let store = Path::new(dir.trim()).join("last-run");
    let of = |d: &Path| -> Vec<std::path::PathBuf> {
        let all = std::fs::read_dir(d).into_iter().flatten().flatten();
        all.map(|e| e.path()).collect()
    };
    let begun = |p: &Path| p.extension()?.to_str()?.parse::<f64>().ok();
    let live = of(&store.join("live"))
        .into_iter()
        .filter(|p| p.join("part").is_file())
        .filter_map(|p| Some((begun(&p).filter(|t| *t <= start)?, p.join("part"))))
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let ended = || {
        of(&store)
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "log"))
            .filter_map(|p| {
                let at = super::super::find::last_write(Some(&p))?;
                (at >= start).then_some((at, p))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    };
    std::fs::read_to_string(live.or_else(ended)?.1).ok()
}

// Each crate's own path dependencies, by directory, from `git grep`'s lines `<rev>:<file>:<text>` of the manifests: those every build
// takes, and those its tests alone do.
type Deps = BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)>;

fn joined(dir: &str, rel: &str) -> String {
    let mut parts: Vec<&str> = dir.split('/').collect();
    for p in rel.split('/') {
        if p == ".." {
            parts.pop();
        } else {
            parts.push(p);
        }
    }
    parts.join("/")
}

fn deps(lines: &str) -> Deps {
    let mut out = Deps::new();
    let mut tests = false;
    for l in lines.lines() {
        let mut parts = l.splitn(3, ':').skip(1);
        let (Some(file), Some(text)) = (parts.next(), parts.next()) else {
            continue;
        };
        let dir = file.trim_end_matches("/Cargo.toml");
        let own = out.entry(dir.to_owned()).or_default();
        if text.starts_with('[') {
            tests = text.contains("dev-dependencies");
        } else if let Some((_, rest)) = text.split_once("path = \"") {
            let to = joined(dir, rest.split('"').next().unwrap_or_default());
            if tests { &mut own.1 } else { &mut own.0 }.insert(to);
        }
    }
    out
}

// The crates that a change of `krate` compiles beside it: those built on it at any depth, and those whose tests are.
fn above(deps: &Deps, krate: &str) -> usize {
    let mut on: BTreeSet<&str> = BTreeSet::from([krate]);
    loop {
        let more: Vec<&str> = deps
            .iter()
            .filter(|(k, (all, _))| {
                !on.contains(k.as_str()) && all.iter().any(|d| on.contains(d.as_str()))
            })
            .map(|(k, _)| k.as_str())
            .collect();
        if more.is_empty() {
            break;
        }
        on.extend(more);
    }
    let tests = deps
        .iter()
        .filter(|(k, (_, dev))| {
            !on.contains(k.as_str()) && dev.iter().any(|d| on.contains(d.as_str()))
        })
        .count();
    on.len() - 1 + tests
}

// The crate changed between `from` and `to` whose change reaches the most others, with how many, and how many crates changed. None where
// git cannot say or no crate changed.
#[must_use]
pub fn reach(common: &Path, from: &str, to: &str) -> Option<(String, usize, usize)> {
    let changed = crate::git::git(common, &["diff", "--name-only", from, to, "--", "rust"])?;
    let words = [
        "grep",
        "-E",
        "^\\[|path = \"",
        to,
        "--",
        "rust/**/Cargo.toml",
    ];
    let deps = deps(&crate::git::git(common, &words)?);
    let owner = |f: &str| {
        deps.keys()
            .filter(|d| {
                f.strip_prefix(d.as_str())
                    .is_some_and(|r| r.starts_with('/'))
            })
            .max_by_key(|d| d.len())
    };
    let crates: BTreeSet<&String> = changed.lines().filter_map(owner).collect();
    let far = crates.iter().map(|c| (above(&deps, c), *c)).max()?;
    Some((far.1.clone(), far.0, crates.len()))
}

#[cfg(test)]
mod tests;
