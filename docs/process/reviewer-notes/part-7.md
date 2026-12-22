# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 7 of 15

Part 7 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His thirtieth message (2026-11-28): AN OFFICIAL EXPEDITED ROUTE, built with the process reviewer, which then watches its use

<!-- item: RN-033 -->
The GM's words: `specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (evening): an expedite does not go through an hour of checks", from "Okay, I mean, I guess I'm glad that we're".

<!-- item: RN-034 -->
The GM's words: `specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (evening): an expedite does not go through an hour of checks", from "Okay, well, it sounds like this was just kind".

<!-- item: RN-035 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-1.md`, "RN-035: His thirtieth message (2026-11-28): AN OFFICIAL EXPEDITED ROUTE, built with the process reviewer, which then watches its use", from "Though, to be clear, if we do find ourselves".

The case was 461 T101 on 2026-11-28 - the task that removes the landing lane's batch limit, that day's largest bottleneck. Its
code was finished about 17:15Z; it was ejected three times by landings ahead of it on shared files (a hand-in on a stale base, a
stale merge of the plan's review record, a real conflict with T126's amendment of the same plan decision); the session then
"expedited" it - a hand landing with the lane held - which skipped the queue and a builder's pass but not the full gate, waited
9 minutes for another batch's gate first, lost one gate to a flaky coverage run in a crate T101 does not touch (462 T575) and one
push to a landing a builder's hand-in started behind the hold; it landed at 19:27Z, over two hours from finished code.

For the rest of that session his second message made an expedite: stop the lane at once, carry, the change's own crates' tests,
push on the gate guard's recorded escape, the full gate afterwards and fix forward (`docs/gm-rulings.md`). What the reviewer's
build owes, by his third: an officially supported expedited route - a small change set cherry-picked straight to `develop`
and/or `main` as needed - with its own record; and for the reviewer to watch: how often it is used, whether each use was a good
idea, and whether cases where it was NOT used would have gained much from it.

## His thirty-first message (2026-11-28): BLOCKING MINUTES AGAINST NON-BLOCKING MINUTES - a sum of minutes is not the measure

<!-- item: RN-036 -->
The GM's words: `specs/462-efficiency-backlog/request.md`, "The GM, 2026-11-28 (evening): blocking minutes against non-blocking minutes - the lint trial compared the wrong things", from "Okay, but just with regards to the linter, stuff.".

The case: 462 T579 priced moving lint out of the builder by summing minutes - about 134 saved a day in the builders against 390 to
620 spent at the develop-to-main tier - and concluded against it; the session repeated the conclusion. The first minutes block (a
task waits on them before it reaches `develop`), the second do not (under 461 FR-012 nothing waits on that tier); what the second
do cost is builder capacity, build slots, tokens and how far `main` trails. For the reviewer: every cost is read with WHAT IT
BLOCKS - time on the path to the next task, against time beside it - before two costs are compared; the measure for a change to
a tier is tasks an hour through the tier that gates the next task, with the resources the change spends elsewhere beside it; and a
smaller total is no verdict (his fourth message: no single metric is the target).

## His thirty-second message (2026-11-28): THE REVIEWER WILL MAKE THESE SAME MISTAKES - the lint trial as the worked failure

<!-- item: RN-037 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-1.md`, "RN-037: His thirty-second message (2026-11-28): THE REVIEWER WILL MAKE THESE SAME MISTAKES - the lint trial as the worked failure", from "Okay, so I'm glad that we have gotten to".

### The incident, in order (2026-11-28, evening) - for the session that designs the reviewer
<!-- item: RN-038 -->

His earlier messages of the exchange are verbatim in `specs/462-efficiency-backlog/request.md` (three sections: "lint and the
test build - one compile, or lint at a later stage (T579)"; "blocking minutes against non-blocking minutes"; "a lint error does
not cost a full landing - lint runs first") and his thirty-first message above. The trial's own record is
`docs/records/measurements/2026-11-28/t579-lint-placement/results.md`, its task 462 T579, its plan section and both plan reviews in
`specs/462-efficiency-backlog/` (plan.md, plan-review.json); the task that replaced its verdict is 462 T583.

1. **The proposal.** The GM asked why lint and the test build do not share a compile, then proposed the better change himself:
   lint is a standards check, like coverage, and belongs at the develop-to-main tier, not in each builder. The session agreed
   ("it fits your own framing of the tiers") and filed the trial, 462 T579.
2. **The brief seeded the error.** The session's brief told the trial's builder to say "what would the builder's tier lose and
   gain" and to "price" the structural share of lint reds - an invitation to sum minutes on each side.
3. **Error one - two numbers compared that are not the same kind.** The trial reported about 134 check minutes a day saved in
   the builders against 390 to 620 minutes spent at the develop-to-main tier and concluded "not now". The first are BLOCKING
   minutes (a task waits on them before it reaches `develop`, so they set tasks an hour); the second block nothing under 461
   FR-012. The GM: "you appear to have drawn the wrong conclusion just by looking at which of two numbers is bigger while
   actually considering the wrong metrics".
4. **Error two - one of the two numbers was itself wrong.** The 390 to 620 priced each lint-red batch at a full gate (a median
   405 s) plus a fresh builder's re-read, 17 to 27 minutes, at 34 batches a day. But the gate keeps every result that passed - a
   re-run after a one-line fix took 18, 33 and 95 seconds that same day - it reports a run's failures together, lint can run
   before the expensive checks, and 34 batches a day was the lane BEFORE 461 T101 made a batch everything waiting. The GM: "you're
   treating a lint failure as if what it costs is a full run of the landing".
5. **The coordinator relayed it as a finding.** The session reported the trial's verdict to him as overturning the idea ("Keep
   lint in the builder"), having checked neither what the minutes blocked nor what a lint failure costs at that tier - though it
   had itself watched those short re-runs an hour earlier.
6. **The adversarial review that exists did not catch it.** T579's plan section went through the plan review twice, both CLEAR
   (8 decisions): the reviewers judged the section's words against the task and never asked whether the two totals were
   comparable or how the gate re-runs. Their bundle could not even open the record ("results.md ... reported it not found").
7. **What would have happened without him.** The change - valid, and justified by the trial's own figures read rightly (about
   four of a 22-minute median task's minutes are lint runs, re-runs and fixes) - would have been recorded as measured and
   declined, with a reopening condition that would rarely have been met.

### The same failure, twice more that day
<!-- item: RN-039 -->

- **A count read as time.** The session said "more builder time went to repairs than to new work" from 20 ejections against 15
  landings; measured, 79 of 2,282 builder minutes (3%) were on tasks after their ejection (his twentieth message's note).
- **A sum one outlier dominated.** The session said coverage runs were 317 of 520 landing minutes and proposed a fix for it; 273.5
  of those minutes were one hung run (462 T572; his twenty-first message's note, corrected the same evening).

### What he asks of the reviewer's design (his words, no more)
<!-- item: RN-040 -->

Guardrails, checklists and adversarial subagent reviews that are rigorously defined, since the reviewer runs on the same models
that made these errors. His two examples: an adversarial review whenever the reviewer SELECTS the metrics under consideration
(are the two numbers even comparable?), and a separate one on the CONCLUSION drawn from them (does a landing's length mean one
more failed lint check at its start doubles it?). And his own caution about those reviews: they may be given too little context,
may be unable to read the code that would show the error, may be able and not do it, or may be given so much that the one salient
fact is "a needle in a haystack". He does not dictate the solution. The failure to design against: a change identified, sent to a
builder to evaluate, and then dropped because of errors in which numbers were collected, what they meant, and how they relate to
the change under review.
