// THE RECORDS OUTSIDE GIT THAT NAME MOVED TASKS: the run list and the holds (`pool-hold.json`) and the open repairs
// (`l7r-lane/repairs.jsonl`). The move renames them in a copy, `l7r-specs-move/after` in the git common directory, beside the copy it began
// from, `before`; a move that is thrown away or made again so changes nothing. [`put`] then changes in the records as they stand by then
// just what the move changed: each line of `before` that reads otherwise in `after`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use l7r_lane::lane_log::write::{edited, REPAIRS};
use l7r_lane::pool_hold;
use l7r_text::names::LANE_DIR;
use serde_json::Value;

use super::at;
use crate::write_file;

// The copies' directory in the git common directory.
pub const DIR: &str = "l7r-specs-move";

// The records of `common` copied into `to`, whatever stood there taken away.
pub(super) fn copied(common: &Path, to: &Path) -> Result<(), String> {
    if to.exists() {
        at(to, std::fs::remove_dir_all(to))?;
    }
    let lane = to.join(LANE_DIR);
    at(&lane, std::fs::create_dir_all(&lane))?;
    for file in [
        PathBuf::from(pool_hold::FILE),
        Path::new(LANE_DIR).join(REPAIRS),
    ] {
        let from = common.join(&file);
        if from.is_file() {
            at(&from, std::fs::copy(&from, to.join(&file)))?;
        }
    }
    Ok(())
}

// Both copies laid in `common`: the one the move renames.
pub(super) fn laid(common: &Path) -> Result<PathBuf, String> {
    let dir = common.join(DIR);
    copied(common, &dir.join("before"))?;
    let after = dir.join("after");
    copied(common, &after)?;
    Ok(after)
}

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

// The holds' text a value a line, by which two of them are compared.
fn lines_of(text: &str) -> Result<String, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|e| format!("{}: {e}", pool_hold::FILE))?;
    serde_json::to_string_pretty(&value).map_err(|e| e.to_string())
}

// `now` with each line of `before` that `after` changed written as `after` has it.
fn renamed(now: &str, before: &str, after: &str) -> String {
    let pairs = before.lines().zip(after.lines());
    let to: BTreeMap<&str, &str> = pairs.filter(|(b, a)| b != a).collect();
    let lines = now.split_inclusive('\n').map(|line| {
        let bare = line.trim_end_matches('\n');
        to.get(bare).map_or_else(
            || line.to_owned(),
            |new| format!("{new}{}", &line[bare.len()..]),
        )
    });
    lines.collect()
}

// What the move changed in its copy put into the records of `common`.
//
// # Errors
// A record that cannot be read or written.
pub fn put(common: &Path) -> Result<(), String> {
    let (before, after) = (
        common.join(DIR).join("before"),
        common.join(DIR).join("after"),
    );
    let of = |dir: &Path| text(&dir.join(pool_hold::FILE));
    let holds = common.join(pool_hold::FILE);
    if after.join(pool_hold::FILE).is_file() && holds.is_file() {
        let new = renamed(
            &lines_of(&text(&holds))?,
            &lines_of(&of(&before))?,
            &lines_of(&of(&after))?,
        );
        let new: Value =
            serde_json::from_str(&new).map_err(|e| format!("{}: {e}", pool_hold::FILE))?;
        write_file(&holds, format!("{new}\n").as_bytes())?;
    }
    let of = |dir: &Path| text(&dir.join(LANE_DIR).join(REPAIRS));
    edited(common, &mut |now: &str| {
        renamed(now, &of(&before), &of(&after))
    })
}
