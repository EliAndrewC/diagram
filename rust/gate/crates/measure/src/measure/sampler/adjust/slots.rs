//! THE BUILD-SLOT WAITS THE BUILDER COUNT READS (461 T244): the pool trees' `slot-wait` `Phase` lines, as `make sampler-report`'s
//! slot-wait column counts them (`report/beside.rs`: not a `scratch` hold, from a builder's pool tree - neither the clone's, the
//! lane's nor the correctness tier's), read as the event logs grow. A wait's line is written when the wait ends, so a wait still
//! going is counted once it is over.
//!
//! The logs are about 150 MB (`<git common dir>/l7r-events/*.jsonl`, the samples' folder not descended), so they are never read
//! whole: the first scan takes each log's end, and each later scan reads only the whole lines written since, a log first seen
//! then from its start. A log grown shorter (rewritten) is read again from its start.

use std::collections::{BTreeSet, HashMap};
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

/// The waits read so far, and where each log was read to.
#[derive(Default)]
pub struct Waits {
    read_to: HashMap<PathBuf, u64>,
    started: bool,
    /// Each wait: its start and end, epoch seconds.
    pub waits: Vec<(f64, f64)>,
}

fn epoch(v: &Value, key: &str) -> Option<f64> {
    let t = l7r_shared::checks::arbiter::epoch_iso(v.get(key)?.as_str()?);
    (t > 0.0).then_some(t)
}

fn name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl Waits {
    /// The lines written since the last scan read, under the clone whose git common directory is `common`.
    pub fn scan(&mut self, common: &Path) {
        let trees: BTreeSet<String> = l7r_shared::builder_pool::read(common)
            .iter()
            .map(|t| name(&t.tree))
            .collect();
        let logs = std::fs::read_dir(common.join("l7r-events"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "jsonl") && p.is_file());
        for log in logs {
            let len = log.metadata().map_or(0, |m| m.len());
            let from = match self.read_to.get(&log) {
                None if !self.started => len,
                None => 0,
                Some(&at) if at > len => 0,
                Some(&at) => at,
            };
            let got = if from < len {
                self.read_lines(&log, from, &trees)
            } else {
                0
            };
            self.read_to.insert(log, from + got);
        }
        self.started = true;
    }

    /// The whole lines of `log` from byte `from` read, the pool `trees`' waits kept; the bytes taken.
    fn read_lines(&mut self, log: &Path, from: u64, trees: &BTreeSet<String>) -> u64 {
        let mut bytes = Vec::new();
        let read = std::fs::File::open(log).and_then(|mut f| {
            f.seek(SeekFrom::Start(from))?;
            f.read_to_end(&mut bytes)
        });
        // unreadable, or no whole line yet: nothing taken
        let Some(whole) = read
            .ok()
            .and_then(|_| bytes.iter().rposition(|b| *b == b'\n'))
            .map(|i| i + 1)
        else {
            return 0;
        };
        for line in bytes[..whole].split(|b| *b == b'\n') {
            if !line.windows(11).any(|w| w == b"\"slot-wait\"") {
                continue;
            }
            let clean: Vec<u8> = line.iter().copied().filter(|b| *b != 0).collect();
            let Ok(v) = serde_json::from_slice::<Value>(&clean) else {
                continue;
            };
            let is = |k: &str, want: &str| v.get(k).and_then(Value::as_str) == Some(want);
            let scratch = v
                .get("scratch")
                .is_some_and(|s| s.as_bool() != Some(false) && !s.is_null());
            let tree = name(Path::new(
                v.get("clone").and_then(Value::as_str).unwrap_or(""),
            ));
            if !is("ev", "Phase") || !is("step", "slot-wait") || scratch || !trees.contains(&tree) {
                continue;
            }
            if let (Some(a), Some(b)) = (epoch(&v, "t0"), epoch(&v, "t1")) {
                self.waits.push((a, b.max(a)));
            }
        }
        u64::try_from(whole).unwrap_or(0)
    }

    /// The waits that ended before `from` dropped.
    pub fn prune(&mut self, from: f64) {
        self.waits.retain(|w| w.1 >= from);
    }

    /// The seconds waited between `from` and `to`.
    #[must_use]
    pub fn within(&self, from: f64, to: f64) -> f64 {
        self.waits
            .iter()
            .map(|(a, b)| (b.min(to) - a.max(from)).max(0.0))
            .sum()
    }
}
