// THE CRATES LEFT OUT WHILE THE WORK ON THEM IS HELD: the project's list `held-crates` (`.settings/project/names.toml`) names each such
// crate behind the tiers' knob that holds it, `<knob> <folder>`. Where the clone's record reads that knob `off`, a run's crates and the
// compile of the crates built on a change leave the crate out, so that a change of other code builds, tests, lints and covers none of
// it. A run that left one out says so, naming the knob.
// PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind

use std::path::{Path, PathBuf};

use karo_lane_facts::knobs;
use karo_project::Names;

// The knob that holds `manifest`, a crate's `Cargo.toml` under `root`, out of a run; none where no line of `held` names the crate, or the
// knob is on, no knob, or cannot be read: every check is whole then.
//
// PROCESS: HELD_CODE_LEFT_UNCHECKED.no_record_is_on
fn holds<'a>(root: &Path, held: &[&'a str], manifest: &Path) -> Option<&'a str> {
    let dir = super::kept::rel_dir(manifest, root);
    let dir = dir.trim_end_matches('/');
    let named = held.iter().filter_map(|line| line.split_once(' '));
    let mut knobs = named.filter(|(_, crate_)| *crate_ == dir).map(|(k, _)| k);
    let clone = knobs::clone_of(&knobs::common_of(root)?);
    knobs.find(|knob| knobs::value(&clone, knob).is_ok_and(|v| v == "off"))
}

// `found` without the crates whose work is held at `root`, and a line for each knob saying which it left out (empty where none was).
//
// PROCESS: HELD_CODE_LEFT_UNCHECKED.held_code_left_out, HELD_CODE_LEFT_UNCHECKED.skip_named
pub(super) fn kept(root: &Path, found: Vec<PathBuf>) -> (Vec<PathBuf>, String) {
    let names = Names::at(root);
    let held = names.list("held-crates");
    let (mut kept, mut out) = (Vec::new(), Vec::<(&str, Vec<String>)>::new());
    for manifest in found {
        let Some(knob) = holds(root, &held, &manifest) else {
            kept.push(manifest);
            continue;
        };
        let dir = super::kept::rel_dir(&manifest, root);
        let dir = dir.trim_end_matches('/').to_owned();
        match out.iter_mut().find(|(k, _)| *k == knob) {
            Some((_, dirs)) => dirs.push(dir),
            None => out.push((knob, vec![dir])),
        }
    }
    let line = |(knob, dirs): &(&str, Vec<String>)| {
        let dirs = dirs.join(", ");
        format!("rust-checks: {knob} off: the Rust checks of {dirs} skipped (make tiers SET={knob}=on REASON=\"<why>\" restores them)\n")
    };
    (kept, out.iter().map(line).collect())
}

// The reply of a run left with no crate to `cmd`: `said`, the line of those left out, then that there is nothing to do.
pub(super) fn nothing(said: &str, cmd: &str) -> crate::Reply {
    crate::Reply {
        stdout: format!(
            "{said}rust-checks: no Rust crate under {}/ - nothing to {cmd}\n",
            karo_gate_rustc_base::CRATES
        ),
        stderr: String::new(),
        code: 0,
    }
}
