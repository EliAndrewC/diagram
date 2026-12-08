# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 7 of 15

Part 7 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His thirtieth message (2026-11-28): AN OFFICIAL EXPEDITED ROUTE, built with the process reviewer, which then watches its use

<!-- item: RN-033 -->
<!-- SOURCE: GM NOTES -->
> Okay, I mean, I guess I'm glad that we're close to the end, but you're saying that our expedited process in order to get something deployed as quickly as possible took a really long time, and it's now in what you describe as its last gate 15 minutes in. And I think my basic question is why there had to be so many gates for something that we specifically said we were skipping past the normal procedures in order to deploy quickly, because it is our biggest bottleneck in productivity for the things that we're trying to get done today.
<!-- END SOURCE -->

<!-- item: RN-034 -->
<!-- SOURCE: GM NOTES -->
> Okay, well, it sounds like this was just kind of a weird one-time thing that is not likely to repeat in the future, so what I am taking away from this is that there are no larger process changes that we need to make above and beyond what we are already in the middle of doing. But I guess at least for the rest of this session that we find ourselves it seems pretty important that if we have something that is an incredibly serious bug that has cost us the majority of wall clock time and is slowing us to a crawl relative to how fast we should be going, and then we say we it in an expedited way that bypasses our normal procedures that we do that in a way that does not go through like an hour worth of checks or whatever it is that it's been. I think it might genuinely be more than that.
<!-- END SOURCE -->

<!-- item: RN-035 -->
<!-- SOURCE: GM NOTES -->
> Though, to be clear, if we do find ourselves in this position again, then we probably do want to have some kind of officially supported expedited process for getting something on main. And even if we don't end up using that very often, maybe it's better to have it and not need it than to need it and not have it. Like, how about instead of actually trying to do something official now, we list of things that our process reviewer will consider, with the expectation that one of the things that we would do as part of building the process reviewer is to build an expedited process that allows us to cherry pick small change sets to go directly to the develop branch and or directly to main as needed, and then our process reviewer can monitor how often it is that we are doing that and whether it seems like it's a good idea in the cases where we are doing it, and then checking whether we would have benefited enormously from having done it more often in cases where we did not do it, etc. So if we record that as something that we expect build the process reviewer by adding this to the list of things by saving this message along with some of the context that generated it, then that is probably good enough for us to not need to worry about remembering anything later.
<!-- END SOURCE -->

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
<!-- SOURCE: GM NOTES -->
> Okay, but just with regards to the linter, stuff. blocking minutes against non-blocking minutes? like any amount of time that we spend fixing lint errors in the builders affects our task throughput for how many tasks are landing per hour on the develop branch. Whereas adding more rounds to the lengthier step of having to land develop branch changes on main is not something that blocks future tasks. And therefore, does not affect our throughput of tasks completed per hour, so your numbers seem irrelevant. You appear to have drawn the wrong conclusion just by looking at which of two numbers is bigger while actually considering the wrong metrics. Am I missing something?
<!-- END SOURCE -->

The case: 462 T579 priced moving lint out of the builder by summing minutes - about 134 saved a day in the builders against 390 to
620 spent at the develop-to-main tier - and concluded against it; the session repeated the conclusion. The first minutes block (a
task waits on them before it reaches `develop`), the second do not (under 461 FR-012 nothing waits on that tier); what the second
do cost is builder capacity, build slots, tokens and how far `main` trails. For the reviewer: every cost is read with WHAT IT
BLOCKS - time on the path to the next task, against time beside it - before two costs are compared; the measure for a change to
a tier is tasks an hour through the tier that gates the next task, with the resources the change spends elsewhere beside it; and a
smaller total is no verdict (his fourth message: no single metric is the target).

## His thirty-second message (2026-11-28): THE REVIEWER WILL MAKE THESE SAME MISTAKES - the lint trial as the worked failure

<!-- item: RN-037 -->
<!-- SOURCE: GM NOTES -->
> Okay, so I'm glad that we have gotten to the bottom of this, and I guess a generalized concern that I would like to make sure that our process reviewer addresses is that a big concern that I have with building the kind of process reviewer that we keep capturing messages about is that when the time comes that it is going to just make the same kinds of decisions that you just made here. Right? So like if we look at the errors involved, then you compared two numbers together without concern for what they actually meant. And then after I corrected that, you proceeded to reveal that one of those two numbers was fundamentally wrong and misunderstood what it was that we were even looking at. So I guess we just need to be really careful about making sure that our process reviewer does not do the same thing that you just did. which is going to be difficult because it will be using the same models that you are using, like Fable 5.2 or Opus 5.5 or whatever happens to be turned on at that moment. Which means that without really rigorously defined guardrails and checklists and adversarial subagent reviews and whatever else it is that would stop this from happening, then the process reviewer is going to just keep making the same bad decisions. That doesn't mean that the process reviewer is a doomed undertaking, but I feel that this incident highlights my biggest concern with it, and is the thing that has stopped me in the past up until now from even attempting it. So I think that this incident is worth capturing, not only my message here, but also my previous messages, and then just kind of our exchange, and then the data, and the task that you did where you took measurements and then jumped to multiple wrong conclusions by looking at the wrong data and also misunderstanding what numbers you were actually seeing and what their significance was. because those failures cases are instructive about what the system that we need to build when creating a process reviewer needs to be able to avoid. And I don't feel that I, right now, am able to dictate what the solution will be. But I am harping on this because it is a very pernicious failure mode where I called out specifically a thing that seemed like it would be a good improvement, and then we agreed that it was likely to be a good improvement, and then you took measurements in order to measure the improvement, and then because of these mistakes, then had I not been here to catch this, you would not have made the improvement even though it was valid and even though the measurements actually do justify it because of these mistakes in which numbers we were collecting, understanding what those numbers actually meant, and then comprehending the relationship between those numbers and the process changes that were being reviewed. So one imagines that even a carefully designed process reviewer might fall victim to this kind of failure mode, because it might identify a potential change and then dispatch builder tasks to evaluate it, and then just have its recommendations effectively ignored or never move forward because of these categories of errors. And so we need to make sure that when we design that system, that we create the framework by which these categories of mistakes can be prevented. For example, maybe there is an adversarial subagent review anytime the process reviewer selects which metrics are up for consideration. And maybe that adversarial subagent check can help us determine whether or not we are even comparing two numbers that are comparable. And then similarly, if a conclusion is reached based on those numbers, then maybe that needs to be its own separate adversarial subagent review that would be able to tell us that, hey, just because a landing takes this many minutes does not mean that one additional failed lint check performed at the beginning of that landing will double the amount of time. be clear, this feels difficult to avoid because I can imagine setting up this kind of system and then having the adversarial subagent reviewers fail to catch these things because we might not give them enough context, or they might not be able to look at the code that would have told them what was wrong, or they might be capable of looking at that code but fail to do so, or they might have so much context that the actual important facts get buried in the middle of hundreds of kilobytes of other data that only serves to make the salient point into a needle in a haystack that would be difficult to find. Also, for what it's worth, I am noticing that Many words are getting dropped in the middle of my voice-to-text messages today, probably because of the load on the system. So that is the reason for why some of what I am saying is probably less coherent than normal, because things are just being randomly dropped from the middle of my sentences, though I think that my overall meaning is clear. And I think that this is ultimately good enough for you to add onto the still growing list of messages for our eventual creation of a process reviewer, along with the other contexts that will allow that future session that tackles this to see the details of what we're talking about in order to help it create a suitable plan.
<!-- END SOURCE -->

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
