// THE GATE'S LATER REDS JOIN THE FRONT (468 T276): a fix-up is handed out at its gate's first red, while the gate still runs, and
// the lane appends each later red to the one repair entry in place (468 T20, the lane's `repairs::amend`) - so the red crates named
// after `--cover` at the handout are that first red alone. r274 named rust/gate/crates/lane while rust/guard and rust/guard/shared
// went red within a minute, r277 lane while rust/gate/crates/measure and rust/guard did
// (`docs/process/POOL_TREE_PREWARMED/measurements/2026-12-06/468-t257-cover-prewarm/results.md`). With `--repair <id>` the pre-warm reads
// that entry again before each build where its file changed, and a crate red since has its coverage build asked next, after the reds still
// queued: moved to the front where it waits, added where it was never asked (a crate that did not move), never asked twice.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_base::names::LANE_DIR;
use l7r_queue::builder_queue::repairs::{Repair, FILE};
use serde_json::Value;

use super::{shown, Job, Queue, World};

// The repair entry a fix-up's pre-warm reads again, and what it has asked.
pub(in crate::rustc) struct Late {
    // The repairs' file and the entry's id; none where no id is named.
    file: Option<(PathBuf, String)>,
    // The file's time and length when last read: read again only where either moved.
    seen: Option<(SystemTime, u64)>,
    // The crates whose coverage build was queued at the start or asked since - never asked again.
    asked: BTreeSet<PathBuf>,
    // The red crates' coverage builds, asked first.
    red: BTreeSet<PathBuf>,
}

impl Late {
    // The entry `id` of the clone `world` stands in, over the queue `todo` as it starts with the gate's `red` crates first.
    pub(in crate::rustc) fn of(
        world: &World,
        id: Option<&str>,
        todo: &Queue,
        red: &[PathBuf],
    ) -> Self {
        let common = crate::plan::git_line(
            &world.root,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        );
        let file = id
            .filter(|_| !common.is_empty())
            .map(|i| (Path::new(&common).join(LANE_DIR).join(FILE), i.to_owned()));
        let asked = todo
            .iter()
            .filter(|(_, j)| *j == Job::Cover)
            .map(|(m, _)| m.clone())
            .collect();
        Self {
            file,
            seen: None,
            asked,
            red: red.iter().cloned().collect(),
        }
    }

    // The crates the entry names red now and none asked yet, their coverage builds put after the reds still at the front of
    // `todo`; a line naming them, none where there are none.
    pub(in crate::rustc) fn join(&mut self, world: &World, todo: &mut Queue) -> String {
        let Some((file, id)) = &self.file else {
            return String::new();
        };
        let stamp = std::fs::metadata(file)
            .ok()
            .and_then(|m| Some((m.modified().ok()?, m.len())));
        if stamp.is_none() || stamp == self.seen {
            return String::new();
        }
        self.seen = stamp;
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let dirs = units_of(&text, id).crates();
        let new: Vec<PathBuf> = super::reds(world, &dirs)
            .into_iter()
            .filter(|m| !self.red.contains(m))
            .collect();
        if new.is_empty() {
            return String::new();
        }
        let at = todo
            .iter()
            .take_while(|(m, j)| *j == Job::Cover && self.red.contains(m))
            .count();
        let mut named = Vec::new();
        for m in &new {
            self.red.insert(m.clone());
            let queued = todo.iter().position(|(q, j)| q == m && *j == Job::Cover);
            if let Some(i) = queued {
                todo.remove(i);
            } else if !self.asked.insert(m.clone()) {
                // built already, or warm from an earlier pre-warm: nothing to ask
                continue;
            }
            todo.insert(at + named.len(), (m.clone(), Job::Cover));
            named.push(shown(world, m));
        }
        if named.is_empty() {
            return String::new();
        }
        format!(
            "prewarm: red since in its repair {id}: {} - its coverage build asked next\n",
            named.join(" ")
        )
    }
}

// The entry `id` of the repairs' `text` as its red units name crates (its last line of that id; none where none is): a fix-up's.
fn units_of(text: &str, id: &str) -> Repair {
    let entry = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|e| e["repair"] == id)
        .next_back();
    let words = |e: &Value, k: &str| e[k].as_str().unwrap_or_default().to_owned();
    entry.map_or_else(Repair::default, |e| Repair {
        kind: words(&e, "kind"),
        why: words(&e, "why"),
        units: e["units"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|u| u.as_str().map(str::to_owned))
            .collect(),
        ..Repair::default()
    })
}
