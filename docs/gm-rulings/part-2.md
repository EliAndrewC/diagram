# The GM's standing rulings that no spec records, part 2 of 3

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

## A modal's length is not held to 250 words (2026-10-09)

The GM, 2026-10-09 (moved here by 484 T06 from `docs/guidance/maps/modals.md`, "M3. Length", which applies it): *"I don't think there should be such a small limit. It's okay if the modal scrolls if there's enough to say. Maybe some kind of limit is good, but 250 words seems like it's too low."*

## M21. The older maps are never mentioned (2026-10-04)

The GM, 2026-10-04 (moved here by 484 T06 from `docs/guidance/maps/modals.md`, "M21. The older maps are never mentioned", which applies it): *"by the time any one other than me looks at these, then those older hand-drawn maps will no longer exist. They will have all been replaced by scripted maps. Therefore, one of our rules should be that this does not get mentioned"*

## Process decisions are stored where the next session finds their reasoning (2026-11-25)

The GM, 2026-11-25 (moved here by 484 T06 from `docs/process/process-decisions.md`, "How we work, and why: the process decisions with their reasoning and numbers", which applies it): *"we also want to make sure that these decisions are stored somewhere that the next time we talk about them, then it will be obvious to that new other session where it is that they can go in order to [look] up this reasoning and measurement and such."*

## A terse output style for the main session (2026-11-26)

The GM, 2026-11-26 (moved here by 484 T06 from `docs/process/process-decisions/part-1.md`, "A terse output style for the main session", which applies it): *"I affirm the decision to keep the current output style given how little it appears to matter."*

## Three build levers for disk and time (2026-11-26)

The GM, 2026-11-26 (moved here by 484 T06 from `docs/process/process-decisions/part-1.md`, "Three build levers for disk and time", which applies it): *"I agree that time is more important than disk space, and we definitely want those extra 6 minutes more than we want the 65G"*

## Building the fix beside its reproduction (2026-11-26)

The GM, 2026-11-26 (moved here by 484 T06 from `docs/process/process-decisions/part-1.md`, "Building the fix beside its reproduction", which applies it): *"whether the tasks that we are looking at, where we have a known failure, are things where we already have enough information to be working on the fix ... while a different worktree is reproducing"*

## The builders' report has a fixed format (2026-11-25)

The GM, 2026-11-25 (moved here by 484 T06 from `docs/process/process-decisions/part-1.md`, "The builders' report has a fixed format", which applies it): *"Yes I pre-approve the items in the table above, so that you can close them out after implementing whatever the measurements say make sense."*

## The host's io is reported, not deciding; its owed steps given back (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-10.md`, "The host's io is reported, not deciding; its owed steps given back", which applies it): *"see if there's a way to raise builders back up by making sure your disk threshold is a real and important number and not something misleading or mistaken"*

## A tier review's edge finding is carried as a task, not fixed in place (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-10.md`, "A tier review's edge finding is carried as a task, not fixed in place (a prose one fixed in place while its guard reads tripped) - a trial", which applies it): *"is it that our 'fix in place' policy is too rigid ... we end up applying it to things like 'oh, this mostly works and we could just land this now, but let's go through a time-consuming new fix that could be a task'?"* The same: *"Your other ideas are all good though and I look forward to seeing them proposed"*

## The hooks and guards run develop's copy, main's the fallback (2026-12-07)

The GM, 2026-12-07 (moved here by 484 T06 from `docs/process/process-decisions/part-10.md`, "The hooks and guards run develop's copy, main's the fallback", which applies it): *"Most of the project uses develop, so my intuition is we should use develop as well for guards and hooks ... does it make sense to switch it over for now until it gets reviewed later?"*

## The parallel builders the measurements support are pre-approved (2026-11-26)

The GM, 2026-11-26 (moved here by 484 T06 from `docs/process/process-decisions/part-2.md`, "The amendment as the session recorded it (reversed, kept for its figures): the builder's closing step also runs coverage on the crates it changed", which applies it): *"I thought I already pre-approved whatever number and arrangement of parallel builders our measurements support"*

## Clones for sessions, pooled worktrees for builders (2026-11-26)

The GM, 2026-11-26 (moved here by 484 T06 from `docs/process/process-decisions/part-2.md`, "Clones for sessions, pooled worktrees for builders", which applies it): *"For the work trees versus clones, then I agree with your findings and conclusions about keeping clones for sessions and worktrees for builders"*

## Building begins before a new feature's plan review returns (2026-11-25)

The GM, 2026-11-25 (moved here by 484 T06 from `docs/process/process-decisions/part-2.md`, "Building begins before a new feature's plan review returns", which applies it): *"if our plan review takes, let's say, 4 minutes, then we could probably just do the first 4 minutes of implementation ... and then we can adjust ... maybe we will need to undo or change some aspects ... but that this will still save time"*

## What counts as a regression in the regression rate (2026-12-02)

The GM, 2026-12-02 (moved here by 484 T06 from `docs/process/process-decisions/part-5.md`, "What counts as a regression in the regression rate", which applies it): *"like all metrics it can be misleading and gamed in unhealthy ways if we're not careful"*

## Kinds of new task, counted apart (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-5.md`, "For the process reviewer: kinds of new task, counted apart - four examples, the reviewer's own categories", which applies it): *"oftentimes, we will have a feature or a set of tasks within a feature where one or more of the initial tasks is to perform an assessment or a review or take some measurements or do some design work or gather requirements or whatever it is in order to be able to file a bunch of other tasks. so anytime that happens, we're gonna find ourselves in a situation where we completed one task and then we opened 10, or sometimes more than that. sometimes we complete a task and then file a new feature that has 50 tasks already filed."* The same: *"if we make five bug fixes, and in the course of making those five bug fixes, we realize as part of landing on main that we introduced two new bugs, then that is an important ratio to understand. but that is different from us fixing five bugs and then having a linting error. And that situation, as well as the other one, are different from us fixing five bugs and then realizing that there is another bug that was already present that we had never noticed. and all of those situations are extremely categorically different from fixing five bugs as the initial part of a feature and then as the initial part of that same feature, filing 10 more tasks that the feature had asked to be filed once we were at the appropriate place for it. So we should make sure that whatever measurements we're taking or metrics that we are using to decide what is us doing well versus doing poorly kind of recognizes the inherent differences between these things."*

## An owed item is named only once it is due: 78,758 owed bytes and 8 held Stops in 2 h (2026-12-03)

The GM, 2026-12-03 (moved here by 484 T06 from `docs/process/process-decisions/part-6.md`, "An owed item is named only once it is due: 78,758 owed bytes and 8 held Stops in 2 h became 890 and none", which applies it): *"I'm seeing this pop up so much that I expect it will be costing us a lot of tokens"*

## Round two runs unattended under fixed stop rules (2026-12-03)

The GM, 2026-12-03 (moved here by 484 T06 from `docs/process/process-decisions/part-8.md`, "Round two runs unattended under fixed stop rules", which applies it): *"we shouldn't penalize ourselves if some of them turn out to be duplicates"*

## The held follow-ups: the fixes, the defects, the trial and the measurements released (2026-12-03)

The GM, 2026-12-03 (moved here by 484 T06 from `docs/process/process-decisions/part-8.md`, "The held follow-ups: the fixes, the defects, the trial and the measurements released", which applies it): *"yes please file and include that in (a), then do both a and b."*

## Every launch puts what never changes first and what changes last, for the prompt cache (2026-12-04)

The GM, 2026-12-04 (moved here by 484 T06 from `docs/process/process-decisions/part-8.md`, "Every launch puts what never changes first and what changes last, for the prompt cache", which applies it): *"we need to make sure that everything is putting as much as it can into the system prompt, where 'as much as it can' means all of the content that doesn't change. Or if anything does change it goes at the very end."*

## The 5-builder trial, judged on task throughput alone (2026-12-04)

The GM, 2026-12-04 (moved here by 484 T06 from `docs/process/process-decisions/part-8.md`, "The 5-builder trial, judged on task throughput alone", which applies it): *"we'll end up seeing a higher task completion throughput but going back down to 4 builders anyway because some other metric gets worse even if it's not the one we actually care about"*

## How a shakedown run is measured (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "How a shakedown run is measured", which applies it): *"every time in the past that we have attempted to Run through a dozen tasks or so at a time, it has resulted in us finding just really ... basic issues where things were not able to land, or they had to be rescued and fixed by hand, or they got stuck"*

## Validation skips the hook tests when no hook changed (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "Validation skips the hook tests when no hook changed", which applies it): *"we want to run all hook tests if any hook has changed since the last time we ran the full hook tests in a validation. However, if no hook has changed, then I think it is a waste of time and CPU and everything to be rerunning them. ... our hook tests are essentially, in a lot of ways, just a different project ... I am not concerned about map generation code breaking our hook tests. ... Even though it is run side by side, I think that just the effect on CPU and memory alone is enough for us to want to skip it in that case."*

## Validation re-runs only what the fix-up touched (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "Validation re-runs only what the fix-up touched", which applies it): *"I feel like the rerun gate should be partial, right? I mean, even if they rerun fast, that's not guaranteed to be the case because we will always have some tests and checks which are inherently slow. So being able to skip them probably massively speeds up the process ... go ahead and make that change to make reruns partial, unless there's some reason why we aren't doing that that I'm unaware of."*

## One repair builder for promotion's ejected commits (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "One repair builder for promotion's ejected commits", which applies it): *"I actually would like you to make this change now before we move forward"*

## The two stages are PROMOTION and VALIDATION; 'land' stays generic (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "The two stages are PROMOTION and VALIDATION; "land" stays generic", which applies it): *"we say that things land on any branch. So something can land from a builder onto staging, it can land on develop from staging, and it can land on main from develop, and that's all fine. However, something is promoted from staging to develop, and it is validated from develop to main. I think that promotion and validation more closely match what we are talking about in terms of what those steps are doing, and then that allows us to use words like landing or land more generically."*

## The tooling run before the process reviewer and the Rust port, under stop rules (2026-12-04)

The GM, 2026-12-04 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "The tooling run before the process reviewer and the Rust port, under stop rules", which applies it): *"Okay, please raise the soft cap to 70% and proceed with starting the run under those rules now. You are pre-approved to permanently delete the parked old clone and trees when the time comes."*

## The tooling run before the process reviewer and the Rust port, under stop rules (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "The tooling run before the process reviewer and the Rust port, under stop rules", which applies it): *"we can delete the old clone and old trees as soon as the new layout is confirmed to work and we know they have no unsaved work we want to keep. We don't need to wait a day."*

## Quote what you cite (2026-09-07)

The GM, 2026-09-07 (moved here by 484 T06 from `docs/guidance/research/research-doctrine.md`, "Quote what you cite", which applies it): *"it is correct to make L7R setting notes an exception to the citation rule, so that should indeed be a documented exception"*
