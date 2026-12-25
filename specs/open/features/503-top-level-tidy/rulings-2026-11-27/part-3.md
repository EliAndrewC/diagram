# The GM's words behind the reviewer's notes, 2026-11-27, part 3 of 3

His words of that day that no `request.md` holds, each under its item's id; the note of that id points here (503 T25).

The passages headed `long-task-minutes` are his words from copies a session made in builders' briefs. They stood only in the measurement
`2026-11-28/long-task-minutes`, which 503 T47 deleted (commit d9b934ceb7 holds it). An ellipsis or a bracket in one is the copy's.

## RN-015: His fourteenth message (2026-11-27, the afternoon after): HOW OFTEN TO COMPILE AND TEST - turns cost time and tokens, but the naive cut makes things worse; a change judged on every metric, at once and days and weeks later, automatically

Item RN-015, `docs/process/reviewer-notes/part-4.md`; copied from `docs/gm-rulings/part-7.md`.

<!-- SOURCE: GM NOTES -->
> Now getting back to the actual numbers, We ran the unit tests 19 times and we ran the compiler 40 times. This is for a task which had 369 new lines of code and an associated 831 new lines of unit tests. So just doing some quick math on that, We're looking at about 1,200 lines of code. And so just doing a bit of rounding, that means that we were running the unit tests once for about every 60 lines of code that we wrote, and we were running the compiler about once per every 30 lines of code that we wrote.
>
> Now, I don't know what is optimal, and this is exactly the kind of ratio that I am nervous about trying to optimize for because Goodhart's Law being what it is, we could certainly "improve" those ratios in a way that does nothing to help our throughput or token efficiency, and which in fact ends up hurting it. But now that we are talking in a rigorous way about the kinds of things that I could imagine helping, even though I don't know for sure that they would help, which is why the metrics are important, even if they are not everything, then I wonder whether doing larger amounts of work between compiler runs and even between running unit tests would make things more efficient, both in terms of time and tokens. Again, I genuinely have no idea whether or not it would. It could be that what we are doing is already optimal. And it could be that what we actually should be doing is running the compiler and the unit tests even more rather than less. I am just throwing out ideas here, partially to make sure that this is something that our process reviewer eventually looks at, and partially just to make sure that this is the kind of thing that our process reviewer is able to evaluate within the framework that we establish for it, rather than being something that it never occurs to it that anyone would even look at. because optimizing the number of turns does really help in terms of token consumption and also in terms of time, because turns take both time and tokens. And when thinking about what it is that actually optimizes turns, then we need to be smart because, like I said, many of the things that I can think of that would naively reduce the number of turns probably actually make things worse. For example, write all 1,200 lines of code in one single pass with no iteration whatsoever would "accomplish" a lot more while "saving" many turns and much time... except that if I had to guess, then what would actually happen is that we would spend far more turns and far more time on the feature as a whole because the amount of sloppiness and bugginess and cleanup that would be required if we tried to do everything all at once would cost more than what we "saved" by doing things in one pass. This is why we are trying to collect a lot of metrics and not give any one of them supremacy, because I would hope that any attempts that we made to tune or tweak our procedures and do things like try running the tests less often or try running the tests more often or whatever would result in measurements that demonstrate not only whether we achieved the specific difference in metrics that we were aiming for, but whether as a whole all of our other metrics and our general holistic assessment of the code base and the project and how things are going would then indicate whether or not this was a success, or whether it was neutral, or whether it actually made things worse. And if that is something that we are doing in both the immediate aftermath of making the change and also like after a few days and then also after a few weeks or whatever, in some kind of automated tool-based way that we don't just forget about because we can't, then that makes me feel a lot better about raising these kinds of concerns, because this is exactly the kind of thing that I have been reluctant to even suggest in the past, because I've been burned by mentioning specific things that had the potential to help and then having them get optimized in ways which are very expensive in time and tokens without even helping the specific thing that I was trying to achieve. Whereas I feel much better about having this message added to our ever-growing list of messages saved for when we begin the process reviewer, because the whole point of what I'm saying here is that these are things that we need to keep in mind as part of building a framework for taking the middle path and not going too far in one direction or the other.
<!-- END SOURCE -->

## RN-019: His eighteenth message (2026-11-27, the afternoon after): IF THE COST WAS THERE DESPITE HIS ASKING, THE MEASURING WAS DEFICIENT

Item RN-019, `docs/process/reviewer-notes/part-5.md`; copied from `docs/gm-rulings/part-7.md`.

<!-- SOURCE: GM NOTES -->
> Okay.  And I mean, I did ask about this a few times just to sanity check things, and so I know that we're definitely not just loading a full megabyte of context into everything that we're doing, because that would have been immediately obvious. But this does make me wonder whether our token usage this week has been just massively higher as a result of working off of the same feature. And I think that an important thing that we want to achieve with our process reviewer is that, you know, I did ask about this a few times, and if it turns out that this was true in spite of me asking about it, then that really implies some serious deficiencies in how we conduct our measurements and what we think to look at, that our process reviewer absolutely needs to be smart enough and to be well equipped to handle in order to ensure that this kind of thing doesn't happen again.
<!-- END SOURCE -->

## RN-020: His nineteenth message (2026-11-27, the afternoon after): FROM NOTICING TO REMEDY - the reviewer weighs the possible changes, picks one, and checks it afterwards

Item RN-020, `docs/process/reviewer-notes/part-5.md`; copied from `docs/gm-rulings/part-7.md`.

<!-- SOURCE: GM NOTES -->
> This is also something where I would hope that the process reviewer would be able to not only notice when something like this is happening, but then have some kind of command the sorts of changes that it might make sense to make. So for example, it might just be simplest to always close out a feature after a certain number of tasks. Or maybe we should just start enforcing file size limits on our spec kit files the way we do for other things. Or maybe it would have made sense to update our tooling so that the files that get mechanically parsed still get split up into subfiles within directories, in order to ensure that we don't accidentally consume too many tokens on something that is ordinarily cheap. Or maybe there are some safety hooks that could have been implemented that would have made sense. I don't really know. But these are the kinds of changes that if we have a sensible process reviewer that is able to not only diagnose this sort of thing after noticing it, but then also able to think through different possible approaches and then settle on one and then check its work after the fact to make sure that whatever it has done is achieving what we want and not coming along with other costs, then that will be a very positive sign that we have a process reviewer that is functioning properly and doing a good job. So this is probably also a good message to append to that growing list for when we eventually start that. Thank you.
<!-- END SOURCE -->

## `long-task-minutes`, 16: after a usage limit

Brief `adb6561fceca2a627`.

<!-- SOURCE: GM NOTES -->

> please continue - I used one of my Fable resets so you have context again

<!-- END SOURCE -->

## `long-task-minutes`, 17: on the tasks left before the port

Brief `a530cfd071f25488d`.

<!-- SOURCE: GM NOTES -->

> How many open tasks are left that we identified as wanting to be done before we resumed our discussion of porting?

<!-- END SOURCE -->

## `long-task-minutes`, 18: on feature 461

Brief `a1a63109d48cf105d`.

<!-- SOURCE: GM NOTES -->

> is the feature to implement the orchestrator pattern in a spot where you feel like you could just move forward and implement the feature? Or do we need to wait for these other tasks to land, or is there more that we need to talk about first?

<!-- END SOURCE -->
