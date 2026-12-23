// `make status-line [DRAFT=<file>]` (502 T02): THE LINE A DRAFT OF THE FORMAT WOULD GIVE NOW, printed and nothing changed, its errors
// named on stderr with exit 1 - each name no field has, and each error it would meet in a state the lane is not in now
// ([`format::faults`]) -, so that the file is tried before the status line shows it. With no draft, the switch home's own file.

use std::path::Path;

use l7r_gate_core::Reply;

use super::format;

// `l7r-gate lane segment --draft [<file>]` from `cwd`.
pub(crate) fn cli(cwd: &Path, draft: Option<&str>) -> Reply {
    let refused = |why: &str| Reply {
        stdout: String::new(),
        stderr: format!("status-line: {why}\n"),
        code: 2,
    };
    let Ok(Some(common)) = crate::git::common_dir(cwd) else {
        return refused("no repository here");
    };
    let home = l7r_lane::tiers::clone_of(&common);
    let file = draft.map_or_else(|| home.join(format::FILE), |f| cwd.join(f));
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) => return refused(&format!("{}: {e}", file.display())),
    };
    let faults = format::faults(&text);
    let line = format::fill(&text, &super::fields(&common, cwd));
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
