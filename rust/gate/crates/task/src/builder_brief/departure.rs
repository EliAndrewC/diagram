// PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused
// THE DEPARTURE REFUSAL (461 T82, US6, FR-011) and the line that quiets a pick that waits (461 T201): moved out of
// `builder_brief.rs` at the 1,000-line bar (485 T129); the account of both is that module's header.

use std::path::Path;

use l7r_base::builder_pool;
use l7r_queue::builder_queue::light::Lights;
use l7r_queue::builder_queue::policy;

use super::offered;
use crate::builder_tree::Env;

// THE LINE THAT QUIETS A PICK THAT WAITS (461 T201), for the refusal's end: an unlisted pick's `make queue-add` (its brief's
// command, `ENTRY=` none, with `WAITS=`), a listed one's `waits=` on its line of its feature's `queue.txt`, before any `note=` (the
// rest of the line is the note, so a `waits=` after it quiets nothing: lane-39's review f68); none for a lane repair,
// which waits on nothing.
fn waits_line(clone: &Path, pick: &policy::Work) -> Option<String> {
    let lead = "; where it waits on a task or on the GM, quiet it for every later brief instead:";
    match pick.source {
        policy::Source::Unlisted(_) => {
            let rest = pick.command.strip_prefix("make builder-brief ")?;
            Some(format!(
                "{lead}\n  make queue-add {rest} WAITS=\"<T<n> GM alone>\""
            ))
        }
        policy::Source::Entry(line) => {
            let prefix = format!("{}-", pick.key);
            let dir = std::fs::read_dir(clone.join("specs"))
                .ok()?
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with(&prefix))
                .min()?;
            Some(format!(
                "{lead} add ` waits=<T<n>,GM,alone>` to line {line} of specs/{dir}/{}, before any ` note=` (a note is the rest of its line)",
                l7r_base::names::QUEUE_FILE
            ))
        }
        policy::Source::Repair(_) => None,
    }
}

// THE DEPARTURE REFUSAL (the module's doc; 461 T82): `tasks` of the feature keyed `key`, in the clone at `clone` whose git common
// directory is `common`, against the policy's pick: the pick's name where it departs and `ground` (`SCHED_OK`) passes it, none where
// it is no departure, and the refusal where it departs with no ground of two words or more.
//
// EACH SET OF BUILDERS RANKS ITS OWN WORK (497 T72): the pick a light task is held to is the first LIGHT work of the ranking, a Rust
// task's the first Rust work (`Lights`, the reader the handout and the walk ask), as the walk asks the two sets apart (497 T07). WHY:
// on 2026-12-20 from 08:13Z to 08:59Z, the Rust trees full and light1 free, the runner's brief of 495 T55 (docs, place 282 of the run
// list) was refused about once a minute for a Rust task ranked above it, which no light tree could take.
pub(super) fn departure(
    clone: &Path,
    common: &Path,
    key: &str,
    tasks: &[String],
    ground: &str,
    env: &Env,
) -> Result<Option<String>, String> {
    let holds = |t: &builder_pool::Tree| {
        !t.free() && t.feature == key && tasks.iter().all(|x| t.tasks.contains(x))
    };
    if builder_pool::read(common).iter().any(holds) {
        return Ok(None);
    }
    let r = policy::ranked(clone, "");
    let name = format!("{key} {}", tasks.join(","));
    // 477 T602: the pick is the first piece a brief takes, as `make builder-next` offers it (`offered.rs`)
    let (work, _) = offered::offered(clone, common, &r, env.staged, env.lane_agent);
    // a bundle asked member by member (461 T114): the refusal names the member below the pick
    let lights = Lights::at(clone, common, env.lights);
    let light = lights.takes(key, tasks);
    let Some((pick, me)) = work
        .iter()
        .find(|w| lights.takes(&w.work.key, &w.work.tasks) == light)
        .and_then(|first| policy::departs_from(first, &r, clone, key, tasks))
    else {
        return Ok(None);
    };
    if l7r_base::escape::enough(ground) {
        return Ok(Some(pick.work.name()));
    }
    // an unlisted pick's command is its own brief (461 T178), so every pick is briefed instead
    Err(format!(
        "builder-brief: refused - {name} departs from the scheduling policy ({}, FR-011): its pick is {} ({}), and {} ranks below it ({}). Brief it instead:\n  {}\nOr, where the pick cannot be worked yet for a reason the tool cannot see: SCHED_OK=\"<why, two words or more>\"{}\n",
        policy::FILE,
        pick.work.name(),
        pick.why,
        me.work.name(),
        me.why,
        pick.work.command,
        waits_line(clone, &pick.work).unwrap_or_default()
    ))
}
