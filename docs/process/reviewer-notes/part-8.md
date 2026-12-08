# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 8 of 15

Part 8 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His thirty-third message (2026-11-28): THE EXISTING CHECKS TOO - and past failures as test cases, with a caution about overfitting

<!-- item: RN-041 -->
<!-- SOURCE: GM NOTES -->
> Okay, yeah, and then that is a good point, that the task that we were doing itself had reviewers which failed to catch this, which is a good thing to recognize about the existing deficiencies in our current checks. And I expect that some of what I have described is therefore relevant not only for the process reviewer, but for our adversarial checks generally. And when we design the process reviewer, one of the things that we will need to make sure we do is not only ensure that the actions of the process reviewer reviewed in the manner that I have described, but also we should think through the implications for our existing checks and for tasks such as this, which are just normal performance improvement tasks. outside of the context of a process reviewer, then we need to make sure that the adversarial subagent reviewers that are already running are equipped to handle this kind of thing, and they probably need special instructions and processes and maybe even their own checklists for ensuring that proposed are sensible, that they are measuring what task measure in order for the task to make sense, and whether or not The numbers being compared are themselves sensible. Etc.
>
> In fact, I imagine that one thing we might be able to do when building all of this is to use some of our past failures, such as this one, as tests. Certainly not in the sense of like unit tests that we run every time or whatever, but if we are building something that we hope will catch this kind of mistake, then we could set up a clone of our project at a point before this was implemented, and then ask a feature reviewer or something to evaluate whether or not our plan was sensible, and then if that is caught, then that means we are probably doing a good job, and if it is not, then we still need to work on things.
>
> I am not completely certain that this is a good idea, because of the idea of overfitting. we might end up designing a process that catches all of the test cases that we have specifically identified need to be caught, while failing to catch other things. And that is something that may or may not be a problem in practice, and I know that there are machine learning such as having two different corpuses, where one is the corpus of failures that we design against, and then the other half is kept hidden and then is used to evaluate the first half. But again, that might just be overkill for something like this. I'm really not sure. So I'm throwing it out there as a possibility. That in and of itself is the kind of thing that a process reviewer can consider when it comes to looking at these kinds of failures, because if certain types of failures appear to be persistent even after multiple types of changes, then maybe this is the kind of thing that we do in order to design a robust system, and if manifest in practice once we have a functioning process reviewer, then it's overkill and we shouldn't worry about it because it will only waste time and tokens. Either way, you can probably go ahead and add this message to our ballooning list of things for the process reviewer to consider, which is already quite a doozy, haha.
<!-- END SOURCE -->

What it answered: the session's remark that 462 T579's plan review had cleared the trial twice (his thirty-second message's
incident, step 6). For the session that designs the reviewer (the session's reading, no more than his words):

- **The existing checks, not only the reviewer.** The adversarial reviews that run today on ordinary tasks - the plan review of a
  performance or measurement task above all - are to be equipped for this: special instructions, a process, perhaps a checklist of
  their own, asking whether the proposed change is sensible, whether the task measures what it must measure for its conclusion to
  follow, and whether the numbers compared are themselves sensible and comparable.
- **Past failures as test cases.** Not tests run every time: when a check meant to catch this kind of mistake is built, set the
  project at a point before the failure (a clone at that commit) and ask the check to judge the plan; caught, it is probably doing
  its job. The cases recorded so far, each with its commit range and record: 462 T579 (his thirty-second message), the coverage
  minutes of 462 T572, the builder time on repairs (his twentieth message's note).
- **His caution, kept as his.** Overfitting: a process tuned to the named cases may miss others. A held-out set (one corpus
  designed against, one kept hidden to judge by) is the known remedy and may be overkill here; he is not sure. He leaves it to the
  reviewer to weigh: worth doing if a kind of failure persists after several changes, not worth its time and tokens if it does
  not appear in practice.

## His thirty-fourth message (2026-11-28): THE FLOOR OF A SMALL TASK - a bottleneck the reviewer must notice unasked

<!-- item: RN-042 -->
<!-- SOURCE: GM NOTES -->
> So as far as the overhead that you're describing, can we agree that 20 minutes as a minimum amount of time to make a tiny change is unacceptable? Like, this is something that we keep going over and I keep bringing up, and then we keep making remediations, and then they sort of just go away, and then we revert back to the bad version of what we're doing that makes things take, like, an order of magnitude longer than they should. I realize that this is in large part because we don't yet have a process And hopefully the process reviewer will stop this in the future, but this kind of overhead today is why I thought that we were bundling together tasks. And then not doing really tiny things with a huge amount of overhead. But it sounds like you're saying that even a few lines of code will take 20 minutes. Is that what I'm hearing? And if so, then should we just stop moving forward until we address that? Because that is now the thing that is fundamentally bottlenecking us. Like, if it's going to take hours of work to have us use 3 branches instead of 2, then that makes me believe that what we are doing is so fundamentally broken that we should hit the pause button and fix what we are doing before we move forward. Does that ring true to you? Or am I missing something?
<!-- END SOURCE -->

<!-- item: RN-043 -->
<!-- SOURCE: GM NOTES -->
> Okay. Sounds good. Keep running those measurements and let me know when you're ready to discuss what you think we should do and how you think we should measure it and what your plan is for getting that implemented quickly. And I suppose this exchange is a good thing to save to our running notes for a process reviewer, because it is exactly the kind of thing that a process reviewer must be able to notice without me having to point it out. I remain uncertain whether we will be able to build a process reviewer that is capable of doing that, but I sure would like to try, and I think it will be a very interesting undertaking, and it is certainly worth the attempt. And we certainly will not succeed if we do not try. So let's go ahead and capture this exchange and its context for when we eventually pick that up. And then in the meantime, you can let me know when you are ready to resume our discussion. Thank you.
<!-- END SOURCE -->

### The exchange and its context
<!-- item: RN-044 -->

His earlier question that opened it (~20:50Z): "Okay, and how long are these kinds of tasks taking to complete, as defined by landing into the staging branch?  For example, \" the guards still read the count as four, because the hooks' environment has no setting for it\" sounds like a small task which I would hope would be a matter of no more than a few minutes at most.  Is that what we expect it to be?"
The session's figures in reply: 35 hand-ins since 15:44Z, brief to hand-in median 20.2 min (9 under 10 - six of them re-hand-ins under 2 min - 8 at 10-20, 14 at 20-40, 4 at 40+); make task-time SINCE=6h over 31 landed tasks: median 175 non-test code lines, 317 prose lines, 23 make runs, 95 builder turns; 23 of 31 wrote more prose than code; the smallest code task, 461 T110, 47 lines in 18.8 min (8.8 builder thinking, 3.6 compile, 1.8 tests, 1.3 review; 63 turns, 21 make runs); no task of a few lines in the window; "builder thinking" 40-59% of the small tasks. What the session did: paused new feature dispatches, started the step timeline of the six smallest tasks (scratchpad small-task-floor.md). What the session had NOT noticed unasked: it reported a 22-minute median twice that day as a plain fact, and dispatched 30+ single small tasks without bundling.

For the reviewer: the figure was in the session's own reports all day (a 22-minute median task, given twice as a description)
and in `make task-time`'s tables, and nobody read it as a defect until he asked what a few-line change costs. What it must
notice unasked: a fixed cost per unit of work that does not scale with the work (minutes, turns and prose lines a task against
its code lines), a remediation that lapsed (bundling small tasks, 451's rule, unused through 30-odd single dispatches), and a
larger lever standing before the one being worked (the builder's floor, on every task's path, against the staging branch, which
shortens a wait the lane fixes had already cut to about five minutes). The step timeline of the six smallest tasks and the
ranked cuts: the measurement's record, pointed to from 462's request when it lands.

### Added to his thirtieth message (the expedited route): what the first attempt met
<!-- item: RN-045 -->

What happened when the session tried the ruling above on 461 T130 (2026-11-28, ~21:00Z): `GATE_STAMP_OK` skips only the gate-stamp
check of `scripts/sync-with-main.sh`; the gated route's `green-local-since-edit` and `merged-engine-green`
(`rust/gate/crates/ci/src/ci/gated.rs`) have no escape, so a full `make done` (652 s) still ran in the clone; and three builders'
hand-ins restarted the lane under the hand landing (461 T152's defect). The session said a true bypass needs an escape on those two
conditions, and that it would not build one without his word, since it removes a check on `main`.
He then approved the escape ("Yes, go ahead and add the true bypass as you suggest.", `docs/gm-rulings.md`).

The step timeline of the six smallest tasks, what each fixed step bought and the ranked cuts: `docs/records/measurements/2026-11-28/small-task-floor/results.md`
(measured 2026-11-28 from the builders' transcripts and `make task-time SINCE=6h`; its scripts beside it).

### CORRECTION to the thirty-fourth entry (2026-11-28, ~22:00Z): the session's claims in that exchange, against the measurement
<!-- item: RN-046 -->

The session agreed with him BEFORE the measurement came back, and four of its statements did not survive it
(`docs/records/measurements/2026-11-28/small-task-floor/results.md`; the shares below computed 2026-11-28 from `make task-time SINCE=6h`'s
per-task table, 30 tasks of more than five working minutes):

- "the fixed cost per task, not the code, sets the time" - the fixed steps (plan section, decide and plan review, claims triage,
  hand-in, report) were a median 5.6 builder minutes of 18.0 in the six smallest tasks, about 9 composed with one check run, the
  builder's consult call and the first plan-section call; the work itself (reading, reproducing, code and tests) was 5.5 to 13.1.
- "nothing in the process would make a five-line change cheaper" - the record's own estimate for a trivial, fully specified change
  is 11 to 13 minutes, labeled an estimate: no such task landed.
- "bundling has mostly lapsed ... 30-odd single dispatches" (also written in this entry above) - 5 bundles over 10 of 34 landed rows.
- "this is now the larger lever", the session's ground for pausing other work - a floor of 6 to 9 minutes a task is 11 to 16% of
  the window's 1,699 working minutes; 15 of the 30 tasks took 50 working minutes or more and hold about 75% of them, the six
  longest 42%. The floor is real and cheap to trim; it is not where the evening's minutes went.

For the reviewer, this is the lint trial's failure a fourth time in one day, in the other direction: there the session turned a
valid change down on a wrong reading; here it agreed to stop work on a reading no measurement had yet given. What it must do
that the session did not: hold the verdict until the measurement is back, and ask of a floor what SHARE of the whole it is before
calling it the bottleneck.

## His thirty-fifth message (2026-11-28): THE TASK REVIEW LEAVES THE BUILDER TOO - the normal process made efficient, not a route beside it; warm against cold builders a knob

<!-- item: RN-047 -->
<!-- SOURCE: GM NOTES -->
> Okay, so it sounds like maybe what we are moving towards is saying that just as we have taken away lengthy checks like our landing gates and linting from the builders that the task review maybe gets taken away from the builders as well. and that also gets batched as part of having something go from the develop branch into main. Does that sound right to you? because we can measure what effect that kind of thing has on landing code and whether we are catching errors too late in the process in the way that in practice interferes with other things. which is one of the things that the process reviewer is meant to catch, right? But in general, what you're basically saying is that the builders will be small and simple and do only a minimum of checks, which is basically the whole design that we've been trying to implement. And I mean, I'm not even sure that the size rule to keep things honest is actually the way to go, nor am I sure that this is a matter of small changes versus big changes. I think that what you're proposing is something that exists between an expedited change and our normal process, but I suspect that what we actually want is for our normal process to be more efficient and to do many of the checks that get performed as part of our later tiered landing rather than within the builder itself. And then at that point, I honestly don't know whether we need to worry about warm builders versus cold builders or not. I mean, that feels like something that we can measure. And the fact that warm builders can make use of cached context maybe does imply that it would be better to use them sometimes, but again, that's the kind of thing that a process reviewer should be able to affect with a tunable knob and review and so on and so forth. How does all of that sound to you?
<!-- END SOURCE -->

What it answered: the session, shown that its cuts took a small task from about 18 builder minutes to about 14, had proposed a
"small-change route" (a warm builder, the touched crate's checks, a direct push, review and the gate after in batches, a size rule
of about 40 lines) and was timing four small fixes down it (the first three: 3.6, 2.5 and 1.1 builder minutes from start to
commit, read 2026-11-28 from the trial's own timestamps). For the reviewer: what is its to watch once the review is batched at
the later tier - errors caught late that in practice interfere with other work (a decision built upon before its review; rework
landed as fix-forward), and the warm-or-cold builder as a setting it can move and measure.

## His thirty-sixth message (2026-11-28): A COUNT IS THE WRONG METRIC UNLESS ITS ITEMS ARE CLASSIFIED - and the review's tier is a setting

<!-- item: RN-048 -->
<!-- SOURCE: GM NOTES -->
> Sure, so I don't have a really strong feeling about whether this should land in the staging to develop phase versus the develop to main phase. though that does actually seem like a setting that should be tunable and something that the process reviewer should be able to look at.
>
> Though with that being said, just because there is a code change needed doesn't mean that anyone who built on something that already made its way into develop would need to go back and change anything, right? I mean, it depends on whether the change that was demanded was addressing an edge case versus fundamentally redoing something about the implementation, right? Because if it's the former, then it seems like it is most appropriate for us to defer the review until the actual landing. But if it's the latter, then that is more of a problem. And so this is something where I think that number of code changes is the wrong metric unless we are classifying those code changes, which, as I am saying this out loud, leads me to appreciate that we will want our process reviewer to have metrics available which perform those kinds of classifications so that it is not considering only a single number, like changes that resulted from the reviewer.
>
> based on this, where do you think this belongs? My gut instinct is that it probably does belong in the landing of develop into main, but I have not looked at what the changes actually were, so I might be wrong, and it might be that that will cost us more than it saves us. Can you take a look and weigh in before we move forward?
<!-- END SOURCE -->

What it answered: the session had given "7 of 10 first reviews blocked, 5 forced code changes" as the risk of moving the task
review to a later tier. For the reviewer: a metric that counts events of unlike weight (code changes a review forced) is offered
with its classes beside it - here an edge case added inside the task, the mechanism redone, an interface others build on changed,
scope only - because the decision turns on the class, not the count; and the tier a check runs at (the review at
staging-to-develop or develop-to-main) is one of its settings to move and measure.

The blocked plan reviews of 461 and 462 over 2026-11-27 and 28, classified from the reviewer's text and the code each forced (26 task
episodes: 12 edge, 3 interface, 2 internal redo, 5 scope only, 4 prose only; a dependent would have changed in 3, a few lines each;
of the 17 that changed code the wrong case occurred in 3, was plausible in 8, dormant in 6): `docs/records/measurements/2026-11-28/review-blocks-classified/results.md`
(classified 2026-11-28 by an agent reading the diffs; the small-route trial's timestamps beside it).
