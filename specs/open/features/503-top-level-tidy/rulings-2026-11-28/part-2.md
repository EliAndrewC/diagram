# The GM's words behind the reviewer's notes, 2026-11-28, part 2 of 2

His words of that day that no `request.md` holds, each under its item's id; the note of that id points here (503 T25).

The passages headed `long-task-minutes` are his words from copies a session made in builders' briefs. They stood only in the measurement
`2026-11-28/long-task-minutes`, which 503 T47 deleted (commit d9b934ceb7 holds it). An ellipsis or a bracket in one is the copy's.

## RN-041: His thirty-third message (2026-11-28): THE EXISTING CHECKS TOO - and past failures as test cases, with a caution about overfitting

Item RN-041, `docs/process/reviewer-notes/part-8.md`; copied from `docs/gm-rulings/part-8.md`.

<!-- SOURCE: GM NOTES -->
> Okay, yeah, and then that is a good point, that the task that we were doing itself had reviewers which failed to catch this, which is a good thing to recognize about the existing deficiencies in our current checks. And I expect that some of what I have described is therefore relevant not only for the process reviewer, but for our adversarial checks generally. And when we design the process reviewer, one of the things that we will need to make sure we do is not only ensure that the actions of the process reviewer reviewed in the manner that I have described, but also we should think through the implications for our existing checks and for tasks such as this, which are just normal performance improvement tasks. outside of the context of a process reviewer, then we need to make sure that the adversarial subagent reviewers that are already running are equipped to handle this kind of thing, and they probably need special instructions and processes and maybe even their own checklists for ensuring that proposed are sensible, that they are measuring what task measure in order for the task to make sense, and whether or not The numbers being compared are themselves sensible. Etc.
>
> In fact, I imagine that one thing we might be able to do when building all of this is to use some of our past failures, such as this one, as tests. Certainly not in the sense of like unit tests that we run every time or whatever, but if we are building something that we hope will catch this kind of mistake, then we could set up a clone of our project at a point before this was implemented, and then ask a feature reviewer or something to evaluate whether or not our plan was sensible, and then if that is caught, then that means we are probably doing a good job, and if it is not, then we still need to work on things.
>
> I am not completely certain that this is a good idea, because of the idea of overfitting. we might end up designing a process that catches all of the test cases that we have specifically identified need to be caught, while failing to catch other things. And that is something that may or may not be a problem in practice, and I know that there are machine learning such as having two different corpuses, where one is the corpus of failures that we design against, and then the other half is kept hidden and then is used to evaluate the first half. But again, that might just be overkill for something like this. I'm really not sure. So I'm throwing it out there as a possibility. That in and of itself is the kind of thing that a process reviewer can consider when it comes to looking at these kinds of failures, because if certain types of failures appear to be persistent even after multiple types of changes, then maybe this is the kind of thing that we do in order to design a robust system, and if manifest in practice once we have a functioning process reviewer, then it's overkill and we shouldn't worry about it because it will only waste time and tokens. Either way, you can probably go ahead and add this message to our ballooning list of things for the process reviewer to consider, which is already quite a doozy, haha.
<!-- END SOURCE -->

## `long-task-minutes`, 19: on the number of builders

Brief `afb67716d79d96a87`.

<!-- SOURCE: GM NOTES -->

> where did we end up on the number of simultaneous builders? Has that been measured and decided yet? That seems pretty important for our task throughput.

<!-- END SOURCE -->

## `long-task-minutes`, 20: on the disk stalls

Brief `a577e261e96cb54c1`.

<!-- SOURCE: GM NOTES -->

> what about the thing about journal writes being the performance bottleneck that freezes the entire host for seconds at a time? Did you look into tempfs?

<!-- END SOURCE -->

## `long-task-minutes`, 21: the same

Brief `a20871d398324e733`.

<!-- SOURCE: GM NOTES -->

> what's the progress on the journal contention? I'm still seeing periodic freezes on the host.

<!-- END SOURCE -->

## `long-task-minutes`, 22: on the staging branch

Brief `a6652d7622d214c9d`.

<!-- SOURCE: GM NOTES -->

> How long until we have a staging branch? ... Is this a situation that warrants the gate bypass we discussed, even though we don't have an officially documented / supported / tooled way to do that?

<!-- END SOURCE -->

## The process fixes themselves bypass the normal procedure (2026-11-28, late evening)

Copied from `docs/gm-rulings/part-2.md`.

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

## The setting `hand-in-base` at `staged` (2026-11-28)

The setting's own reason, copied whole from `.settings/switches.json` by S2147 (2026-12-27); it does not say whether it gives his words or a
paraphrase: "the GM 2026-11-28: one measured task handed in onto staging before anything moves toward develop". Set by Eli Courtwright,
2026-11-29T00:07:46Z. Applied: `docs/process/audits/hand-in-base.md`.
