// PROCESS: BUILDER_SCHEDULING_POLICY.one_ranking
// THE ONE READER every handout path asks, so no two of them hand out by different orders, and its form over the pool-idle Stop's
// one reading of the logs ([`ranked_in`]).

#[allow(
    clippy::wildcard_imports,
    reason = "the reader moved whole from its parent, whose names it reads"
)]
use super::*;

// The ranking of the clone at `clone`: its record, queues, pool, done refs, lane repairs and unlisted tasks, ranked by the
// policy, `prefer` the caller's feature key (empty for none).
#[must_use]
pub fn ranked(clone: &Path, prefer: &str) -> Ranking {
    ranked_in(
        clone,
        prefer,
        &l7r_lane::lane_wake::Reading::new(super::super::common_of(clone)),
    )
}

// [`ranked`] over `logs`, the pool-idle Stop's one reading of the clone's lane and pool logs, so the ranking does not parse them
// again.
#[must_use]
pub fn ranked_in(clone: &Path, prefer: &str, logs: &l7r_lane::lane_wake::Reading) -> Ranking {
    let _memo = super::super::memo::Scope::begin(); // what one ranking reads is kept for its length
                                                    // the common directory through the layout resolver, so it is right for the coordinator's worktree too
    let common = super::super::common_of(clone);
    let trees = l7r_text::builder_pool::read(&common);
    let held: Vec<Tree> = trees.iter().filter(|t| !t.free()).cloned().collect();
    let (mut boards, mut unread) = (Vec::new(), Vec::new());
    // the logs, the done refs and the ancestry the boards ask, read once a ranking
    let reads = super::super::Reads::over(clone, logs);
    let read = read(clone);
    // the spec files the boards, the record's features and the held trees ask, read in one git call at `staged`
    let queues = super::super::queues(clone);
    reads.preload(&spec_reads::first(
        clone,
        &queues,
        &read.policy,
        &held,
        &reads,
    ));
    for dir in queues {
        match super::super::board_in(clone, &dir, &trees, &reads) {
            Ok(b) => boards.push(b),
            Err(why) => unread.push(why),
        }
    }
    // the caller's feature's directory, which the active walk counts active whether started or not, as `unlisted` does
    let prefer_dir = dir_of(clone, prefer)
        .filter(|_| !prefer.is_empty())
        .and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_default();
    // an open box whose id tasks-done.md holds ticked is settled, owed no tick
    let open_of = |k: &str| -> Vec<String> {
        let dir = dir_of(clone, k);
        dir.as_deref()
            .map(|d| {
                let ticked = l7r_records::features::tasks::ticked_ids(&reads.done(d));
                boxes(d, &reads)
                    .0
                    .into_iter()
                    .map(|(id, _)| id)
                    .filter(|id| !ticked.contains(id))
                    .collect()
            })
            .unwrap_or_default()
    };
    // the tasks handed in with their boxes open, and those a hand-in left open to a filed rest
    let (owed, left) =
        on_main::read_from(clone, reads.fix_ups(), reads.pool(), reads.lane(), &open_of);
    // the open repairs, from the Stop's reading, which built them already for its count of the runners' trees
    let offered = super::super::repairs::offer_in(&held, logs);
    let unqueued = crate::builder_queue::readings::open_unqueued(clone, &common);
    let ground = Ground {
        clone,
        held: &held,
        // a build half's ref keeps its commit for its closing half, which is left to do: it quiets nothing
        uncarried: &reads.refs - &super::half::kept(reads.hand_ins()),
        repairs: offered.ready.clone(),
        unlisted: super::super::unlisted(clone, &common, prefer),
        bugfixes: crate::builder_queue::readings::open_bugfix(clone, &common, &prefer_dir)
            .unwrap_or_default()
            .into_iter()
            .map(|t| format!("{} {}", super::super::key_of(Path::new(&t.feature)), t.id))
            .collect(),
        // a target handed in onto staging or develop is no new mechanism
        known: super::unpromoted::known_here(clone),
        on_main: owed.iter().map(on_main::Owed::name).collect(),
        left: left.into_iter().map(|l| (l.name(), l)).collect(),
        unqueued: unqueued
            .as_ref()
            .map(|v| {
                v.iter()
                    .map(|f| super::super::key_of(Path::new(f)))
                    .collect()
            })
            .unwrap_or_default(),
        // its reading's error is kept, so a feature it would have put forward is never said set down
        unqueued_err: unqueued.err(),
        reads: &reads,
    };
    // and the features the ground puts forward, read in one more call before the gather asks them
    reads.preload(&spec_reads::ground(&ground));
    let (mut work, mut passed) = gather_passed(&read.policy, &ground, &boards);
    // with a run list standing, only its work is offered
    let run = run::confine(&mut work, &ground, &mut passed);
    // an unlisted task whose own brief the sizing refuses is set aside as a READY entry is
    let mut oversized = set_aside(&boards);
    oversized.extend(passed::unlisted_aside(&mut work));
    // the priority's unticked names are kept, so each one left out is said with its reason
    let first = run
        .is_none()
        .then(|| run::priority_of(clone))
        .unwrap_or_default();
    let priority = run::unticked(&ground, &first, &mut passed);
    let mut work = rank(&read.policy, work, &held, prefer);
    if let Some(s) = &run {
        run::order(&mut work, &s.run);
    } else {
        // with no run standing, a priority set by make prioritize ranks first after an owed repair
        run::prioritized(&mut work, &first);
    }
    Ranking {
        run,
        priority,
        work,
        oversized,
        passed,
        offered,
        specs: reads.into_texts(),
        read,
        unread,
        boards,
        held,
        owed,
    }
}
