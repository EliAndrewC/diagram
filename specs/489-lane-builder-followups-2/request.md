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
