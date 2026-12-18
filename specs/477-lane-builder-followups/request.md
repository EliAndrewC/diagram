# The GM's request

Filed 2026-12-06, when the session reported on the features it had been working.

The GM, 2026-12-06 (verbatim):

> after the current validation action completes, then please give me a overview of which of the features that we have been working are closed and which of them we should make sure to close out now. Because I know that oftentimes when a feature grows very large, then some of its files get large enough that they end up being very token inefficient because later agents end up reading things that contain a lot of details that are no longer relevant. And if we're talking about task number 278, then I expect that feature 468 probably has a bunch of stuff and that it and possibly a few other features can be closed and their remaining work moved into new features that will not have this problem. And actually, that's something that you could look at right now, even before the validation lands.

The session's answer between them (2026-12-06, measured): 468 278/281 (live tasks.md 4.6K, plan.md 15.5K; archives about 1.3 MB), 470 165/167 (2K, 6K), 463 192/195 (live tasks.md 39K, plan.md 105K), 449 431/435 (31K, 113K, the port paused for the T437 talk). Builders are refused the archives and get one plan section at a time; plan reviews and spec-fidelity read a live plan.md whole, so the reading cost sits in 463 and 449. It proposed 468#2 (a follow-ups feature taking 470 T86 and 468's later findings, 470 closing now and 468 once T279 and T280 land) and 463#2 (step 11 as its own feature, 463 closing).

and, on that answer:

> Okay. I think I still like closing those things for tidiness, even if it does not end up saving tokens. And... So I think I would like to... Close out... 468 and 470 in addition to 463 and 449. And that means we can make step 11 its own feature with a fresh... Small plan.

So 477 receives feature 470's open T86 and whatever of feature 468 is open when it closes (T280 if not landed by then), each with its plan section and a pointer from its old box, none dropped; review findings on 468's and 470's changes from then on are filed here; 468 and 470 close.

The GM, the same message, on features left with no open work (verbatim):

> Also, you mentioned that there were six features with no open tasks. So does that mean that we have a tooling deficiency in which features are not getting closed out when their tasks are all done? Or I guess even looked at to see if their tasks are all done? That seems like something that maybe should happen automatically in the tooling. Like if the last task is clicked and checked off or whatever, then that automatically causes someone to look at it and see whether that means that the feature is done, and then close it out if it is. I don't know if that would be you as the orchestrator or if that would be a different subagent, but is that something that we are missing that we need?

The GM, 2026-12-06 14:51 UTC (verbatim, the coordinating session's transcript), on features 385, 413, 431, 450 and 453, whose only open box was the GM review:

> Do those five features have actual questions which are waiting for my review? Or is it just that there was, at some point, something escalated as needing my review, but when you look at it now, it seems obvious that I don't actually need to be asked?

The session answered that none had a row waiting and that such a feature would close itself (T04); he did not object.

This feature was asked for by the GM, so it is approved by the asking (the GM 2026-10-18: *"you should treat features that I have asked to be filed as automatic approval, and therefore you should not ask in the future"*).

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 477's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-2026-12-08-a-task-s-box-ticks-when-it.md` (16828 bytes)
  - 2026-12-08 - a task's box ticks when it reaches develop
  - The GM, 2026-12-09 ~10:3Z (after asking what the overnight 7.5 hours of 477 work consisted of)
  - The GM, 2026-12-09 ~11:0Z (after a three-line CLAUDE.md note was filed as its own builder task, 477 T272)
  - The GM on a process design made without review (2026-12-12)
  - The GM on what catches a stopped coordinator (2026-12-12)

- `request/02-2026-12-12-a-priority-the-tools-carry.md` (15725 bytes)
  - 2026-12-12: a priority the tools carry (477 T436)
  - 2026-12-15: one kind of test, one comment form (477 T574, T576)
  - 2026-12-15: what causes our merge conflicts (477 T577)
  - 2026-12-16: a stall nothing woke the session on (477 T617)
  - 2026-12-16: promotion's time, and a reviewer that watches for an emerging bottleneck
  - 2026-12-16: a check on slow tests, and the reviewer watching test time
  - 2026-12-16: test speed - how many tests take a second, and tiers of tests
  - 2026-12-16: unit tests apart from end-to-end tests; hook tests chosen by what changed
  - 2026-12-16: fast tests by default, enforced when a test is written
  - 2026-12-16: a gap found by hand is filed, and worked at once
  - 2026-12-16: the Stop hooks slow again
  - 2026-12-16: compiles limited by count, not by an instant memory reading (477 T621)
  - 2026-12-16: the builder count raised step by step once compiles are bounded
  - 2026-12-16: the per-turn scheduler demand (SCHED_OK) - should it exist?
  - 2026-12-16: one file per task, and task numbers unique by a lock (477 T589)
  - 2026-12-16: why the session intervenes so much

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## 2026-12-16: the Stop hooks under one second

> Okay, thanks. I definitely want to talk more about both of those things once you have finished the work that you already have queued and whatever follow-up tasks you end up filing on your own for them, because I do believe that both of the improvements that you have already targeted and done are great, but they are also both woefully insufficient For where we want to end up, because, for example, 4.6 seconds for a stop hook is still completely unacceptable, and that should really be, like, a fraction of a second. And in fact, I suspect that we should think about having all of our non-LLM stop hook work restricted to, in total, being under a second. Though, of course, for stop hooks which themselves dispatch to an LLM in order to ask questions about the response and then perform a review there, then those are necessarily going to take longer, and those should have their own, like, separate budget or whatever.  But unless you feel like any of this direction is already sufficient to file and work a task that is achievable with what you already have, then we should talk more when the time comes. I mean, really, we should talk more when the time comes regardless, but yeah, I just wanted to make sure that that was clear. Thank you.

(the GM, 2026-12-16 ~17:4xZ, on the Stop at 4.6 s median after 477 T627's user-level part; the test work after 477 T622)

## 2026-12-16: plan.md stubs, and the plan split into files (477 T625, T626)

> won't that cause the same issue? ... should the plan itself perhaps be split into multiple files?

(the GM, 2026-12-16 ~16:2xZ, on plan.md stubs, as 477 T625's and T626's task lines quote him, the ellipsis theirs; the shape he then accepted is T589's, above)

## 2026-12-16: cargo fmt on every commit (477 T658)

The GM, 2026-12-16 ~19:1xZ, on cargo fmt, as T658's filing quoted him:

> basically on every commit, and certainly like not in a way where we have to remember to run it

## 2026-12-16: the one-time Stop-hook fix (477 T627)

> is there some low-hanging fruit ... we could probably take a pass at this and then do a one-time fix today

(the GM, 2026-12-16 ~15:4xZ, as T627's task line quotes him, its ellipsis kept; the task line adds that the user-level hooks under
`~/.claude/hooks` may be changed directly, his words)

## 2026-12-17: builders and lint, a limited coverage, lint-fix (477 T672)

The GM, ~00:47Z, as the task line quotes him: "the builder deliberately doesn't run linting ... a more limited form of coverage so that one is a good question ... the linter could usually apply fixes itself"

## 2026-12-17: the promotion's build waiting on a slot, and a slot reserved for it (477 T676)

> Why have we been promoting since 7:45 ?!?! That's nearly 45 minutes!!!

(the GM, 2026-12-17 ~01:2xZ, as T676's task line quotes him)

> Can we reserve a builder slot for the promotion queue?

(the GM, 2026-12-17 ~01:4xZ, as T676's task line quotes him)

## 2026-12-16: the map code switched off while the process work runs (477 T651)

> Speaking of our tests and which tests we run, many of our tests have to do with our actual mapping code which the project notionally is about, even though we have put that on hold in order to do all of this process work. With this in mind, because we know for a fact that we are not working on our mapping right now, and that it will actually be quite some time, possibly weeks, before we pick it back up, then are we able to, like, switch off the mapping tests so that we just don't ever run any of them for the foreseeable future until we decide to pick the mapping work back up? That seems like it would save quite a lot of time. Now, I realize that one way in which we might be challenged in this is that some of our process work involves modifying comments in the mapping code such that our mapping comments should be updated to refer to process decisions and process rules by their idents. But I think that we could still turn off all compilation and all tests and all of that stuff, like our, our static checks and whatnot, for the mapping code while still doing this in order to speed up our development pipeline, given that we're just not gonna be actually using the mapping code for a very long time. I mean, days or weeks. So, I would like to save that RAM and that CPU and that wall clock time. And we can still update the comments and, hey, you know what? If it turns out that there end up being linting errors or things that we have to fix when we do pick the mapping code back up, that's fine. That will be much easier to do in, like, a one-time pass days or weeks from now than it will be to maintain it along the way. Do you think you'd be able to do that now? This would not be a long-term thing because once we nail our process down, then of course we will want to turn all of this back on. But I really think that this will help us in the short run.

> So unlike our other kind of changes, this isn't the kind of thing I would want the process reviewer to consider, because in the long run, it would be completely silly for the process reviewer to be thinking about whether or not our mapping code is important in a mapping project, ha ha. But I think we should do this now in order to get to the point where we even have a process reviewer to be able to turn on, you know?

(the GM, 2026-12-16 ~18:0xZ - no process reviewer note: a short-run switch, his to turn back on)

## 2026-12-16: map code kept apart from the process tooling; the extraction later (477 T651)

> For what it's worth also, um, I would like to keep map code completely separate from tooling code, or I guess completely separate from tooling code where the tooling is about process tooling rather than like map tooling, you know? Because remember that one of the things that we have as a goal for this is that we want to eventually pull the process stuff and like our build pipeline and everything about the software factory that we are building out into its own project. I mean, honestly, if we're disabling map code, then I suppose a question we might need to ask ourselves is whether it makes sense to do that now instead of waiting. But my inclination is to just turn off the map code, get things working now, and then pull it out into its own repo once things are in a better state, because that just seems much better to me.

(the GM, 2026-12-16 ~18:2xZ, on 477 T651's map-work switch)

(copied verbatim from specs/489-lane-builder-followups-2/request.md, where they were first recorded)

## 2026-12-16: RAM is the build's bottleneck (477 T664)

> saving RAM is our biggest bottleneck ... any Rust changes which make compiling take less RAM would be huge

(the GM, 2026-12-16 ~19:2xZ, as `specs/491-fast-tests/request.md` records him, the ellipsis its own; T664's task line also
paraphrased him on breaking up crates into smaller crates, words no request.md holds)

## 2026-12-17: one machine-wide limit on compilers, not a -j a builder (477 T700)

> Why do we have a limit on the number of compilers per builder when the thing that we're trying to throttle is the total number of simultaneously running compilers? ... making it so that only a safe number of compilers are running at a time by doing just whatever locking we need to do seems like the obvious thing

(the GM, 2026-12-17 ~05:2xZ, as 477 T700's task line quotes him, an ellipsis where it cuts his words)

## 2026-12-17: the promotion grinding nearly to a halt (477 T706)

> one commit promoting since 12:11 ... more than half an hour to promote one single commit ... something has become extremely broken about our promotion process in a way that is grinding things nearly to a halt

(the GM, 2026-12-17 ~06:0xZ, as 477 T706's task line holds his words; an ellipsis where the line cuts them)

## 2026-12-16: measurement tasks rank right after showstoppers (477 T649)

> But I think that I would want measurement tasks to happen as the next priority down, even in advance of other bug fixes or tooling tasks or process improvements, because the measurement tasks are often how we determine which fixes it is that will actually do a lot of good.

(the GM, 2026-12-16 ~17:5xZ, recorded whole in 489's request.md under the same heading, which 477 T649's task line names)

## 2026-12-17: the pool held a slot no builder worked (477 T698)

> Is the scheduler not assigning new tasks as they free up?!

(the GM, 2026-12-17 ~05:0xZ, as 477 T698's task line records it, when b5 held 477 T633's work waiting on T695 and counted against the builder count)

## 2026-12-17: the heartbeat measures develop and promotion, not main (477 T744)

> you keep referring to validation as the bottleneck, but it's not actually bottlenecking anything because we don't actually care what is on main ... Things only need to reach develop in order to unblock further work ... the bottleneck is how long builders are taking and how long promotion is taking

(the GM, 2026-12-17 ~15:4xZ, as 477 T744's task line quotes him, an ellipsis where it cuts his words)

## 2026-12-17: a deliberate stop read as a stall (477 T750)

The GM, ~16:2xZ, of the pool-idle Stop under the lane hold and pool pause of his wind-down: "the stop hook itself does not have a way to detect the difference between something that has been deliberately stopped for a reason and is currently stopped correctly, versus something that is not functioning"

## 2026-12-16: paperwork dispatches get their own lightweight worktree (477 T656)

> shouldn't the orchestrator's work be able to always move forward immediately if what we're doing is just, like, filing stuff ... Is this a procedural change that we should make?

(the GM, 2026-12-16 ~18:4xZ, as 477 T656's task line quotes him - the words between are not recorded; copied from the task line by its builder for the plan review)
