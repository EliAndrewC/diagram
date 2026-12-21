// EACH TASK'S MEMORY (501 T12; the GM, 2026-12-21, RN-226: a per-builder cap "as a decision based on measurements"): the peak and the
// mean of its tree's PSS over the samples that name its holder (`tree_pss`, the sampler's `pss.rs`), read from every samples file
// the sampler keeps (a week, `sampler::KEEP_S`), so a task's figure is its whole, the samples before the window too. A task no sample
// names - one built before 501 T12, or a subagent of the coordinating session's process whose tree held no process - is a dash.
// The table's last section is the percentiles of those figures over the window's tasks, the figures a cap is set from.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::super::super::events::fixed;
use super::super::super::sampler;
use super::{head, line, Task};

// One holder's samples: its peak and mean PSS in bytes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Mem {
    pub peak: u64,
    pub mean: f64,
}

// Every holder's figures from the samples files under the git common directory `common`.
pub(super) fn read(common: &Path) -> BTreeMap<String, Mem> {
    let dir = common.join(sampler::DIR);
    let texts = sampler::files(&dir).into_iter();
    let texts: Vec<String> = texts
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .collect();
    of(texts.iter().flat_map(|t| t.lines()))
}

// The figures of the sample `lines`, a line without `tree_pss` (most of them, before 501 T12) skipped unparsed.
#[expect(
    clippy::cast_precision_loss,
    reason = "bytes and counts of samples, far under 2^52"
)]
fn of<'a>(lines: impl Iterator<Item = &'a str>) -> BTreeMap<String, Mem> {
    let mut sums: BTreeMap<String, (u64, u64, u64)> = BTreeMap::new();
    for text in lines.filter(|l| l.contains("\"tree_pss\"")) {
        let Ok(row) = serde_json::from_str::<Value>(text) else {
            continue;
        };
        let each = row["tree_pss"].as_object().into_iter().flatten();
        for (holder, bytes) in each {
            let bytes = bytes.as_u64().unwrap_or(0);
            let (peak, total, n) = sums.entry(holder.clone()).or_default();
            *peak = (*peak).max(bytes);
            *total += bytes;
            *n += 1;
        }
    }
    let mem = |(peak, total, n): (u64, u64, u64)| Mem {
        peak,
        mean: total as f64 / n as f64,
    };
    sums.into_iter().map(|(h, s)| (h, mem(s))).collect()
}

// `bytes` in GiB to two places.
pub(super) fn gib(bytes: f64) -> String {
    fixed(bytes / f64::from(1u32 << 30), 2)
}

// The two cells of `t`'s row: its peak and mean in GiB, dashes where no sample names it.
#[expect(clippy::cast_precision_loss, reason = "bytes, far under 2^52")]
pub(super) fn cells(t: &Task) -> [String; 2] {
    t.mem.map_or_else(
        || ["-".to_owned(), "-".to_owned()],
        |m| [gib(m.peak as f64), gib(m.mean)],
    )
}

// The value at each of the 10th, 50th, 90th and 99th percentiles (nearest rank) of `values`, sorted here.
fn ranks(mut values: Vec<f64>) -> Vec<String> {
    values.sort_by(f64::total_cmp);
    let at = |pct: usize| {
        let rank = (values.len() * pct).div_ceil(100).max(1);
        gib(values[rank - 1])
    };
    [10, 50, 90, 99].map(at).to_vec()
}

// THE PERCENTILES of the window's `tasks`' peaks and means, over those a sample names; where none does, a line that says so.
#[expect(clippy::cast_precision_loss, reason = "bytes, far under 2^52")]
pub(super) fn section(out: &mut String, tasks: &[&Task]) {
    let known: Vec<Mem> = tasks.iter().filter_map(|t| t.mem).collect();
    let _ = writeln!(
        out,
        "\n## Each task's memory, its tree's PSS in GiB (`tree_pss` of the sampler's samples)\n"
    );
    if known.is_empty() {
        out.push_str("No task of the window is named by a sample.\n");
        return;
    }
    let _ = writeln!(out, "Over {} task(s) named by a sample.\n", known.len());
    head(out, &["figure", "p10", "median", "p90", "p99"]);
    let peaks = known.iter().map(|m| m.peak as f64).collect();
    let means = known.iter().map(|m| m.mean).collect();
    for (name, values) in [("peak", peaks), ("mean", means)] {
        let cells = [vec![name.to_owned()], ranks(values)].concat();
        line(out, &cells);
    }
}

#[cfg(test)]
mod tests;
