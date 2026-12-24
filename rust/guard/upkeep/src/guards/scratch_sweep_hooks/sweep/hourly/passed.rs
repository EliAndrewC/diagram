// What a sweep that freed next to nothing passed over: the largest folders on that disk and why each stayed, for its record. The
// watchdog says them where the disk goes on filling (`rust/gate/crates/lane_watch/src/watchdog/disk/filling.rs`), so that what fills it
// is named and need not be looked for. A sweep that freed something sizes nothing, since the sizes cost a walk of every folder.

use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::{json, Value};

use super::{children, held, idle, kept_root, size, tmp, Round};

// How long the folders of one disk are sized, in seconds (GUESS, a knob: `L7R_SWEEP_SIZING_SECS`); those left are counted, not sized.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub(super) const SIZING_SECS: f64 = 120.0;
// How many folders are named (GUESS): enough to show what fills the disk, few enough for one line.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
const LISTED: usize = 5;

// The disks a sweep relieves, as its record names them: the one that holds the repository and the build output, and `/tmp`'s.
pub(super) const DISKS: [&str; 2] = ["image", "tmp"];

// By disk, where `freed` (in the order of [`DISKS`]) is under the knob: the largest folders passed over, each with its bytes and why, and
// how many were left unsized.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub(super) fn over(round: &Round, live: &[PathBuf], freed: [u64; 2]) -> Value {
    let mut out = json!({});
    for (disk, freed) in DISKS.into_iter().zip(freed) {
        if freed >= round.c.hourly.little {
            continue;
        }
        let image = disk == DISKS[0];
        let folders = if image {
            on_image(round)
        } else {
            on_tmp(round)
        };
        let began = Instant::now();
        let (mut sized, mut left) = (Vec::new(), 0);
        for (path, name) in folders {
            if began.elapsed() >= round.c.hourly.sizing {
                left += 1;
            } else {
                sized.push((size(&path), path, name));
            }
        }
        sized.sort_by_key(|(bytes, _, _)| std::cmp::Reverse(*bytes));
        let largest: Vec<Value> = sized
            .into_iter()
            .take(LISTED)
            .map(|(bytes, path, name)| {
                let why = if image {
                    image_why(round, &path, &name)
                } else {
                    tmp_why(round, live, &path)
                };
                json!({"folder": name, "bytes": bytes, "why": why})
            })
            .collect();
        out[disk] = json!({"largest": largest, "unsized": left});
    }
    out
}

// The build directories, and the moved scratch as one.
fn on_image(round: &Round) -> Vec<(PathBuf, String)> {
    let kept = kept_root(round.c);
    let moved = kept.is_dir().then(|| (kept, super::KEPT.to_owned()));
    let trees = children(&round.c.cargo).into_iter();
    trees.map(|(p, n, _)| (p, n)).chain(moved).collect()
}

fn image_why(round: &Round, path: &Path, name: &str) -> &'static str {
    if path == kept_root(round.c) {
        "moved scratch, deleted only after its days there"
    } else if round.skipped.iter().any(|n| n == name) {
        "its own build runs"
    } else if round.reached.iter().any(|n| n == name) {
        "what is left in it is not past its age"
    } else {
        "the sweep's time ran out before it"
    }
}

// This user's entries at the top of `/tmp`, and in place of the session root each session's folder in it.
fn on_tmp(round: &Round) -> Vec<(PathBuf, String)> {
    let c = round.c;
    let top = children(&c.tmp)
        .into_iter()
        .filter(|(p, _, m)| m.uid() == c.uid && *p != c.root);
    let sessions = children(&c.root)
        .into_iter()
        .flat_map(|(slug, _, _)| children(&slug));
    top.chain(sessions)
        .map(|(p, n, _)| {
            let name = p.strip_prefix(&c.tmp).map(|r| r.display().to_string());
            (p, name.unwrap_or(n))
        })
        .collect()
}

fn tmp_why(round: &Round, live: &[PathBuf], path: &Path) -> &'static str {
    let cutoff = round.before(round.c.hourly.scratch);
    if path.starts_with(&round.c.root) {
        "a session's own folder, of which only finished outputs are moved"
    } else if held(live, path) {
        "a live process holds something in it"
    } else if !idle(path, cutoff) {
        "written too lately"
    } else if !tmp::unused(path, cutoff) {
        "it holds a socket or a pipe"
    } else if round.cut {
        "the sweep's time ran out"
    } else {
        "no scratch the sweep moves, or no room to move it to"
    }
}

#[cfg(test)]
mod tests;
