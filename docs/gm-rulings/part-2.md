# The GM's standing rulings that no spec records, part 2 of 2

The head, with what this file is for and which part holds each entry: [../gm-rulings.md](../gm-rulings.md).

## An expedite, for the rest of the session of 2026-11-28, does not wait on the full gate (2026-11-28)

The case was 461 T101 on 2026-11-28 - the task that removes the landing lane's batch limit, that day's largest bottleneck. Its
code was finished about 17:15Z; it was ejected three times by landings ahead of it on shared files (a hand-in on a stale base, a
stale merge of the plan's review record, a real conflict with T126's amendment of the same plan decision); the session then
"expedited" it - a hand landing with the lane held - which skipped the queue and a builder's pass but not the full gate, waited
9 minutes for another batch's gate first, lost one gate to a flaky coverage run in a crate T101 does not touch (462 T575) and one
push to a landing a builder's hand-in started behind the hold; it landed at 19:27Z, over two hours from finished code.

The GM, 2026-11-28:

<!-- SOURCE: GM NOTES -->
> Okay, I mean, I guess I'm glad that we're close to the end, but you're saying that our expedited process in order to get something deployed as quickly as possible took a really long time, and it's now in what you describe as its last gate 15 minutes in. And I think my basic question is why there had to be so many gates for something that we specifically said we were skipping past the normal procedures in order to deploy quickly, because it is our biggest bottleneck in productivity for the things that we're trying to get done today.
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> Okay, well, it sounds like this was just kind of a weird one-time thing that is not likely to repeat in the future, so what I am taking away from this is that there are no larger process changes that we need to make above and beyond what we are already in the middle of doing. But I guess at least for the rest of this session that we find ourselves it seems pretty important that if we have something that is an incredibly serious bug that has cost us the majority of wall clock time and is slowing us to a crawl relative to how fast we should be going, and then we say we it in an expedited way that bypasses our normal procedures that we do that in a way that does not go through like an hour worth of checks or whatever it is that it's been. I think it might genuinely be more than that.
<!-- END SOURCE -->

The session's reading, said to him in reply and not contradicted: for the rest of THAT SESSION, where he or the session calls
something an expedite - the top bottleneck, normal procedure bypassed by name - the lane is stopped at once (`make lane-stop
NOW=1`), the change is carried, its own crates' tests are run, and it is pushed on the gate guard's recorded escape
(`GATE_STAMP_OK`, these words its reason); the full gate runs on main afterwards and what it finds is fixed forward. Its bound
is his: that session, and a case of that weight. An officially supported route is the process reviewer's to build (his next
message, `docs/process/reviewer-notes.md`, his thirtieth).

### The true bypass, approved (2026-11-28, evening)

What happened when the session tried the ruling above on 461 T130 (2026-11-28, ~21:00Z): `GATE_STAMP_OK` skips only the gate-stamp
check of `scripts/sync-with-main.sh`; the gated route's `green-local-since-edit` and `merged-engine-green`
(`rust/gate/crates/ci/src/ci/gated.rs`) have no escape, so a full `make done` (652 s) still ran in the clone; and three builders'
hand-ins restarted the lane under the hand landing (461 T152's defect). The session said a true bypass needs an escape on those two
conditions, and that it would not build one without his word, since it removes a check on `main`. His word:

<!-- SOURCE: GM NOTES -->
> Yes, go ahead and add the true bypass as you suggest.
<!-- END SOURCE -->

Filed in 461 as a process bugfix: a recorded expedite escape on the two conditions, the change's own crates' tests required,
the full gate after and what it finds fixed forward.

### The process fixes themselves bypass the normal procedure (2026-11-28, late evening)

<!-- SOURCE: GM NOTES -->
> So do I understand correctly that I told you that we should bypass all of our normal procedures in order to fix our processes, and you are now running through the normal processes and running like 3 builders in more or less the normal way in order to try to repair things? Like, is that what's happening right now?
<!-- END SOURCE -->

It was: the approved escape had been FILED as a task queued behind two others, and the tooling cuts sent to a builder with the
plan section, the decision record, the plan review and the lane. What the session did on his question: wrote the escape itself
(`EXPEDITE_OK`, `rust/gate/crates/ci/src/ci/gated.rs`, bc922d6730 - its crate's tests, pushed on its own reason, about five
minutes), and from then, for the rest of that session, a change that fixes the process is built with no plan section, decision
record, plan review, claims round or lane: its builder's first-tier checks, one commit, carried and pushed on `EXPEDITE_OK` and
`GATE_STAMP_OK` with his words, and ONE full `make done` on main after the stretch, a red fixed forward. Its bound is his: that
session, and changes that fix the process. Feature work keeps the normal procedure.

## A task's box ticks when it reaches develop (2026-12-08)

His question, on finding that a task was ticked only once it landed on main: *"if we're branching off of develop, then shouldn't
it tick when it reaches develop?"* And, leaving for work: *"I think we should lock in a decision for now, which will eventually be
subject to a more rigorous process review, as will all of our process decisions that are each represented by an ident. And I
think the decision should probably be that we do indeed tick off tasks as they reach develop, rather than when they reach main."*
His words in full: `specs/477-lane-builder-followups/request.md`, "2026-12-08 - a task's box ticks when it reaches develop". This
is an interim ruling, pending that review. Applied: the ident `docs/process/TASK_TICK_BRANCH/` (477 T198). The correctness tier's
promotion ticks the boxes on `develop` (`rust/gate/crates/lane/src/snapshot/promoted.rs`), and the develop-to-main batch's
landing ticks none.
