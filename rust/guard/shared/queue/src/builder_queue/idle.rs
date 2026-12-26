// PROCESS: `POOL_TREES_KEPT_BUSY.idle_pick`
// THE IDLE RULE the pool-idle Stop guard asks, whole or over the Stop's one reading of the logs ([`idle_past_in`]).

#[allow(
    clippy::wildcard_imports,
    reason = "the rule moved whole from its parent, whose names it reads"
)]
use super::*;

// THE RULE THE STOP GUARD ASKS, whole: in the pool of the clone at `clone` there is room for a builder - a tree free and on disk, a new
// one the pool would make ([`fix_room`]), or a light builder's place - and the ranked work holds a piece to hand out there. At
// `builders` trees held, only the work that passes the count is asked ([`past_count`]). Nothing records
// whether a handout followed a tree's release, since the state shows it: an entry handed out reads `in flight`, and any other handout
// raises the held count. A free tree belongs to no feature, so it is judged against every queue the clone holds. A clone with no pool
// has no free tree. A `queue.txt` that cannot be read hides no other: a feature may hold a file of that name in another form, so the
// walk goes on past it, and the first unread one is the verdict only where no work is left to hand out.
#[must_use]
pub fn idle(clone: &Path, builders: usize) -> Verdict {
    idle_past(clone, builders, "")
}

// [`idle`], passing over each piece of ranked work whose name (`461 T83`) `skip` holds - the reason of a `SCHED_OK:` line, which says
// why the pick cannot be worked yet: the next the policy ranks is named in its place.
#[must_use]
pub fn idle_past(clone: &Path, builders: usize, skip: &str) -> Verdict {
    idle_past_in(
        clone,
        builders,
        skip,
        &l7r_lane::lane_wake::Reading::new(common_of(clone)),
    )
}

// [`idle_past`] over the pool-idle Stop's reading `read` of the clone's lane and pool logs, which its full rule and its lane and hold
// rules share: the runners' trees counted without parsing either log again.
#[must_use]
pub fn idle_past_in(
    clone: &Path,
    builders: usize,
    skip: &str,
    read: &l7r_lane::lane_wake::Reading,
) -> Verdict {
    idle_walk_in(clone, builders, skip, read, |_| None::<String>).verdict
}

// What [`idle_walk_in`] finds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Walk<R> {
    // The verdict over the first pick the walk's question clears - or, where it refuses every one, over the ranking's first.
    pub verdict: Verdict,
    // The picks ranked above the verdict's that were refused, by name with the refusal, best first; empty where every one was.
    pub passed: Vec<(String, R)>,
    // The ranking's first pick's refusal where every pick was refused; none where one was served or none stands.
    pub refused: Option<R>,
    // The run list's line where one stands and is done (`policy::run::State::done`), which the pool-idle Stop says once; none else.
    pub run_done: Option<String>,
}

// [`idle_past_in`] WALKED: each piece of the ranked work in turn - the pick [`policy::handout`] names of the work from it down - is
// asked of `refused` (the pool-idle Stop's `handout::refusal`), and the first it clears is the verdict's. WHY NOT THE FIRST ALONE:
// where the handout refuses it (the memory line, the yield to an owed repair), a lower-ranked pick it would serve - a measurement on
// its share - would never be named, and the Stop would pass with a tree free.
pub fn idle_walk_in<R>(
    clone: &Path,
    builders: usize,
    skip: &str,
    read: &l7r_lane::lane_wake::Reading,
    refused: impl FnMut(&crate::handout::Pick) -> Option<R>,
) -> Walk<R> {
    let lights = l7r_lane::tiers::lights_at(clone);
    walk_as(clone, (builders, lights, skip), read, false, refused)
}

// [`idle_walk_in`] as the lane's runner walks it to brief the run list's next task (the lane crate's `dispatch::run`): the run list's
// picks it takes are kept, where every session's walk passes them over ([`policy::run::runners`]); and at a full builder count it
// walks on, each pick asked of `refused`, whose count lets an owed repair past it.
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
    // one memo for the whole walk, so the ranking's reads (its Makefiles) serve the walk's own `known_here` too
    let _memo = super::memo::Scope::begin();
    let common = common_of(clone);
    let trees = l7r_text::builder_pool::read(&common);
    // the two sets of builders are asked apart - a Rust tree free (and the count not reached), a light builder's place
    let free = trees
        .iter()
        .find(|t| t.free() && !t.light() && t.tree.is_dir())
        .map(|t| t.tree.as_path());
    // no Rust tree free, a new one is room below the count, or where a held tree stands outside it ([`fix_room`])
    let rust = free.is_some() || fix_room(read, &trees, builders);
    let light = light::room(&common, &trees, lights);
    if !rust && light.is_none() {
        return quiet();
    }
    // the runner's walk does not stop at a full count: the handout lets an owed repair past it (`handout::own`), and a repair the
    // session's walk leaves to the runner would otherwise be briefed by neither. The session's walk goes on at a full count only for
    // the work that passes it ([`past_count`])
    let full = rust && !runner && held_at(read, &trees, builders).is_some();
    // the pick is the scheduling policy's, its one reader asked only past the cheap exits above, over the Stop's one reading of the
    // logs; the ranking kept at the last Stop is served where no input it reads has changed
    let r = policy::kept::ranked(clone, read);
    let work = unpassed(&r.work, skip);
    // the run list's picks the lane's runner takes are passed over in the session's walk
    let work = if runner {
        work
    } else {
        policy::run::runners(read, r.run.as_ref(), work).0
    };
    // only the work of a set with a place, so a full Rust set never holds a light task back, nor a full light set a Rust one; a light
    // task's repair is asked past the light count too, as a Rust one is past its own
    let lights = light::Lights::at(clone, &common, lights);
    let work = if full {
        past_count(work, &lights, &common)
    } else {
        work
    };
    let work = placed(work, &lights, (rust, light.is_some()));
    let known = policy::unpromoted::known_here(clone); // a make target already handed in is no new mechanism
    let Some(s) = served(&work, &mut refused) else {
        // with no Rust tree open and no light task to hand out, quiet: an unreadable queue or a run list done is said only where a
        // Rust tree is free and the builder count not reached
        if !rust || full {
            return quiet();
        }
        let verdict = r
            .unread
            .into_iter()
            .next()
            .map_or(Verdict::Quiet, Verdict::Unread);
        // a run list done leaves nothing to hand out: its line is said in place of a pick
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

// The walk's quiet verdict: nothing to hand out, nothing passed or refused. Out of the generic walk, since a closure there is compiled
// for each caller and the coverage run reads as unreached the copy a caller never enters.
fn quiet<R>() -> Walk<R> {
    Walk {
        verdict: Verdict::Quiet,
        passed: Vec::new(),
        refused: None,
        run_done: None,
    }
}

// The ranked `work` the session is named at a full builder count: a Rust pick only where its handout passes the count as
// `handout::passes` rules - an owed repair (every repair in the ranking is owed), or the task building its feature's open
// tooling fix - and each light one, whose count is its own. Filtered here, not left to the walk's question, so the next picks named
// after it (`Idle::next`) hold none the handout refuses. WHY THE WALK GOES ON AT A FULL COUNT: with a tree free, a repair that `make
// builder-next` names and `make builder-tree` serves would wake no session.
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

// The ranked `work` of a set with a place, a Rust tree `free` or a `light` one; a light task's repair whatever the light count. Out of
// the generic walk for the coverage run, as [`quiet`] is.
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
    trees: &[l7r_text::builder_pool::Tree],
) -> PathBuf {
    light.unwrap_or_else(|| light::fresh(&l7r_text::layout::Layout::from_common(common), trees))
}

// The ranked `work` less each piece whose name the `SCHED_OK` reason `skip` names ([`named`]). Out of the generic walk for the
// coverage run, as [`quiet`] is.
fn unpassed<'a>(work: &'a [policy::Ranked], skip: &str) -> Vec<&'a policy::Ranked> {
    work.iter()
        .filter(|w| !named(skip, &w.work.name()))
        .collect()
}

// ROOM FOR A NEW TREE. A pool with fewer Rust trees than the builder count has room, whoever holds them: the take makes the tree. Read as
// no room, a raised count is filled only as a builder hands in, with nothing said (S1815: two places of twelve stood empty four minutes).
//
// THE POOL MAKES A TREE FOR EACH FIX BEYOND THE BUILDERS' OWN too: without it a repair's builder holding a pool tree leaves the pool one
// builder short of its count with no tree free, and the walk quiet. Where the Rust trees of `trees` are fewer than `builders` plus
// one for each tree outside the count - a repair's or fix-up's ([`repairs::runner_held_in`] over `read`), or one held idle with no
// builder in it (`handout::idle`) - a new tree is room: the take makes it, its cap passing over those trees as well
// (`builder_tree.rs`'s `over_cap`). A pool that never made a Rust tree has no room: no builder of its clone is the pool's.
#[must_use]
pub fn fix_room(
    read: &l7r_lane::lane_wake::Reading,
    trees: &[l7r_text::builder_pool::Tree],
    builders: usize,
) -> bool {
    let rust: Vec<_> = trees.iter().filter(|t| !t.light()).cloned().collect();
    if !rust.is_empty() && rust.len() < builders {
        return true;
    }
    // the repairs, the Stop's slowest read, asked only where the trees held could make room
    let held = rust.iter().filter(|t| !t.free()).count();
    if held == 0 || rust.len() >= builders + held {
        return false;
    }
    let theirs = repairs::runner_held_in(read, &rust);
    let outside = theirs.len() + held_idle(read, &rust, &theirs);
    outside > 0 && rust.len() < builders + outside
}

// The builders' trees of `trees` held where they reach `builders`, none under it: the lane's runners' own are left out
// ([`repairs::runner_held_in`] over the reading `read`), and so are the held-idle ones (a recorded wait, no live builder), as the
// handout's count leaves them (`handout::idle`). Each of the two is read only where the trees not yet left out reach the count: under
// it no leaving-out could, and the runners' repairs are the Stop's slowest read.
#[must_use]
pub fn held_at(
    read: &l7r_lane::lane_wake::Reading,
    trees: &[l7r_text::builder_pool::Tree],
    builders: usize,
) -> Option<usize> {
    // the light builders' trees are no place of the Rust count's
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

// How many of the builders' trees of `trees` are at work: the held ones that [`held_at`] counts, their number whatever the count is.
#[must_use]
pub fn at_work(
    read: &l7r_lane::lane_wake::Reading,
    trees: &[l7r_text::builder_pool::Tree],
) -> usize {
    held_at(read, trees, 0).unwrap_or(0)
}

// How many of `trees` are held idle (`handout::idle`), the repairs' and fix-ups' own `theirs` left out: each tree is passed over once.
fn held_idle(
    read: &l7r_lane::lane_wake::Reading,
    trees: &[l7r_text::builder_pool::Tree],
    theirs: &[&l7r_text::builder_pool::Tree],
) -> usize {
    crate::handout::idle::held_idle_in(read.common(), Path::new(crate::handout::idle::PROC), trees)
        .into_iter()
        .filter(|(t, _)| !theirs.contains(t))
        .count()
}

// What [`served`] finds: the pick and the unlisted work ranked `above` every listed piece (as [`policy::handout`] made them
// of the work from index `at` down), the picks ranked above it that were refused, by name with the refusal, best first; and where
// every pick was refused, the ranking's first with its refusal (`passed` then empty).
pub struct Served<'a, R> {
    pub at: usize,
    pub above: Vec<&'a policy::Ranked>,
    pub pick: &'a policy::Ranked,
    pub passed: Vec<(String, R)>,
    pub refused: Option<R>,
}

// THE WALK TO THE FIRST PICK THE HANDOUT SERVES, which the pool-idle Stop, `make builder-next` and the lane's wake offer all take: each
// piece of `work` (a ranking, best first, less what a `SCHED_OK` passed over) in turn, its pick and the rest as [`policy::handout`]
// splits them of the work from it down, asked of `refused` as the handout reads it ([`asked`]); the first it clears is the pick. None
// where `work` is empty. The question is a `dyn`, so a caller's closure makes no copy of the walk of its own.
pub fn served<'a, R>(
    work: &[&'a policy::Ranked],
    refused: &mut dyn FnMut(&crate::handout::Pick) -> Option<R>,
) -> Option<Served<'a, R>> {
    let mut passed: Vec<(String, R)> = Vec::new();
    let mut first = None;
    // the split the gate's commands share (policy::handout): listed work an unlisted task above it outranks by class or form is never
    // named, since its brief is a departure the brief refuses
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

// The pick a handout path names of `pick` and the unlisted work `above` every listed piece - the pick where it is unlisted, else the
// first of those, else the pick - by name and as the handout reads it.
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

// The kind an unlisted pick's `command` names: the word after its last `KIND=` (a measurement's `MEASURES=` may follow it), or `tick`
// for a tick-only task's `make tick`, which names none - never the command's first word.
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

// The idle verdict over `pick` and the unlisted work `above` every listed piece (as [`policy::handout`] made them of `work`, the
// ranking `r`'s less what a `SCHED_OK` passed over, from the piece asked down): its command and flag (`known` the Makefile's
// targets), beside the `tree` it would take.
fn idle_at(
    r: &policy::Ranking,
    work: &[&policy::Ranked],
    above: Vec<&policy::Ranked>,
    pick: &policy::Ranked,
    tree: PathBuf,
    known: &std::collections::BTreeSet<String>,
    builders: usize,
) -> Idle {
    let (_, asked) = asked(&above, pick);
    let unlisted_pick = Some(pick).filter(|w| matches!(w.work.source, policy::Source::Unlisted(_)));
    let unlisted: Vec<Unlisted> = unlisted_pick
        .into_iter()
        .chain(above)
        .map(|w| Unlisted {
            tasks: w.work.name(),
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
    Idle {
        pick: asked,
        tree,
        tasks,
        command,
        flag,
        why: pick.short.clone(),
        unlisted,
        next: work
            .iter()
            .skip(1)
            .take(builders)
            .map(|w| w.work.name())
            .collect(),
        passed: Vec::new(),
        owed: Vec::new(),
    }
}
