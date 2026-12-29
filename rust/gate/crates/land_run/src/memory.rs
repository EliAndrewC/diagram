// How many workers the landing cohort gets beside a running gate: the processors and the memory the gate leaves.

use std::path::Path;
use std::time::SystemTime;

use karo_gate_memory::mem_limit;
use karo_text::py_text::{split, strip};

use super::Land;

// What the gate holds at its peak, kept free for it when the cohort's workers are sized (3.1 GB measured on six workers, rounded
// up), and the memory allowed for each cohort worker.
const GATE_RESERVE_MB: i64 = 3500;
const ROLL_MB: i64 = 500;
const GATE_WORKERS: i64 = 6;

// The processors online, from the kernel's list (`0-11`, `0,2-5`), or None where it cannot be read.
pub(super) fn cpus_online(path: &Path) -> Option<i64> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut n = 0;
    for part in strip(&text).split(',') {
        let (lo, hi) = part.split_once('-').unwrap_or((part, part));
        let (lo, hi): (i64, i64) = (lo.parse().ok()?, hi.parse().ok()?);
        n += hi - lo + 1;
    }
    Some(n)
}

// A whole number, with whitespace around it and single underscores between its digits allowed, as Python's `int` reads one.
fn py_int(text: &str) -> Result<i64, String> {
    let t = strip(text);
    let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
    let ok = !digits.is_empty()
        && !digits.starts_with('_')
        && !digits.ends_with('_')
        && !digits.contains("__")
        && digits.chars().all(|c| c.is_ascii_digit() || c == '_');
    if !ok {
        return Err(format!(
            "ValueError: invalid literal for int() with base 10: {text:?}"
        ));
    }
    t.replace('_', "")
        .parse()
        .map_err(|e| format!("ValueError: {e}"))
}

// The second field of a line, an error where it has none.
fn second(line: &str) -> Result<&str, String> {
    split(line)
        .get(1)
        .copied()
        .ok_or_else(|| "IndexError: list index out of range".to_owned())
}

impl Land {
    // The memory free to this container, MB: the host's `MemAvailable`, and no more than the container's limit and the containers'
    // shared one leave (`mem_limit::free_mib`, which counts as a builder's start does). The host's figure alone can be larger than
    // the cap the container may fill, and a cohort sized from its own container's alone can take the shared cap to its limit, where
    // memguard kills another session's process.
    pub(super) fn memory_free_mb(&self) -> Result<i64, String> {
        // no file, no line, no number, or bytes that are no text give the fallback; a line with no second field is an error
        let fallback = GATE_RESERVE_MB + 4 * ROLL_MB;
        let text = std::fs::read(&self.meminfo)
            .ok()
            .and_then(|b| String::from_utf8(b).ok());
        let mut avail = match text
            .as_deref()
            .and_then(|t| t.lines().find(|l| l.starts_with("MemAvailable:")))
        {
            Some(line) => py_int(second(line)?).map_or(fallback, |kb| kb.div_euclid(1024)),
            None => fallback,
        };
        if let Some(free) = mem_limit::free_mib(&self.cgroup, &self.slots, SystemTime::now()) {
            avail = avail.min(i64::try_from(free).unwrap_or(i64::MAX));
        }
        Ok(avail)
    }

    // The cohort's workers beside a running gate - the processors the gate leaves and the memory it leaves, at least 2 - and the memory
    // (MB) they were sized from.
    pub(super) fn cohort_jobs(&self) -> Result<(i64, i64), String> {
        let avail = self.memory_free_mb()?;
        let cpus = self.cpus.unwrap_or(4) - 2 - GATE_WORKERS;
        let by_memory = (avail - GATE_RESERVE_MB).div_euclid(ROLL_MB);
        Ok((cpus.min(by_memory).max(2), avail))
    }
}

#[cfg(test)]
pub mod tests;
