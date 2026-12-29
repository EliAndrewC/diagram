// What a delta owes in reviews, and what a review's dispatch asks first and is given: the map project's program `karo-maps-reviews`, which
// answers the verbs that `.settings/project/reviews.toml` lists. It is asked as `karo-gate` is, `reviews <verb>`, so that what the gate's
// programs ask of a command line (`karo_gate_core::via_make`) is asked of it too.

pub mod reviews;

#[cfg(test)]
use karo_gate_review_worlds as layout_world;

use std::path::PathBuf;

use karo_gate_core::{checks, cohort, record, Reply};

use crate::reviews::{owed, prereq, snapshot};

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-maps-reviews";

// The command line `reviews <verb> <word>...`; its usage for any other, by which the build that is kept is known to start.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let run: fn(&[String]) -> Reply = match args {
        [area, verb, ..] if area == "reviews" => match verb.as_str() {
            "owed" => owed::cli,
            "deferred" => owed::deferred::cli,
            "discharge" => owed::discharged::cli,
            "prereq" => prereq::cli,
            "snapshot" => snapshot::cli,
            "agent-sync" => agent_sync,
            _ => usage,
        },
        _ => usage,
    };
    Some(run(args.get(2..).unwrap_or_default()))
}

// The agent files that repeat a page, in the tree that the gate's launcher names.
fn agent_sync(rest: &[String]) -> Reply {
    let tree = std::env::var_os("KARO_GATE_TREE").map_or_else(|| ".".into(), PathBuf::from);
    karo_maps_agent_sync::cli(rest, &tree, karo_maps_agent_sync::SYNC)
}

fn usage(_: &[String]) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!(
            "usage: {NAME} reviews owed|deferred|discharge|prereq|snapshot|agent-sync ...\n"
        ),
        code: 2,
    }
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
