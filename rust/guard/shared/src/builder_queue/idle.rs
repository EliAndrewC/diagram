//! THE IDLE RULE the pool-idle Stop guard asks (451 T313, 461 T82), moved out of `builder_queue.rs` for the file-scale bar by
//! 470 T143, which added its form over the Stop's one reading of the logs ([`idle_past_in`]).
// GUARD_EDIT_OK: feature 470 T143 - the idle rule moved to its own module (the file-scale bar), its form over the Stop's reading added

#[allow(
    clippy::wildcard_imports,
    reason = "the rule moved whole from its parent, whose names it reads"
)]
use super::*;

/// THE RULE THE STOP GUARD ASKS, whole: in the pool of the clone at `clone` a tree stands free (and on disk), fewer than `builders`
/// trees are held, and a queue of the clone holds a next entry ([`next`]: READY, overlapping nothing in flight, `alone` kept). "No
/// handout followed the tree's release" is the state itself: a handout of that entry would make it `in flight`, and one of any
/// other raises the held count. A free tree belongs to no feature, so it is judged against every queue the clone holds, in
/// directory order. A clone with no pool has no free tree: quiet. A `queue.txt` that cannot be read hides no other: another
/// feature may hold a file of that name in another form (a page session's, as features 269 and 280 do), so the walk goes on
/// past it, and the first unread one is the verdict only where no queue has an entry to hand out.
#[must_use]
pub fn idle(clone: &Path, builders: usize) -> Verdict {
    idle_past(clone, builders, "")
}

// GUARD_EDIT_OK: feature 461 T82 - the Stop's SCHED_OK escape passes over the work its line names (FR-011's ground)
/// [`idle`], passing over each piece of ranked work whose name (`461 T83`) `skip` holds - the reason of a `SCHED_OK:` line, which says
/// why the pick cannot be worked yet (FR-011): the next the policy ranks is named in its place.
#[must_use]
pub fn idle_past(clone: &Path, builders: usize, skip: &str) -> Verdict {
    idle_past_in(
        clone,
        builders,
        skip,
        &crate::lane_wake::Reading::new(common_of(clone)),
    )
}

// GUARD_EDIT_OK: feature 470 T143 - the idle rule's count of the runners' trees over the Stop's one reading
/// [`idle_past`] over the pool-idle Stop's reading `read` of the clone's lane and pool logs (470 T143), which its full rule and its
/// lane and hold rules share: the runners' trees counted without parsing either log again.
#[must_use]
pub fn idle_past_in(
    clone: &Path,
    builders: usize,
    skip: &str,
    read: &crate::lane_wake::Reading,
) -> Verdict {
    let common = common_of(clone);
    let trees = crate::builder_pool::read(&common);
    // GUARD_EDIT_OK: feature 468 T219 - the lane's runners' own builders are outside the builder count
    let outside = repairs::runner_held_in(read, &trees).len();
    let held = trees.iter().filter(|t| !t.free()).count() - outside;
    let Some(free) = trees.iter().find(|t| t.free() && t.tree.is_dir()) else {
        return Verdict::Quiet;
    };
    if held >= builders {
        return Verdict::Quiet;
    }
    // GUARD_EDIT_OK: feature 451 T313 - a queue.txt that cannot be read (features 269 and 280 hold a page session's file of that
    // name) no longer hides a readable queue behind it: the first unread one is said only when no queue has an entry to hand out
    // and an open performance task's entry of any queue is named before another queue's first pick (FR-013, "in any active feature")
    // GUARD_EDIT_OK: feature 451 T313's round-3 ruling - an open performance task no queue line names is named first, with its
    // make queue-add command, by the one walk builder-done and builder-next share ([`unlisted`]; the pick since 461 T82 the policy's)
    // GUARD_EDIT_OK: feature 461 T82 - the pick is the scheduling policy's (FR-011), its one reader asked only past the cheap exits
    // above (72-79 ms on the live clone, a debug test build at load 34, 2026-11-28); LANE_REPAIR_FIRST retired with it (T81 D6)
    // 470 T148: the ranking over the Stop's one reading of the logs
    let r = policy::ranked_in(clone, "", read);
    // GUARD_EDIT_OK: feature 470 T151 - a SCHED_OK passes over the picks it names at this Stop alone, writing no hold (468 T163's
    // remembered SCHED_OK retired: it stood as a hold for the GM's go)
    let said = |n: String| named(skip, &n);
    let passed = |w: &&policy::Ranked| said(w.work.name());
    let work: Vec<&policy::Ranked> = r.work.iter().filter(|w| !passed(w)).collect();
    // GUARD_EDIT_OK: feature 461 T82 - the split the gate's commands share (policy::handout): listed work an unlisted task above it
    // outranks by class or form is never named, since its brief is a departure the brief refuses
    // GUARD_EDIT_OK: feature 461 T178 - an unlisted pick heads the unlisted list with its brief command, the rest after it
    let (above, pick) = policy::handout(&work);
    // GUARD_EDIT_OK: feature 461 T225 - the pick is owned (a bundle is made, not found)
    let unlisted_pick = pick
        .as_ref()
        .filter(|w| matches!(w.work.source, policy::Source::Unlisted(_)));
    // GUARD_EDIT_OK: feature 470 T157 - the pick the Stop names, as `held` names it: the first unlisted task, else the entry or repair
    let named_pick = unlisted_pick.or_else(|| above.first().copied()).cloned();
    let unlisted: Vec<Unlisted> = unlisted_pick
        .into_iter()
        .chain(above)
        .map(|w| Unlisted {
            tasks: w.work.name(),
            kind: w
                .work
                .command
                .rsplit("KIND=")
                .next()
                // GUARD_EDIT_OK: feature 461 T237 - the kind is the word after KIND=, a measurement's MEASURES= after it
                .and_then(|k| k.split_whitespace().next())
                .unwrap_or_default()
                .to_owned(),
            command: w.work.command.clone(),
        })
        .collect();
    let Some(pick) = pick else {
        return r
            .unread
            .into_iter()
            .next()
            .map_or(Verdict::Quiet, Verdict::Unread);
    };
    // GUARD_EDIT_OK: feature 451 T481 - the entry's fix flag, as make queue and make builder-next say it, so the block never names a
    // command make builder-brief refuses without saying so
    let known = crate::builder_brief::targets(
        &std::fs::read_to_string(clone.join("Makefile")).unwrap_or_default(),
    );
    let (tasks, command, flag) = match &pick.work.source {
        policy::Source::Unlisted(_) => (String::new(), String::new(), String::new()),
        policy::Source::Repair(id) => (
            format!("{} (repair {id}), a FRESH builder", pick.work.name()),
            pick.work.command.clone(),
            String::new(),
        ),
        policy::Source::Entry(line) => {
            let b = r.boards.iter().find(|b| b.key == pick.work.key);
            let flag = b.and_then(|b| Some((b, b.entries.iter().position(|e| e.line == *line)?)));
            (
                pick.work.name(),
                pick.work.command.clone(),
                flag.map(|(b, i)| gm::at_stop(b, i, &known, &pick.work.command))
                    .unwrap_or_default(),
            )
        }
    };
    // GUARD_EDIT_OK: feature 470 T157 - the named pick as the handout reads it (its feature, tasks, kind and source)
    let named = named_pick.unwrap_or_else(|| pick.clone()).work;
    let measurement = named.command.contains("KIND=measurement");
    Verdict::Idle(Idle {
        pick: crate::handout::Pick {
            measurement,
            repair: matches!(named.source, policy::Source::Repair(_)),
            key: named.key,
            tasks: named.tasks,
        },
        tree: free.tree.clone(),
        tasks,
        command,
        flag,
        why: pick.short.clone(),
        unlisted,
        // GUARD_EDIT_OK: feature 468 T130 - the next picks, at most the builder count
        next: work
            .iter()
            .skip(1)
            .take(builders)
            .map(|w| w.work.name())
            .collect(),
    })
}

// GUARD_EDIT_OK: feature 470 T151 - moved here from the retired remember module, the SCHED_OK line's one reader
/// Whether `skip` names `n` whole: `461 T8` passes over no `461 T83`.
fn named(skip: &str, n: &str) -> bool {
    skip.match_indices(n)
        .any(|(i, _)| !skip[i + n.len()..].starts_with(|c: char| c.is_ascii_alphanumeric()))
}
