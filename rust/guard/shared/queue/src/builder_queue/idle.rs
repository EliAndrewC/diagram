// PROCESS: `POOL_TREES_KEPT_BUSY.idle_pick`
// THE IDLE RULE the pool-idle Stop guard asks (451 T313, 461 T82), moved out of `builder_queue.rs` for the file-scale bar by
// 470 T143, which added its form over the Stop's one reading of the logs ([`idle_past_in`]).
// GUARD_EDIT_OK: feature 470 T143 - the idle rule moved to its own module (the file-scale bar), its form over the Stop's reading added

#[allow(
    clippy::wildcard_imports,
    reason = "the rule moved whole from its parent, whose names it reads"
)]
use super::*;

// THE RULE THE STOP GUARD ASKS, whole: in the pool of the clone at `clone` a tree stands free (and on disk), fewer than `builders`
// trees are held (at the count, only work that passes it is asked: [`past_count`]), and a queue of the clone holds a next entry ([`next`]: READY, overlapping nothing in flight, `alone` kept). "No
// handout followed the tree's release" is the state itself: a handout of that entry would make it `in flight`, and one of any
// other raises the held count. A free tree belongs to no feature, so it is judged against every queue the clone holds, in
// directory order. A clone with no pool has no free tree: quiet. A `queue.txt` that cannot be read hides no other: another
// feature may hold a file of that name in another form (a page session's, as features 269 and 280 do), so the walk goes on
// past it, and the first unread one is the verdict only where no queue has an entry to hand out.
#[must_use]
pub fn idle(clone: &Path, builders: usize) -> Verdict {
    idle_past(clone, builders, "")
}

// GUARD_EDIT_OK: feature 461 T82 - the Stop's SCHED_OK escape passes over the work its line names (FR-011's ground)
// [`idle`], passing over each piece of ranked work whose name (`461 T83`) `skip` holds - the reason of a `SCHED_OK:` line, which says
// why the pick cannot be worked yet (FR-011): the next the policy ranks is named in its place.
#[must_use]
pub fn idle_past(clone: &Path, builders: usize, skip: &str) -> Verdict {
    idle_past_in(
        clone,
        builders,
        skip,
        &l7r_lane::lane_wake::Reading::new(common_of(clone)),
    )
}

// GUARD_EDIT_OK: feature 470 T143 - the idle rule's count of the runners' trees over the Stop's one reading
// [`idle_past`] over the pool-idle Stop's reading `read` of the clone's lane and pool logs (470 T143), which its full rule and its
// lane and hold rules share: the runners' trees counted without parsing either log again.
#[must_use]
pub fn idle_past_in(
    clone: &Path,
    builders: usize,
    skip: &str,
    read: &l7r_lane::lane_wake::Reading,
) -> Verdict {
    // GUARD_EDIT_OK: feature 468 T248 - lane-225's fix-up: the refusal a String as the walk's other callers', one copy of served
    idle_walk_in(clone, builders, skip, read, |_| None::<String>).verdict
}

// GUARD_EDIT_OK: feature 470 T160 - the pool-idle Stop walks the ranked work to the first pick the handout serves
// What [`idle_walk_in`] finds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Walk<R> {
    // The verdict over the first pick the walk's question clears - or, where it refuses every one, over the ranking's first.
    pub verdict: Verdict,
    // The picks ranked above the verdict's that were refused, by name with the refusal, best first; empty where every one was.
    pub passed: Vec<(String, R)>,
    // The ranking's first pick's refusal where every pick was refused; none where one was served or none stands.
    pub refused: Option<R>,
    // GUARD_EDIT_OK: feature 477 T344 - the run list's done line, which the pool-idle Stop says once
    // The run list's line where one stands and is done (477 T344, `policy::run::State::done`); none else.
    pub run_done: Option<String>,
}

// [`idle_past_in`] WALKED (470 T160): each piece of the ranked work in turn - the pick [`policy::handout`]
// names of the work from it down - is asked of `refused` (the pool-idle Stop's `handout::refusal`), and the first it clears is the
// verdict's. WHY: the Stop asked the ranking's first alone (470 T157), so where the handout refused it (the memory line, the yield
// to an owed repair) a lower-ranked pick it would serve - a measurement on its share - was never named and the Stop passed with a tree free.
pub fn idle_walk_in<R>(
    clone: &Path,
    builders: usize,
    skip: &str,
    read: &l7r_lane::lane_wake::Reading,
    refused: impl FnMut(&crate::handout::Pick) -> Option<R>,
) -> Walk<R> {
    let lights = l7r_base::builder_pool::lights();
    walk_as(clone, (builders, lights, skip), read, false, refused)
}

// GUARD_EDIT_OK: feature 477 T419 - adding an operation: the lane's runner walks the run list's picks the session's walk passes over
// [`idle_walk_in`] as the lane's runner walks it to brief the run list's next task (477 T416, the lane crate's `dispatch::run`):
// the run list's picks it takes are kept, where every session's walk passes them over ([`policy::run::runners`], 477 T419); and
// at a full builder count it walks on (477 T496), each pick asked of `refused`, whose count lets an owed repair past it.
// GUARD_EDIT_OK: feature 477 T496 - the doc's line on the count
// GUARD_EDIT_OK: feature 497 T07 - the light builders' count beside the Rust one
pub fn runner_walk_in<R>(
    clone: &Path,
    (builders, lights): (usize, usize),
    read: &l7r_lane::lane_wake::Reading,
    refused: impl FnMut(&crate::handout::Pick) -> Option<R>,
) -> Walk<R> {
    walk_as(clone, (builders, lights, ""), read, true, refused)
}

// The walk of [`idle_walk_in`] (the session's, `runner` false) or [`runner_walk_in`] (`runner` true), over the builder count,
// the light one and the `SCHED_OK` ground `skip` of `(builders, lights, skip)`.
fn walk_as<R>(
    clone: &Path,
    (builders, lights, skip): (usize, usize, &str),
    read: &l7r_lane::lane_wake::Reading,
    runner: bool,
    mut refused: impl FnMut(&crate::handout::Pick) -> Option<R>,
) -> Walk<R> {
    // GUARD_EDIT_OK: feature 477 T257 - one memo for the whole walk, so the ranking's reads (its Makefiles) serve the walk's own
    // `known_here` too, read once a Stop where they were read twice
    let _memo = super::memo::Scope::begin();
    let common = common_of(clone);
    let trees = l7r_base::builder_pool::read(&common);
    // GUARD_EDIT_OK: feature 497 T07 - the Rust set and the light set each filled by itself
    // 497 T07: the two sets of builders are asked apart - a Rust tree free (and the count not reached), a light builder's place
    let free = trees
        .iter()
        .find(|t| t.free() && !t.light() && t.tree.is_dir())
        .map(|t| t.tree.as_path());
    // GUARD_EDIT_OK: feature 499 T81 - adding an operation: a new tree's room where a fix's builder holds one outside the count
    // 499 T81: no Rust tree free, a new one is room where a repair's or fix-up's tree stands outside the count ([`fix_room`])
    let rust = free.is_some() || fix_room(read, &trees, builders);
    let light = light::room(&common, &trees, lights);
    if !rust && light.is_none() {
        return quiet();
    }
    // GUARD_EDIT_OK: feature 468 T219 - the lane's runners' own builders are outside the builder count
    // GUARD_EDIT_OK: 477 T323 - counted only where every held tree reaches the count: the runners' repairs read for nothing else
    // GUARD_EDIT_OK: feature 477 T496 - the runner's walk asks the handout of each pick, never quiet at the count first: the handout
    // lets an owed repair past the count (`handout::own`), as `make builder-next`'s walk reads it, so a repair the session's offers
    // pass over as the runner's is the runner's to brief (lane-447's r500-r503, 2026-12-13, said the runner's, its walk quiet)
    // GUARD_EDIT_OK: feature 495 T15 - adding an operation: the session's walk at the count goes on for what passes it
    // 495 T15: the session's walk at the count goes on for the work that passes it alone ([`past_count`])
    let full = rust && !runner && held_at(read, &trees, builders).is_some();
    // GUARD_EDIT_OK: feature 451 T313 - a queue.txt that cannot be read (features 269 and 280 hold a page session's file of that
    // name) no longer hides a readable queue behind it: the first unread one is said only when no queue has an entry to hand out
    // and an open performance task's entry of any queue is named before another queue's first pick (FR-013, "in any active feature")
    // GUARD_EDIT_OK: feature 451 T313's round-3 ruling - an open performance task no queue line names is named first, with its
    // make queue-add command, by the one walk builder-done and builder-next share ([`unlisted`]; the pick since 461 T82 the policy's)
    // GUARD_EDIT_OK: feature 461 T82 - the pick is the scheduling policy's (FR-011), its one reader asked only past the cheap exits
    // above (72-79 ms on the live clone, a debug test build at load 34, 2026-11-28); LANE_REPAIR_FIRST retired with it (T81 D6)
    // 470 T148: the ranking over the Stop's one reading of the logs (the SCHED_OK it remembered, 470 T145, deleted by 490 T66)
    // GUARD_EDIT_OK: 477 T335 - the ranking kept at the last Stop served where no input it reads has changed
    let r = policy::kept::ranked(clone, read);
    let work = unpassed(&r.work, skip);
    // GUARD_EDIT_OK: feature 477 T419 - the run list's picks the lane's runner takes passed over in the session's walk
    let work = if runner {
        work
    } else {
        policy::run::runners(read, r.run.as_ref(), work).0
    };
    // 497 T07: only the work of a set with a place, so a full Rust set never holds a light task back, nor a full light set a Rust one; a
    // light task's repair is asked past the light count too, as a Rust one is past its own
    let lights = light::Lights::at(clone, &common, lights);
    let work = if full {
        past_count(work, &lights, &common)
    } else {
        work
    };
    let work = placed(work, &lights, (rust, light.is_some()));
    // GUARD_EDIT_OK: feature 451 T481 - the entry's fix flag, as make queue and make builder-next say it, so the block never names a
    // command make builder-brief refuses without saying so
    let known = policy::unpromoted::known_here(clone); // 477 T155: a target handed in is no new mechanism
                                                       // GUARD_EDIT_OK: feature 470 T160 - each pick asked in turn, the first the handout serves named, those above it said passed
                                                       // GUARD_EDIT_OK: feature 470 T164 - the walk itself is served's, which make builder-next asks too
    let Some(s) = served(&work, &mut refused) else {
        // GUARD_EDIT_OK: feature 497 T09 - with no Rust tree open and no light task to hand out, quiet as at the count before the light
        // set: an unreadable queue or a run list done is said where a Rust tree is free
        if !rust || full {
            return quiet();
        }
        let verdict = r
            .unread
            .into_iter()
            .next()
            .map_or(Verdict::Quiet, Verdict::Unread);
        // GUARD_EDIT_OK: feature 477 T344 - a run list done leaves nothing to hand out: its line said in place of a pick
        let run_done = r.run.as_ref().and_then(policy::run::State::done);
        return Walk {
            verdict,
            run_done,
            ..quiet()
        };
    };
    let (_, named) = asked(&s.above, s.pick);
    let tree = if lights.pick(&named) {
        light_tree(light, &common, &trees)
    } else {
        free.unwrap_or(Path::new("")).to_path_buf()
    };
    let i = idle_at(&r, &work[s.at..], s.above, s.pick, tree, &known, builders);
    Walk {
        verdict: Verdict::Idle(i),
        passed: s.passed,
        refused: s.refused,
        run_done: None,
    }
}

// GUARD_EDIT_OK: feature 470 T160 - the quiet exits said as a walk's verdict; lane-437 fix-up r483: out of the generic walk, whose
// closure each caller's instantiation owned, so the runner's walk left it unreached
// The walk's quiet verdict: nothing to hand out, nothing passed or refused.
fn quiet<R>() -> Walk<R> {
    Walk {
        verdict: Verdict::Quiet,
        passed: Vec::new(),
        refused: None,
        run_done: None,
    }
}

// GUARD_EDIT_OK: feature 495 T15 - adding an operation: at the builder count the session is named what its handout serves past it
// The ranked `work` the session is named at a full builder count (495 T15): a Rust pick only where its handout passes the
// count as `handout::passes` rules - an owed repair (each the ranking holds is one, never its task's ordinary entry), or the task
// building its feature's open tooling fix - and each light one, whose count is its own. Filtered here, not left to the walk's question, so the next picks named after it
// (`Idle::next`) hold none the handout refuses. WHY: the walk was quiet at the count, so while a tree stood free the watchdog woke
// no session for a repair `make builder-next` named and `make builder-tree` served.
// PROCESS: `POOL_TREES_KEPT_BUSY.no_handout_passes`
fn past_count<'a>(
    mut work: Vec<&'a policy::Ranked>,
    lights: &light::Lights,
    common: &Path,
) -> Vec<&'a policy::Ranked> {
    let mut fixes = repairs::Aside::new(common);
    work.retain(|w| {
        let pick = as_pick(&w.work);
        pick.repair || lights.pick(&pick) || fixes.builds_fix(&pick.key, &pick.tasks)
    });
    work
}

// GUARD_EDIT_OK: 494 fix-up r657 - the two sets' places out of the generic walk, whose closures the coverage run read as unreached
// The ranked `work` of a set with a place, a Rust tree `free` or a `light` one; a light task's repair whatever the light count.
fn placed<'a>(
    work: Vec<&'a policy::Ranked>,
    lights: &light::Lights,
    (free, light): (bool, bool),
) -> Vec<&'a policy::Ranked> {
    let has_place = |w: &&policy::Ranked| {
        let pick = as_pick(&w.work);
        if lights.pick(&pick) {
            light || pick.repair
        } else {
            free
        }
    };
    work.into_iter().filter(has_place).collect()
}

// The tree a light pick is named at: the `light` set's own place, else, for a repair past the light count, the next to be made.
fn light_tree(
    light: Option<PathBuf>,
    common: &Path,
    trees: &[l7r_base::builder_pool::Tree],
) -> PathBuf {
    light.unwrap_or_else(|| light::fresh(&l7r_base::layout::Layout::from_common(common), trees))
}

// GUARD_EDIT_OK: 477 fix-up r453 - the pass-over filter out of the generic walk, whose closures the coverage run read as unreached
// The ranked `work` less each piece whose name the `SCHED_OK` reason `skip` names ([`named`]).
fn unpassed<'a>(work: &'a [policy::Ranked], skip: &str) -> Vec<&'a policy::Ranked> {
    work.iter()
        .filter(|w| !named(skip, &w.work.name()))
        .collect()
}

// GUARD_EDIT_OK: feature 499 T81 - adding an operation: the pool's room for a fix's tree beyond the builders' own
// THE POOL MAKES A TREE FOR EACH FIX BEYOND THE BUILDERS' OWN (499 T81; 2026-12-21 ~05:50Z a correctness repair in b3 left 5 of 6
// builders running and no pool tree free, so the walk was quiet): where the Rust trees of `trees` are fewer than `builders` and one
// for each repair's or fix-up's tree outside the count ([`repairs::runner_held_in`] over `read`), a new tree is room - the take
// makes it, its cap passing over those trees as well (`builder_tree.rs`'s `over_cap`). No such tree, no room: a pool short of the
// count makes no tree here, as before. 501 T09: a tree held idle (`handout::idle`) is such a tree too, no builder in it.
// GUARD_EDIT_OK: feature 501 T09 - adding an operation: a held-idle tree makes room for a new one, as a fix's does
#[must_use]
pub fn fix_room(
    read: &l7r_lane::lane_wake::Reading,
    trees: &[l7r_base::builder_pool::Tree],
    builders: usize,
) -> bool {
    let rust: Vec<_> = trees.iter().filter(|t| !t.light()).cloned().collect();
    // the repairs, the Stop's slowest read (477 T323), asked only where the trees held could make room
    let held = rust.iter().filter(|t| !t.free()).count();
    if held == 0 || rust.len() >= builders + held {
        return false;
    }
    let theirs = repairs::runner_held_in(read, &rust);
    let outside = theirs.len() + held_idle(read, &rust, &theirs);
    outside > 0 && rust.len() < builders + outside
}

// GUARD_EDIT_OK: 477 T323 - the count of the builders' trees asked only where it can be reached
// The builders' trees of `trees` held - the lane's runners' own left out (468 T219, [`repairs::runner_held_in`] over the reading
// `read`) - where they reach `builders`; none under it. The runners' trees are counted only where every held tree reaches it
// (477 T323): under it no leaving-out reaches it, and their repairs, the Stop's slowest read, are never asked.
// GUARD_EDIT_OK: feature 477 T698 - the held-idle trees left out too, as the handout's count leaves them (`handout::idle`)
// The held-idle trees (477 T698: a recorded wait, no live builder) are left out likewise, read only where the count is reached.
#[must_use]
pub fn held_at(
    read: &l7r_lane::lane_wake::Reading,
    trees: &[l7r_base::builder_pool::Tree],
    builders: usize,
) -> Option<usize> {
    // 497 T07: the light builders' trees are no place of the Rust count's
    let trees: Vec<_> = trees.iter().filter(|t| !t.light()).cloned().collect();
    let trees = trees.as_slice();
    let held = trees.iter().filter(|t| !t.free()).count();
    if held < builders {
        return None;
    }
    let theirs = repairs::runner_held_in(read, trees);
    let held = held - theirs.len();
    if held < builders {
        return None;
    }
    let idle = held_idle(read, trees, &theirs);
    Some(held - idle).filter(|h| *h >= builders)
}

// How many of `trees` are held idle (`handout::idle`), the repairs' and fix-ups' own `theirs` left out: each tree is passed over once.
fn held_idle(
    read: &l7r_lane::lane_wake::Reading,
    trees: &[l7r_base::builder_pool::Tree],
    theirs: &[&l7r_base::builder_pool::Tree],
) -> usize {
    crate::handout::idle::held_idle_in(read.common(), Path::new("/proc"), trees)
        .into_iter()
        .filter(|(t, _)| !theirs.contains(t))
        .count()
}

// GUARD_EDIT_OK: feature 470 T164 - the walk to the first pick the handout serves, shared by the pool-idle Stop and make builder-next
// What [`served`] finds: the pick and the unlisted work above it (as [`policy::handout`] made them of the work from index `at`
// down), the picks ranked above it that were refused, by name with the refusal, best first; and where every pick was refused, the
// ranking's first with its refusal (`passed` then empty).
pub struct Served<'a, R> {
    pub at: usize,
    pub above: Vec<&'a policy::Ranked>,
    pub pick: &'a policy::Ranked,
    pub passed: Vec<(String, R)>,
    pub refused: Option<R>,
}

// THE WALK TO THE FIRST PICK THE HANDOUT SERVES (470 T160; moved out of [`idle_walk_in`] by 470 T164, so `make builder-next` and
// the lane's wake offer walk as the pool-idle Stop does): each piece of `work` (a ranking, best first, less what a `SCHED_OK`
// passed over) in turn, its pick and the rest as [`policy::handout`] splits them of the work from it down, asked of `refused` as the
// handout reads it ([`asked`]); the first it clears is the pick. None where `work` is empty.
// GUARD_EDIT_OK: feature 468 T248 - lane-225's fix-up: the question a dyn, so a caller's closure makes no copy of the walk of its own
pub fn served<'a, R>(
    work: &[&'a policy::Ranked],
    refused: &mut dyn FnMut(&crate::handout::Pick) -> Option<R>,
) -> Option<Served<'a, R>> {
    let mut passed: Vec<(String, R)> = Vec::new();
    let mut first = None;
    // GUARD_EDIT_OK: feature 461 T82 - the split the gate's commands share (policy::handout): listed work an unlisted task above it
    // outranks by class or form is never named, since its brief is a departure the brief refuses
    // GUARD_EDIT_OK: feature 461 T178 - an unlisted pick heads the unlisted list with its brief command, the rest after it
    let picks = (0..work.len()).filter_map(|k| {
        let (above, pick) = policy::handout(&work[k..]);
        Some((k, above, pick?))
    });
    for (at, above, pick) in picks {
        let (name, asked) = asked(&above, pick);
        let Some(why) = refused(&asked) else {
            return Some(Served {
                at,
                above,
                pick,
                passed,
                refused: None,
            });
        };
        first.get_or_insert((at, above, pick));
        passed.push((name, why));
    }
    let (at, above, pick) = first?;
    Some(Served {
        at,
        above,
        pick,
        refused: passed.into_iter().next().map(|(_, why)| why),
        passed: Vec::new(),
    })
}

// GUARD_EDIT_OK: feature 470 T157 - the named pick as the handout reads it (its feature, tasks, kind and source)
// The pick a handout path names of `pick` and the unlisted work `above` it - the pick where it is unlisted, else the first above
// it, else the pick - by name and as the handout reads it.
fn asked(above: &[&policy::Ranked], pick: &policy::Ranked) -> (String, crate::handout::Pick) {
    let unlisted = Some(pick).filter(|w| matches!(w.work.source, policy::Source::Unlisted(_)));
    let named = &unlisted
        .or_else(|| above.first().copied())
        .unwrap_or(pick)
        .work;
    (named.name(), as_pick(named))
}

// A piece of work as the handout reads it.
fn as_pick(work: &policy::Work) -> crate::handout::Pick {
    crate::handout::Pick {
        repair: matches!(work.source, policy::Source::Repair(_)),
        key: work.key.clone(),
        tasks: work.tasks.clone(),
    }
}

// GUARD_EDIT_OK: feature 477 T539 - adding an operation, an unlisted pick's kind read off its command
// The kind an unlisted pick's `command` names: the word after its last `KIND=` (461 T237: a measurement's `MEASURES=` after it), or
// `tick` for a tick-only task's `make tick`, which names none (477 T539) - never the command's first word.
#[must_use]
pub fn kind_of(command: &str) -> String {
    let Some((_, kind)) = command.rsplit_once("KIND=") else {
        return "tick".to_owned();
    };
    kind.split_whitespace()
        .next()
        .unwrap_or_default()
        .to_owned()
}

// The idle verdict over `pick` and the unlisted work `above` (as [`policy::handout`] made them of `work`, the ranking `r`'s less
// what a `SCHED_OK` passed over, from the piece asked down): its command and flag (`known` the Makefile's targets), beside the
// `tree` it would take.
// GUARD_EDIT_OK: feature 470 T164 - the name of the pick the Stop names is the walk's (served)
fn idle_at(
    r: &policy::Ranking,
    work: &[&policy::Ranked],
    above: Vec<&policy::Ranked>,
    pick: &policy::Ranked,
    tree: PathBuf,
    // GUARD_EDIT_OK: feature 470 T160 - the Makefile's targets read once over the walk
    known: &std::collections::BTreeSet<String>,
    builders: usize,
) -> Idle {
    // GUARD_EDIT_OK: feature 470 T160 - the pick and the unlisted work above it made by the walk's policy::handout
    // GUARD_EDIT_OK: feature 470 T164 - the named pick as the handout reads it is asked's, the walk's own
    let (_, asked) = asked(&above, pick);
    let unlisted_pick = Some(pick).filter(|w| matches!(w.work.source, policy::Source::Unlisted(_)));
    let unlisted: Vec<Unlisted> = unlisted_pick
        .into_iter()
        .chain(above)
        .map(|w| Unlisted {
            tasks: w.work.name(),
            // GUARD_EDIT_OK: feature 477 T539 - the kind read by kind_of, a tick-only task's `tick`
            kind: kind_of(&w.work.command),
            command: w.work.command.clone(),
        })
        .collect();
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
                flag.map(|(b, i)| gm::at_stop(b, i, known, &pick.work.command))
                    .unwrap_or_default(),
            )
        }
    };
    // GUARD_EDIT_OK: feature 470 T164 - the named pick as the handout reads it, asked's
    Idle {
        pick: asked,
        tree,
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
        passed: Vec::new(),
        owed: Vec::new(),
    }
    // GUARD_EDIT_OK: feature 470 T164 - the idle verdict alone, its name the walk's
}
