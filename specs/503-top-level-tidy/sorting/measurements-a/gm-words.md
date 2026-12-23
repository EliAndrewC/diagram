# The GM's words that only a deleted measurement holds

Load this file when: you are deleting `docs/records/measurements/2026-11-28/long-task-minutes` (503 T47), or looking for one of these passages.

Its `index.json` keeps the opening of 3,449 briefs, and many quote him. These 22 passages stand whole in no `request.md`, ruling or other tracked
file of `specs/`, `docs/`, `scripts/`, `rust/` or `tests/` (2026-12-22). **Before T47 deletes the unit**, each goes, character for character, into 503's
dated rulings file of its day (FR-003, SC-003).

- **What they are**: copies made by a session in a brief. An ellipsis or a bracket is the session's. The day is the one the brief states, or
  else the brief's own (UTC). The id is the brief's, in `index.json`.
- **How they were found**: in every text file of the 17 deleted units, each passage in double quotes within 300 characters after "GM", "the user",
  "he said", "his words" or the like, set against the tracked files with spacing and bold marks set aside. The misses were then read by eye, and a
  short fragment of each was searched for again in this tree and on `staging`. In `long-task-minutes`, single quotes and block quotes were
  looked at too. A quotation with neither a mark nor his name near it would not be found.
- **Not listed**: two examples of a question he might ask about compile times, whose own wording is in `docs/gm-rulings/part-4.md`.

## 1. 2026-11-23: asked before an audit of closed work

Brief `ac47cc72f33dfceb0`.

<!-- SOURCE: GM NOTES -->

> check whether there are any other gaps like this we need to close before moving on

<!-- END SOURCE -->

## 2. 2026-11-24: on whether each task closed opens two more

Brief `ad690c441f87a98cb`.

<!-- SOURCE: GM NOTES -->

> if you were to look at the tasks that were open between, let's say, Friday and Monday, then I would be interested in knowing which tasks it is that really should have been opened and which ones were opened as the result of, like, bad processes on our part, and which of those bad processes, if any, if they even exist, are still in place. Because before we move forward on porting, I want to know that we're going to be able to move forward and that we will not still be stuck in a loop in which for every task we close, we open 2 new tasks. Unless, of course, those new tasks are necessary because it just turns out that there's so many bugs or defects in our code that we really do need to fix them.

<!-- END SOURCE -->

## 3. 2026-11-24: on what is checked again

Brief `a82a2de71dfbc5841`.

<!-- SOURCE: GM NOTES -->

> my recollection is that we used to have an overly broad filter for determining when something needed to be rechecked or restated. So if we did a real audit of those open items, I suspect that we would find that actually most of them are just fine and do not need any change whatsoever.

<!-- END SOURCE -->

## 4. 2026-11-25: asked of the session

Brief `aa64a3eff1e22a94c`.

<!-- SOURCE: GM NOTES -->

> how are we doing?

<!-- END SOURCE -->

## 5. 2026-11-25: on the defect guideline

Brief `a3915cc0a23c4345f`.

<!-- SOURCE: GM NOTES -->

> I'm not interested in finding fewer defects if the defects are there

<!-- END SOURCE -->

## 6. 2026-11-25: on faults in the tools

Brief `ae9861054d0e3b2fd`.

<!-- SOURCE: GM NOTES -->

> Please file and fix all of those tooling faults now

<!-- END SOURCE -->

## 7. 2026-11-25: on more of them; the bracket is the copy's

Brief `ae9861054d0e3b2fd`.

<!-- SOURCE: GM NOTES -->

> yes please address those [too] as well

<!-- END SOURCE -->

## 8. 2026-11-25: on when the talk was to be held; the copy gives no more

Brief `ae9861054d0e3b2fd`.

<!-- SOURCE: GM NOTES -->

> we finish the current implementation that we are in the middle of

<!-- END SOURCE -->

## 9. 2026-11-25: on where the records kept beside git should live

Brief `a182d721e0f94e703`.

<!-- SOURCE: GM NOTES -->

> I don't understand the trade-offs well enough to be sure. But what do you think?

<!-- END SOURCE -->

## 10. 2026-11-26: before a night's work

Brief `a7462b7192ebbaf67`.

<!-- SOURCE: GM NOTES -->

> do you feel like you have enough to work through all of those agenda items we identified as things we should do before resuming the port? ... I want to make sure you're set up to finish things overnight. Are there parts we need to talk more about before they can be worked?

<!-- END SOURCE -->

## 11. 2026-11-26: the same

Brief `a6e52cd703d624982`.

<!-- SOURCE: GM NOTES -->

> Which of those agenda items are closeable overnight as opposed to just workable if I give signoff in advance?

<!-- END SOURCE -->

## 12. 2026-11-25: an offer to settle questions of canon

Brief `abb5deac8301e0ad1`.

<!-- SOURCE: GM NOTES -->

> I can probably answer any questions that we already have had come up about what my actual canon is now, just to make things easier. What exactly came up?

<!-- END SOURCE -->

## 13. 2026-11-26: the morning after

Brief `a4c5480a77aec3eb2`.

<!-- SOURCE: GM NOTES -->

> what other things did we do overnight that we have findings for that we need to make decisions on? I think one of them had to do with output style, and I think there were a couple of others that were on our agenda.

<!-- END SOURCE -->

## 14. 2026-11-26: on tasks that touch the same files

Brief `a2e3a834b6464b632`.

<!-- SOURCE: GM NOTES -->

> do you feel like you have gathered or are currently gathering enough data to be able to know the difference between tasks editing the same files and tasks that are not? or tasks which are editing the makefiles themselves versus tasks that are not, to the extent that that distinction matters compared to tasks that edit the same Rust files?

<!-- END SOURCE -->

## 15. 2026-11-26: the longer copy of ruling 2.10, which `rulings-a.md` asks to have copied beside it

Brief `a9820694f6cb1391b`.

<!-- SOURCE: GM NOTES -->

> You mention that we need to reproduce the issue and write a failing test before we implement the fix. Now, I completely agree that we should be practicing test-driven development. However, I think a reasonable question here is whether the tasks that we are looking at, where we have a known failure, are things where we already have enough information to be working on the fix and to be making the fix in a Git worktree or whatever, while a different worktree is reproducing the fix. Obviously, we would wait to test out the fix that we have made until after the reproduction has happened, but In cases where we already know what is wrong and have a sense of what needs to be fixed, then it feels like there is room for additional parallelization and less blocking. ... I don't have a good sense of how many of the tasks that we have done over the last few days this would apply to. But perhaps you could take a look and see whether a process change here would result in significantly quicker task throughput.

<!-- END SOURCE -->

## 16. 2026-11-27: after a usage limit

Brief `adb6561fceca2a627`.

<!-- SOURCE: GM NOTES -->

> please continue - I used one of my Fable resets so you have context again

<!-- END SOURCE -->

## 17. 2026-11-27: on the tasks left before the port

Brief `a530cfd071f25488d`.

<!-- SOURCE: GM NOTES -->

> How many open tasks are left that we identified as wanting to be done before we resumed our discussion of porting?

<!-- END SOURCE -->

## 18. 2026-11-27: on feature 461

Brief `a1a63109d48cf105d`.

<!-- SOURCE: GM NOTES -->

> is the feature to implement the orchestrator pattern in a spot where you feel like you could just move forward and implement the feature? Or do we need to wait for these other tasks to land, or is there more that we need to talk about first?

<!-- END SOURCE -->

## 19. 2026-11-28: on the number of builders

Brief `afb67716d79d96a87`.

<!-- SOURCE: GM NOTES -->

> where did we end up on the number of simultaneous builders? Has that been measured and decided yet? That seems pretty important for our task throughput.

<!-- END SOURCE -->

## 20. 2026-11-28: on the disk stalls

Brief `a577e261e96cb54c1`.

<!-- SOURCE: GM NOTES -->

> what about the thing about journal writes being the performance bottleneck that freezes the entire host for seconds at a time? Did you look into tempfs?

<!-- END SOURCE -->

## 21. 2026-11-28: the same

Brief `a20871d398324e733`.

<!-- SOURCE: GM NOTES -->

> what's the progress on the journal contention? I'm still seeing periodic freezes on the host.

<!-- END SOURCE -->

## 22. 2026-11-28: on the staging branch

Brief `a6652d7622d214c9d`.

<!-- SOURCE: GM NOTES -->

> How long until we have a staging branch? ... Is this a situation that warrants the gate bypass we discussed, even though we don't have an officially documented / supported / tooled way to do that?

<!-- END SOURCE -->
