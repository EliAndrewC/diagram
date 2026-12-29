// `make map`'s Phase lines, which feed the task time breakdown (`make task-time`): each map writes its steps through the one Phase writer
// (`phase_row`, `append_row_with`), with `src` `map` and `name` the map, so that a cached map is told from a drawn one, and a drawing from
// its picture and its page.
//
// - `cached`: the map was served, from the reading of its entry to the last artifact linked.
// - `generate`, `render`, `page`: a drawn map's engine run, cut where each artifact was last written.
//
// The engine is one program and is not asked for its own timings: an edit to report them would move its build id, and so draw the whole
// pool again for a measurement. A step ends instead at its file's mtime in the staging folder, which works because the engine writes a
// building sheet's files in order: its svg, its png (unless the picture switch is set), its page (`draw` in
// `rust/building_maps/src/compound/cli.rs`). A hamlet's driver writes its svg and manifest at once, so all of it is `generate`; a hand sheet
// has no svg to generate, so its first step is `render`. A step whose file is not there writes no line, and the last step runs to the
// engine's exit, whatever it did after its file.

use std::path::Path;
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::{append_row_with, phase_row};
use serde_json::Value;

use super::Run;
use crate::walk::{Kind, Map};

// Each step of `kind`'s engine run and the artifact ending it, in the order the engine writes them.
fn steps(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Hamlet => &[("generate", ".driver.json")],
        Kind::Compound => &[("generate", ".svg"), ("render", ".png"), ("page", ".html")],
        _ => &[("render", ".png"), ("page", ".html")],
    }
}

// A drawn map's spans: each step from the last one's end to its artifact's mtime in `staging` (the last to the engine's exit `t1`),
// clamped inside the run `[t0, t1]`; a step whose artifact is not there is skipped.
#[must_use]
pub fn drawn(
    m: &Map,
    staging: &Path,
    (t0, t1): (SystemTime, SystemTime),
) -> Vec<(&'static str, SystemTime, SystemTime)> {
    let at = |end: &str| {
        let name = std::fs::read_dir(staging)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().ends_with(end))?;
        name.metadata().ok()?.modified().ok()
    };
    let found: Vec<(&str, SystemTime)> = steps(m.kind)
        .iter()
        .filter_map(|(step, end)| at(end).map(|t| (*step, t.clamp(t0, t1))))
        .collect();
    let mut out = Vec::new();
    let mut from = t0;
    for (i, (step, end)) in found.iter().enumerate() {
        let to = if i + 1 == found.len() { t1 } else { *end };
        out.push((*step, from, to.max(from)));
        from = to.max(from);
    }
    out
}

impl Run<'_> {
    // One step of map `m`'s, its line written now. A line that cannot be written is let go: the map stands without its timing.
    pub(super) fn phase(&self, m: &Map, step: &str, span: (SystemTime, SystemTime), code: i32) {
        let mut row = phase_row("map", step, span, code, &self.make, &self.root);
        row.insert("name".into(), Value::from(m.rel()));
        let _ = append_row_with(&self.root, None, row, &self.opts.env);
    }
}

#[cfg(test)]
mod tests;
