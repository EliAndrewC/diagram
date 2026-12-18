# Feature 489 - request

The GM's words this feature comes from.

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 489's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-2026-12-16-close-out-a-long-lived.md` (18293 bytes)
  - 2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks
  - 2026-12-16: moving the open tasks while they are being worked
  - 2026-12-16: measurement tasks rank right after showstoppers
  - 2026-12-16: the map code switched off while the process work runs
  - 2026-12-16: map code kept apart from the process tooling; the extraction later
  - 2026-12-16: Rust build suggestions from another system (not the GM's directives)
  - 2026-12-16: how fast a test should be
  - 2026-12-16: test speed the primary focus, stopped by measurement
  - 2026-12-16: the lower-priority build suggestions kept for the reviewer; tests then compilation before other work
  - 2026-12-16: mechanical methods before reading, by default
  - 2026-12-16: big savings for little effort first, on principle
- `request/02-2026-12-17-validation-off-promotion-and.md` (2054 bytes)
  - 2026-12-17: validation off, promotion and builders on

- `request/03-2026-12-17-a-hook-never-compiles-the.md` (18846 bytes)
  - 2026-12-17: a hook never compiles the gate (489 T01)
  - 2026-12-18: validation back on
  - 2026-12-18: overflow features need no new approval
  - 2026-12-18: the queuing talk - an express lane and shortest-first for compiles
  - 2026-12-18: the go-ahead on the revised queuing plan
  - 2026-12-18: builders' compile and test times by bucket, and batched changes
  - 2026-12-18: task time, turns and tokens by category, compiling and not, at p10/p50/p90
  - 2026-12-18: the overlap rule too broad; the talk's holds kept
  - 2026-12-18: coverage in builders, the no-edit reruns, tool-crate splits, the lane crate's tests
  - 2026-12-18: builder coverage was a misreading; lift the splits and the lane-test chain

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## 2026-12-18: the status line's builders, lane repairs shown apart

> As for the thing about lane repair builders not counting against the active builder limit, I am glad that that is a thing, but I think we probably want to reflect it differently in the status line. So for instance, instead of saying e.g. `7 / 6 builders active` then when there is a lane repair builder running, I'd prefer to see e.g. `6 + 1LR / 6 builders active` or `4 + 1LR builders active`, etc.
>
> Are there other types of builders that count against the numerator but not the denominator?

(the GM, 2026-12-18; 489 T72)

## 2026-12-18: the status line's queued count

> Also, it occurs to me that it would be nice for me to see the current number of, uh, I guess what we would call them queued tasks, which is to say tasks which are not currently held. So things that the scheduler is prioritizing that will get a builder when one becomes available. So this could be displayed as e.g. `6 / 6 builders active, 17 queued`.

(the GM, 2026-12-18; folded into 489 T72)

## 2026-12-18: the go-ahead on the slot-queuing order (T59, T73, T74 first; T58 held for T74)

> Okay, that sounds good. So yes, please go ahead and go through the steps that you feel are optimal, because I agree based on the numbers that you have presented that that is the way that we should move forward. So please proceed with that.

(the GM, 2026-12-18, on 489 T56's figures: the narrower overlap rule (T59) and the run list's dry line (T73), then a fourth wide place on trial (T74); 489 T58 held as the fallback, withdrawn if T74's place holds, its order-by-kind form alone if not)

## 2026-12-18: the container's memory limit lowered from time to time; the queued count's waits

> Something that I'm probably going to want to do from time to time is lower the amount of RAM that your session has access to. Now, I don't know that this is something that is going to need more tooling on your part, but it might be, because you'll probably get a message about it when it happens. But then also, I know that you are, in general, monitoring how much RAM you have available, so that if I start another container which is in the same container group, then that other container might end up using RAM that you end up contending with. And so you, I think, already detect that and then back off the number of builders that you have available. So, that same thing might happen if your maximum RAM is lowered from 10 gigs to 8 gigs, because I'm doing something on the host machine, like having a committee meeting where I need to do a screen share or something, so that I want your work to continue, but then have it not interfere with what I am doing on the host. Does that seem like something that requires an extra task for you to be made aware of it? Uh, I guess if nothing else, you should probably update your project documentation to be aware that this is something that will happen from time to time, so that you know what to do when you get one of these messages or something. I don't know. What do you think?

> Also, for what it's worth, in terms of the queued count, I do want things which are waiting on another task to be counted if the other task that they are waiting on is itself on the run list and open and not held, or if it's already being worked or whatever. Like, basically, if something is waiting on another task and that task is held, then I don't want the task to count because that task is itself effectively held. But if we have five tasks where they are all sequential, so each of them waits on the previous one, but all-- but the first one is queued, then I want the others to count as queued as well. Make sense?

(the GM, 2026-12-18; 489 T72 amended, the memory limit's task filed)

## 2026-12-18: the status line's lane phrase - no tree, no phase beside "stuck"

> Another change for the status line is I don't need to see which builder something is running in and I do not need to see that something is both checking and stuck, because it is known that it is not moving forward if it is stuck. So, the specific thing that it was doing when it became stuck or whatever is not necessary to be seen or said.. So for instance, currently I see `(checking; stuck - main conflict: r624 running in b2)` and I would like that to instead say `(stuck - main conflict: r624 running)`

(the GM, 2026-12-18; folded into 489 T72)

## 2026-12-18: the task reviews - what they cost, what they catch, by kind of task

> I would like to talk about our reviewer sub-agents that run every time we do a task. So the original design of this was basically that it grew out of both a general best practice, but also the specific failure modes that we found ourselves falling into on this project, where work would finish but not actually be done because things were left incomplete, or sometimes, uh we would begin to build something and find it was difficult and then change and then build something else because it was easier. And so it was important both to have a plan in advance to know that we were building toward the right thing, but then also to have, like, a check that ran afterwards to sanity check whether what we had actually built was what was asked for. Now, while this is something that I would like for the process reviewer to eventually be able to tackle, and maybe this note gets saved there, uh, to those notes just for later, I would like to talk a little now about what that process currently looks like and how much it costs us and how much it seems to be doing for us. Because quite a lot has actually changed about our procedures since we began, and I don't know which parts of this still make sense and which parts of this are no longer actually necessary. For example, the entire system around doing a review in advance of implementation and then doing a check after the implementation has completed is something that predates our system of builders with context window limits and such, which means that some of it might no longer be necessary, because if the particular proximate cause of some of these issues was, like, context window compaction and such, then none of that is really going to apply anymore. And I know that these reviews are expensive in terms of time, turns, and tokens, which means that we should be very careful about whether this is necessary, and in particular, which types of tasks it is likely to be necessary for. And so, I would love it if we could do maybe, like, an audit of how things have gone for, I don't know, like, the last couple of hundred tasks maybe. Like, are we able to see in retrospect in a way that is hopefully relatively cheap? Because, like, I certainly don't want to consume just an ungodly amount of tokens by kind of going back and looking in close-up detail at, like, hundreds of tasks in a way that, like, burns through our token budget, you know? But at the same time, I wonder if it would be relatively straightforward for us to ask questions like, "Hey, at the end of a task, like when..." And I think this happens at the validation stage, but in validation, how often does that reviewer catch a problem that we would say is, like, an actual problem, such that it is really pulling its weight? And then not only how often does it catch that, but how does that vary by, like, the type and category of tasks? So, for example, if it frequently caught problems on measurement tasks but never caught problems on hook tasks, then that would be a significant finding because that would probably imply that there are certain types of tasks for which we would want to run that sort of review and certain types of tasks for which we would not, because it's just not worth the tokens. And then I guess, um, my recollection is that we have found the planner sub-agent or whatever it's called, the one that runs in the builder after a task has begun. Like, we have found that to be useful because we have found that it does find edge cases before the task has landed. And in fact, this is one of the things that has gotten our filing of new tasks under control, because what would happen is we would file a task to do something, and then there would be a bunch of edge cases or other related places that needed to change in order to fully implement what we were trying to achieve that just wouldn't be noticed until later. And so by launching a planner in advance to kind of ask ourselves the question of what we actually needed to do in order to fully accomplish the task, then that made the project a lot better. So while I don't imagine we're gonna wanna get rid of that, I do suspect that there are categories of tasks, and I think we already have a categorization system in place, whether or not we're fully using it, where some categories of tasks probably benefit from this pre-planning and some probably don't. So for example, it would not surprise me if our measurement tasks don't end up needing this, because a measurement task is fundamentally about being asked to answer certain questions where those questions have already been posed in advance. And so, I don't know whether that planner is actually, like, turning up significant changes to what we need to measure, you know? Now, maybe it is. That is the reason why it would seem to be worth checking. Though again, even if it is, I do think there are some questions that get raised about whether there's a more efficient way to do this. Like is the way that we file measurement tasks something that if it had the right checklist, then we would know to ask the right questions? Or if our process decisions were more robust, then we would know the types of measurements and the categories of things that we would be looking for, that kind of thing. So I don't know. What do you think about all of this, and what do you think some next steps would be in terms of evaluating this? Because this does seem like something that I would like to investigate and possibly tweak and make more efficient in advance of having a fully functioning process reviewer, since that is a long-term project that is going to happen in phases, and this is something that could potentially offer immediate benefits. So I'm curious what you might suggest as next steps for things to look at and how we could look at it efficiently, and then what we might do based on our findings.

> yes please file the measurement task and queue it behind our current speedup work

(the GM, 2026-12-18; 489#6; RN-212; the audit's measurement task)

## 2026-12-18: the status line says each thing once

> Those designations are fine, thank you, and I will let you know if I want additional changes, though I think my main guideline is that I don't want to see the same information represented in two places. So, like, if we say that there's a fix-up running, then we shouldn't also say that there's a fix-up running elsewhere in the same status line or whatever. I don't remember offhand whether that would happen, but it's something that I don't want.

(the GM, 2026-12-18, on 489 T72's marks LR, FU and CR)

## 2026-12-18: the audit's answers - a filing checklist for no-code tasks, validation's review left off

> Yes, I agree with that recommendation. Uh, I also agree that leaving it turned off for validation is good. Um, all of this should go to our process reviewer notes just to make sure that that's the kind of thing that they can, the process reviewer can periodically review in a more systemic way or whatever. And, um, yes, the checklist at filing replacing the plan review does seem like a good idea. I mean, you say the savings is small, but I don't know, 10 million tokens and a couple of hours over 10 days isn't nothing. Uh, I mean, I agree that it's not huge, but, uh every little bit helps. And I think in general that fits in with our general switch to using more checklists for things. I realize we haven't fully made that switch yet or anything, but this is a step in that direction as well.

(the GM, 2026-12-18, answering 489#7 on 489 T82's audit; RN-212, 489 T89)

## 2026-12-18: the runner's limit of two restarts - a reviewer decides from the third on

> Why can a runner only restart a task twice? I don't remember us imposing that limit, and I don't know offhand why we would inherently need that limit. Um, I imagine that we do want to stop a task from just kind of running forever, but rather than just having a hard stop, would it make more sense to have it restart itself a third time and then alert you so that you, as the orchestrator, can evaluate it and decide whether or not it should restart itself? Or better yet, um, instead of having you as the orchestrator do that, could it have some kind of, like, sub-agent check, like an adversarial sub-agent review kind of thing that checks and sees whether or not it should continue or not? And then if it thinks the answer is yes, then great, and if it thinks the answer is no, then at that point it stops and alerts you, and then you decide whether or not to override that decision or what to do about it. And maybe if the two of them can't agree, then an arbiter decides and escalates to you, or maybe you just are the arbiter in that case. I don't know the exact design that's probably best, but something like that. Does that seem like a good idea? What do you think?

The session's proposal: two restarts stay automatic; from the third on a fresh read-only reviewer decides each time, from every attempt's handoff and the tree - is the remaining work shrinking, does the same failure come back, is the task too big for one builder - and answers CONTINUE (restarted, with its notes for the next builder), SPLIT or STOP (both to the session, which may override with a recorded reason). It looks for evidence of progress, not for reasons to stop. No separate arbiter, no fixed maximum.

> And yes, I am happy with what you have proposed for the restarts, like the builder restarts. So please implement that as you have suggested. Thanks.

(the GM, 2026-12-18)
