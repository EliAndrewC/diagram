// `make status-line [DRAFT=<file>]`: the line that a draft of the format would give now, so that a change can be tried before the
// status line shows it. Nothing is changed. What is wrong with the draft is said on stderr with exit 1: why it does not parse,
// each name that no field has, and each error it would meet in a state the lane is not in now ([`format::faults`]). With no draft
// it reads the switch home's own file.

use std::path::Path;

use karo_gate_core::Reply;

use super::format;
use crate::asks::Asks;

// `karo-gate lane segment --draft [<file>]` from `cwd`.
pub(crate) fn cli(cwd: &Path, draft: Option<&str>, asks: &dyn Asks) -> Reply {
    let refused = |why: &str| Reply {
        stdout: String::new(),
        stderr: format!("status-line: {why}\n"),
        code: 2,
    };
    let Ok(Some(common)) = asks.clone_dir() else {
        return refused("no repository here");
    };
    let home = karo_lane_facts::knobs::clone_of(&common);
    let file = draft.map_or_else(|| home.join(format::FILE), |f| cwd.join(f));
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) => return refused(&format!("{}: {e}", file.display())),
    };
    let faults = format::faults(&text);
    let line = format::fill(&text, &super::fields(&common, cwd, asks));
    Reply {
        stdout: line.map(|l| l + "\n").unwrap_or_default(),
        stderr: faults
            .iter()
            .map(|f| format!("status-line: {}: {f}\n", file.display()))
            .collect(),
        code: i32::from(!faults.is_empty()),
    }
}

#[cfg(test)]
mod tests;
