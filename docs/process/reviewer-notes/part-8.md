# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 8 of 15

Part 8 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His thirty-third message (2026-11-28): THE EXISTING CHECKS TOO - and past failures as test cases, with a caution about overfitting

<!-- item: RN-041 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-2.md`, "RN-041: His thirty-third message (2026-11-28): THE EXISTING CHECKS TOO - and past failures as test cases, with a caution about overfitting", from "Okay, yeah, and then that is a good point,".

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
The GM's words: `specs/462-efficiency-backlog/request.md`, "The GM, 2026-11-28 (evening): twenty minutes as the floor of a tiny change is unacceptable - pause and fix it", from "So as far as the overhead that you're describing,".

<!-- item: RN-043 -->
The GM's words: `specs/462-efficiency-backlog/request.md`, "The GM, 2026-11-28 (evening): twenty minutes as the floor of a tiny change is unacceptable - pause and fix it", from "Okay. Sounds good. Keep running those measurements and let".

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
The GM's words: `specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (late evening): the task review leaves the builder too - batched at the develop-to-main tier; the normal process, not a third route", from "Okay, so it sounds like maybe what we are".

What it answered: the session, shown that its cuts took a small task from about 18 builder minutes to about 14, had proposed a
"small-change route" (a warm builder, the touched crate's checks, a direct push, review and the gate after in batches, a size rule
of about 40 lines) and was timing four small fixes down it (the first three: 3.6, 2.5 and 1.1 builder minutes from start to
commit, read 2026-11-28 from the trial's own timestamps). For the reviewer: what is its to watch once the review is batched at
the later tier - errors caught late that in practice interfere with other work (a decision built upon before its review; rework
landed as fix-forward), and the warm-or-cold builder as a setting it can move and measure.

## His thirty-sixth message (2026-11-28): A COUNT IS THE WRONG METRIC UNLESS ITS ITEMS ARE CLASSIFIED - and the review's tier is a setting

<!-- item: RN-048 -->
The GM's words: `specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (late evening): which tier the review belongs to is a setting; a count of code changes is the wrong metric unless they are classified", from "Sure, so I don't have a really strong feeling".

What it answered: the session had given "7 of 10 first reviews blocked, 5 forced code changes" as the risk of moving the task
review to a later tier. For the reviewer: a metric that counts events of unlike weight (code changes a review forced) is offered
with its classes beside it - here an edge case added inside the task, the mechanism redone, an interface others build on changed,
scope only - because the decision turns on the class, not the count; and the tier a check runs at (the review at
staging-to-develop or develop-to-main) is one of its settings to move and measure.

The blocked plan reviews of 461 and 462 over 2026-11-27 and 28, classified from the reviewer's text and the code each forced (26 task
episodes: 12 edge, 3 interface, 2 internal redo, 5 scope only, 4 prose only; a dependent would have changed in 3, a few lines each;
of the 17 that changed code the wrong case occurred in 3, was plausible in 8, dormant in 6):
`docs/process/BUILDER_PRE_REVIEW/measurements/2026-11-28/review-blocks-classified/results.md` (classified 2026-11-28 by an agent reading the
diffs; the small-route trial's timestamps beside it).
