// The days the host's nightly tidy packed, read beside today's (483 T62). `claude-tidy`, a host timer set up on 2026-12-17 at the
// GM's request (the coordinator's handoff of that day), runs at 03:30 each night: it packs every UTC day before today in the guard
// log into `archive/<YYYY-MM-DD>.tar.gz`, removes that day's entries and deletes what is older than 30 days. So the directory itself
// held only today's (4,507 entries on 2026-12-21 at 10:37Z, the earliest 00:00:23Z), and `make guard-log GUARD=coordinator`,
// COORDINATOR_ONLY_ORCHESTRATES's falsifier reader, could not count over its window of the last 50 landed tasks. A listing now reads
// every archive on or after its `--since` day (every one without it) as well.
//
// THE ARCHIVE INDEX: an archive is unpacked once, into a scratch directory, and its rows kept in an index of their own beside the live
// one, each row naming its archive by name and size, so a later listing reads that index alone; an archive whose name and size are
// not in it (new, or packed again) is unpacked anew. The index is written whole (a temporary renamed over it) to the rows of the
// archives still there, so the tidy's 30-day deletion shrinks it too. WHY: the 30 archives held 17 MB packed on 2026-12-21.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::tempdir::TempDir;
use serde_json::Value;

use super::Indexed;

const DIR: &str = "archive";
const INDEX: &str = "guard-log-archive-index.v1.jsonl";

// Each archive in `dir`'s `archive/` on or after `since`'s day, by name: its key (`<name>:<size>`) and its path.
fn archives(dir: &Path, since: Option<&str>) -> Vec<(String, PathBuf)> {
    let day = since.map(|s| s.get(..10).unwrap_or(s));
    let mut found: Vec<(String, PathBuf)> = std::fs::read_dir(dir.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let stem = name.strip_suffix(".tar.gz")?.to_owned();
            let size = e.metadata().ok()?.len();
            day.is_none_or(|d| stem.as_str() >= d)
                .then(|| (format!("{name}:{size}"), e.path()))
        })
        .collect();
    found.sort();
    found
}

// The entries an archive holds, by file name: unpacked into a scratch directory, removed after; none where `tar` fails.
fn unpack(archive: &Path) -> HashMap<String, Value> {
    let scratch = TempDir::new("guard-log-archive");
    let ok = Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(scratch.path())
        .status()
        .is_ok_and(|s| s.success());
    if !ok {
        return HashMap::new();
    }
    super::names(scratch.path())
        .into_iter()
        .filter_map(|n| Some((n.clone(), super::entry(scratch.path(), &n)?)))
        .collect()
}

// The archived firings on or after `since`'s day, but those named in `live` (an entry still in the directory is read from there).
pub(super) fn rows(dir: &Path, since: Option<&str>, live: &HashSet<String>) -> Vec<Indexed> {
    let index = dir.join(INDEX);
    let held: Vec<Indexed> = std::fs::read_to_string(&index)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let every: HashSet<String> = archives(dir, None).into_iter().map(|(k, _)| k).collect();
    let known: HashSet<String> = held.iter().filter_map(|r| r.a.clone()).collect();
    let stale = held
        .iter()
        .any(|r| !r.a.as_ref().is_some_and(|a| every.contains(a)));
    let mut kept: Vec<Indexed> = held
        .into_iter()
        .filter(|r| r.a.as_ref().is_some_and(|a| every.contains(a)))
        .collect();
    let mut grew = false;
    for (key, path) in archives(dir, since) {
        if known.contains(&key) {
            continue;
        }
        for (n, row) in unpack(&path) {
            let mut r = Indexed::of(n, &row);
            r.a = Some(key.clone());
            kept.push(r);
            grew = true;
        }
    }
    if stale || grew {
        write(&index, &kept);
    }
    let wanted: HashSet<String> = archives(dir, since).into_iter().map(|(k, _)| k).collect();
    kept.into_iter()
        .filter(|r| r.a.as_ref().is_some_and(|a| wanted.contains(a)) && !live.contains(&r.n))
        .collect()
}

// The index written whole: a temporary of this process renamed over it, so a listing at the same time reads the old or the new.
fn write(index: &Path, rows: &[Indexed]) {
    let text: String = rows
        .iter()
        .filter_map(|r| serde_json::to_string(r).ok())
        .map(|l| l + "\n")
        .collect();
    let temporary = index.with_extension(format!("tmp-{}", std::process::id()));
    if std::fs::write(&temporary, text).is_ok() {
        let _ = std::fs::rename(&temporary, index);
    }
}

// The archived entries the full form reads, each archive unpacked once a listing.
#[derive(Default)]
pub(super) struct Unpacked {
    held: HashMap<String, HashMap<String, Value>>,
}

impl Unpacked {
    // Entry `n` of the archive keyed `key` in `dir`; none where the archive or the entry is gone.
    pub(super) fn entry(&mut self, dir: &Path, key: &str, n: &str) -> Option<Value> {
        let entries = self.held.entry(key.to_owned()).or_insert_with(|| {
            let name = key.rsplit_once(':').map_or(key, |(name, _)| name);
            unpack(&dir.join(DIR).join(name))
        });
        entries.get(n).cloned()
    }
}

#[cfg(test)]
mod tests;
