// PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused
// The departure refusal and the line that quiets a pick that waits; `builder_brief.rs`'s header says why both exist.

use std::path::Path;

use l7r_base::builder_pool;
use l7r_queue::builder_queue::light::Lights;
use l7r_queue::builder_queue::policy;
use l7r_queue::sched_escape;

use super::offered;
use crate::builder_tree::Env;

// THE LINE THAT QUIETS A PICK THAT WAITS, for the refusal's end: an unlisted pick's `make queue-add` (the words of its brief's
// command, which has no `ENTRY=`, with `WAITS=` added), a listed one's `waits=` on its line of its feature's `queue.txt`, before
// any `note=` (the rest of the line is the note, so a `waits=` after it quiets nothing); none for a lane repair, which waits on
// nothing.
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
            let dir = l7r_records::features::lookup::feature(
                l7r_records::features::lookup::At::Tree(clone),
                &pick.key,
            )
            .ok()?
            .path;
            Some(format!(
                "{lead} add ` waits=<T<n>,GM,alone>` to line {line} of {dir}/{}, before any ` note=` (a note is the rest of its line)",
                l7r_base::names::QUEUE_FILE
            ))
        }
        policy::Source::Repair(_) => None,
    }
}

// THE DEPARTURE REFUSAL: `tasks` of the feature keyed `key`, in the clone at `clone` whose git common directory is `common`,
// against the policy's pick: the pick's name where it departs and its ground (`SCHED_OK`) passes it, none where it is no departure,
// and the refusal where it departs on no ground (`l7r_queue::sched_escape`): one that names this start and the pick, and, on a brief
// by hand, that no earlier brief passed on (`own` is the runner's brief, whose text its walk makes for each pick afresh). The refusal
// ends on `make prioritize`, the one way to put a task first.
//
// EACH SET OF BUILDERS RANKS ITS OWN WORK: the pick a light task is held to is the first LIGHT work of the ranking, a Rust task's
// the first Rust work (`Lights`, the reader the handout and the walk ask). Otherwise, with the Rust trees full and a light tree
// free, a documents task would be refused for a Rust task ranked above it that no light tree can take.
pub(super) fn departure(
    clone: &Path,
    common: &Path,
    (key, tasks): (&str, &[String]),
    own: bool,
    env: &Env,
) -> Result<Option<String>, String> {
    let ground = env.sched.as_str();
    let holds = |t: &builder_pool::Tree| {
        !t.free() && t.feature == key && tasks.iter().all(|x| t.tasks.contains(x))
    };
    if builder_pool::read(common).iter().any(holds) {
        return Ok(None);
    }
    let r = policy::ranked(clone, "");
    let name = format!("{key} {}", tasks.join(","));
    // the pick is the first piece a brief takes, as `make builder-next` offers it (`offered.rs`)
    let (work, _) = offered::offered(clone, common, &r, env.staged, env.lane_agent);
    // a bundle is asked member by member, so the refusal names the member below the pick
    let lights = Lights::at(clone, common, env.lights);
    let light = lights.takes(key, tasks);
    let Some((pick, me)) = work
        .iter()
        .find(|w| lights.takes(&w.work.key, &w.work.tasks) == light)
        .and_then(|first| policy::departs_from(first, &r, clone, key, tasks))
    else {
        return Ok(None);
    };
    let picked = pick.work.name();
    let first = format!(
        "To put {name} first of all: make prioritize T={} F={key}\n",
        tasks.join(",")
    );
    if sched_escape::check(ground, &name, Some(&picked)) {
        let spent = (!own).then(|| sched_escape::used(common, ground));
        let Some(at) = spent.flatten() else {
            return Ok(Some(picked));
        };
        return Err(format!(
            "builder-brief: refused - SCHED_OK serves one start, and this text passed a brief at {at}: say why {picked} cannot run now, or brief it instead:\n  {}\n{first}",
            pick.work.command
        ));
    }
    // every pick's command is a brief, an unlisted one's too, so the message can say "Brief it instead" of any
    Err(format!(
        "builder-brief: refused - {name} departs from the scheduling policy ({}, FR-011): its pick is {} ({}), and {} ranks below it ({}). Brief it instead:\n  {}\nOr, where the pick cannot be worked yet for a reason the tool cannot see: {}{}\n{first}",
        policy::FILE,
        picked,
        pick.why,
        me.work.name(),
        me.why,
        pick.work.command,
        sched_escape::form(&name, &picked),
        waits_line(clone, &pick.work).unwrap_or_default()
    ))
}
